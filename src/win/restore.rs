//! System Restore: list, create and delete restore points, and System Protection.

use super::wmi::Wmi;
use super::{com, failure, registry, system_drive, win32_failure};
use crate::clock::parse_wmi;
use crate::engine::Failure;
use crate::retention::RestorePoint;
use std::ffi::c_void;
use windows::Win32::Foundation::{FreeLibrary, HMODULE};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW};
use windows::Win32::System::Variant::VARIANT;
use windows::core::{BOOL, PCSTR, s, w};
use windows_registry::LOCAL_MACHINE;

const SETTINGS_KEY: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\SystemRestore";
const POLICY_KEY: &str = r"SOFTWARE\Policies\Microsoft\Windows NT\SystemRestore";
const CLIENTS_KEY: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\SPP\Clients";
/// System Restore in the list of programs that protect volumes.
const SYSTEM_RESTORE_CLIENT: &str = "{09F7EDC5-294E-4180-AF6A-FB0E6A0E9513}";
const FREQUENCY: &str = "SystemRestorePointCreationFrequency";

const NAMESPACE: &str = r"root\default";

pub fn list() -> Result<Vec<RestorePoint>, Failure> {
    let mut points: Vec<RestorePoint> = Wmi::connect(NAMESPACE)?
        .query("SELECT * FROM SystemRestore")?
        .iter()
        .filter_map(|object| {
            Some(RestorePoint {
                sequence: object.number("SequenceNumber")? as u32,
                description: object.text("Description").unwrap_or_default(),
                created: object.text("CreationTime").and_then(|text| parse_wmi(&text)),
                kind: object.number("RestorePointType").unwrap_or(0) as u32,
            })
        })
        .collect();
    points.sort_by_key(|point| (point.created, point.sequence));
    Ok(points)
}

/// The Windows policy "Turn off System Restore".
pub fn is_disabled_by_policy() -> bool {
    registry::number(POLICY_KEY, "DisableSR") == Some(1)
}

/// Whether System Protection is on for the Windows drive. Each protected volume is listed as
/// `\\?\Volume{...}\:(C%3A)`.
pub fn protection_is_on() -> bool {
    let drive = format!("({}%3A)", system_drive().trim_end_matches(':'));
    registry::list(CLIENTS_KEY, SYSTEM_RESTORE_CLIENT)
        .is_some_and(|volumes| volumes.iter().any(|volume| volume.to_ascii_uppercase().contains(&drive)))
}

pub fn turn_on_protection() -> Result<(), Failure> {
    let drive = VARIANT::from(format!("{}\\", system_drive()).as_str());
    let code = Wmi::connect(NAMESPACE)?.call("SystemRestore", "Enable", &[("Drive", drive)])?;
    if code == 0 { Ok(()) } else { Err(win32_failure("SystemRestore.Enable", code)) }
}

pub fn creation_frequency() -> Result<Option<u32>, Failure> {
    Ok(registry::number(SETTINGS_KEY, FREQUENCY))
}

pub fn set_creation_frequency(value: Option<u32>) -> Result<(), Failure> {
    let change = || {
        let key = LOCAL_MACHINE.create(SETTINGS_KEY)?;
        match value {
            Some(minutes) => key.set_u32(FREQUENCY, minutes),
            None if key.get_type(FREQUENCY).is_err() => Ok(()),
            None => key.remove_value(FREQUENCY),
        }
    };
    change().map_err(|error| failure(&format!("Changing {FREQUENCY}"), &error))
}

/// RESTOREPOINTINFOW. srrestoreptapi.h packs both structures to one byte.
#[repr(C, packed)]
struct RestorePointInfo {
    event_type: u32,
    restore_point_type: u32,
    sequence: i64,
    description: [u16; 256],
}

/// STATEMGRSTATUS
#[repr(C, packed)]
struct Status {
    code: u32,
    sequence: i64,
}

const BEGIN_SYSTEM_CHANGE: u32 = 100;
const END_SYSTEM_CHANGE: u32 = 101;
const ERROR_SERVICE_DISABLED: u32 = 1058;

type SetRestorePoint = unsafe extern "system" fn(*const RestorePointInfo, *mut Status) -> BOOL;
type RemoveRestorePoint = unsafe extern "system" fn(u32) -> u32;

/// srclient.dll, loaded only when needed and only from System32. It does not exist on Windows Server.
struct Client(HMODULE);

impl Client {
    fn load() -> Result<Self, Failure> {
        // SAFETY: a constant name, searched only in System32.
        unsafe { LoadLibraryExW(w!("srclient.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32) }
            .map(Self)
            .map_err(|error| failure("Loading System Restore (srclient.dll)", &error))
    }

    fn function(&self, name: PCSTR) -> Result<unsafe extern "system" fn() -> isize, Failure> {
        // SAFETY: the module stays loaded while `self` exists.
        unsafe { GetProcAddress(self.0, name) }
            .ok_or_else(|| failure("Finding a System Restore function", &windows::core::Error::from_thread()))
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        // SAFETY: loaded in `load` and released only here.
        let _ = unsafe { FreeLibrary(self.0) };
    }
}

/// Creates a restore point. Success is not proof: Windows also answers it when it decides to create nothing.
pub fn create(name: &str, kind: u32) -> Result<(), Failure> {
    com::start()?;
    let client = Client::load()?;
    let function = client.function(s!("SRSetRestorePointW"))?;
    // SAFETY: this is the documented signature of SRSetRestorePointW.
    let set_restore_point: SetRestorePoint = unsafe { std::mem::transmute(function) };

    let mut info = RestorePointInfo {
        event_type: BEGIN_SYSTEM_CHANGE,
        restore_point_type: kind,
        sequence: 0,
        description: [0; 256],
    };
    let mut description = [0u16; 256];
    for (target, unit) in description.iter_mut().take(255).zip(name.encode_utf16()) {
        *target = unit;
    }
    info.description = description;
    let mut status = Status { code: 0, sequence: 0 };
    // SAFETY: both structures have the layout of the header file and live during the call.
    let done = unsafe { set_restore_point(&info, &mut status) }.as_bool();
    let code = status.code;
    if !done || code != 0 {
        let mut failure = win32_failure("SRSetRestorePointW", code);
        failure.protection_off = code == ERROR_SERVICE_DISABLED;
        return Err(failure);
    }

    // Tells Windows that the change is over. The restore point already exists, so an error here is not a failure.
    info.event_type = END_SYSTEM_CHANGE;
    info.sequence = status.sequence;
    let mut status = Status { code: 0, sequence: 0 };
    // SAFETY: as above.
    let _ = unsafe { set_restore_point(&info, &mut status) };
    Ok(())
}

pub fn remove(sequence: u32) -> Result<(), Failure> {
    com::start()?;
    let client = Client::load()?;
    let function = client.function(s!("SRRemoveRestorePoint"))?;
    // SAFETY: this is the documented signature of SRRemoveRestorePoint.
    let code = unsafe {
        let remove_restore_point: RemoveRestorePoint = std::mem::transmute(function);
        remove_restore_point(sequence)
    };
    if code == 0 { Ok(()) } else { Err(win32_failure("SRRemoveRestorePoint", code)) }
}

const _: () = {
    assert!(size_of::<RestorePointInfo>() == 4 + 4 + 8 + 512);
    assert!(size_of::<Status>() == 4 + 8);
    assert!(size_of::<*const c_void>() == 8, "this program must be built for 64-bit Windows");
};
