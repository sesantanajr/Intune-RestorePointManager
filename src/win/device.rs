//! Facts about the device: clock, time zone, Windows edition, power, disk and the last startup.

use super::{failure, registry, system_drive};
use crate::clock::{Civil, TICKS_PER_SECOND, Utc, Zone, parse_iso};
use crate::engine::{Device, Failure};
use std::time::Duration;
use windows::Win32::Foundation::{FILETIME, HANDLE, SYSTEMTIME, WAIT_ABANDONED, WAIT_OBJECT_0};
use windows::Win32::Security::{GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation};
use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
use windows::Win32::System::EventLog::{
    EVT_HANDLE, EvtClose, EvtNext, EvtQuery, EvtQueryChannelPath, EvtQueryReverseDirection, EvtRender,
    EvtRenderEventXml,
};
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::Win32::System::SystemInformation::{
    ComputerNameNetBIOS, GetComputerNameExW, GetSystemTimePreciseAsFileTime, GetTickCount64,
};
use windows::Win32::System::Threading::{
    GetCurrentProcess, OpenMutexW, OpenProcessToken, ReleaseMutex, SYNCHRONIZATION_SYNCHRONIZE, WaitForSingleObject,
};
use windows::Win32::System::Time::{SystemTimeToTzSpecificLocalTimeEx, TzSpecificLocalTimeToSystemTimeEx};
use windows::core::{HSTRING, Owned, PWSTR, w};

const CURRENT_VERSION: &str = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";

/// First build with everything this program needs (Windows 10 1809).
pub const OLDEST_BUILD: u32 = 17763;

pub fn now() -> Utc {
    // SAFETY: no arguments.
    let FILETIME { dwLowDateTime: low, dwHighDateTime: high } = unsafe { GetSystemTimePreciseAsFileTime() };
    Utc(((u64::from(high) << 32) | u64::from(low)) as i64)
}

/// The time zone configured in Windows, with the daylight saving rules of each year.
pub struct WindowsZone;

impl WindowsZone {
    /// Converts whole seconds with `convert` and applies the difference, so no precision is lost.
    fn shift(ticks: i64, convert: impl FnOnce(&SYSTEMTIME, &mut SYSTEMTIME) -> bool) -> i64 {
        let whole = ticks - ticks.rem_euclid(TICKS_PER_SECOND);
        let c = Civil::from_ticks(whole);
        let input = SYSTEMTIME {
            wYear: c.year as u16,
            wMonth: c.month as u16,
            wDayOfWeek: c.weekday() as u16,
            wDay: c.day as u16,
            wHour: c.hour as u16,
            wMinute: c.minute as u16,
            wSecond: c.second as u16,
            wMilliseconds: 0,
        };
        let mut output = SYSTEMTIME::default();
        if !convert(&input, &mut output) {
            return ticks;
        }
        let converted = Civil::new(
            i32::from(output.wYear),
            u32::from(output.wMonth),
            u32::from(output.wDay),
            u32::from(output.wHour),
            u32::from(output.wMinute),
            u32::from(output.wSecond),
        );
        ticks + converted.as_ticks() - whole
    }
}

impl Zone for WindowsZone {
    fn to_local(&self, utc: Utc) -> Civil {
        // SAFETY: both pointers are valid during the call.
        Civil::from_ticks(Self::shift(utc.0, |input, output| unsafe {
            SystemTimeToTzSpecificLocalTimeEx(None, input, output).is_ok()
        }))
    }

    fn to_utc(&self, local: Civil) -> Utc {
        // SAFETY: both pointers are valid during the call.
        Utc(Self::shift(local.as_ticks(), |input, output| unsafe {
            TzSpecificLocalTimeToSystemTimeEx(None, input, output).is_ok()
        }))
    }
}

pub fn read() -> Device {
    let build = registry::text(CURRENT_VERSION, "CurrentBuildNumber").unwrap_or_default();
    let revision = registry::number(CURRENT_VERSION, "UBR").unwrap_or(0);
    Device {
        computer: computer_name(),
        build: format!("{build}.{revision}"),
        is_client: registry::text(CURRENT_VERSION, "InstallationType").is_none_or(|kind| kind == "Client"),
        id: registry::text(r"SOFTWARE\Microsoft\Cryptography", "MachineGuid").unwrap_or_else(computer_name),
    }
}

/// `Windows 11 Enterprise 24H2 (26100.4061)`
pub fn windows_name(device: &Device) -> String {
    let text = |name| registry::text(CURRENT_VERSION, name).unwrap_or_default();
    // Windows 11 still says "Windows 10" in this value.
    let mut product = text("ProductName");
    let build = device.build.split('.').next().and_then(|build| build.parse::<u32>().ok()).unwrap_or(0);
    if device.is_client && build >= 22000 {
        product = product.replace("Windows 10", "Windows 11");
    }
    format!("{product} {} ({})", text("DisplayVersion"), device.build)
}

fn computer_name() -> String {
    let mut buffer = [0u16; 64];
    let mut length = buffer.len() as u32;
    // SAFETY: `length` holds the size of the buffer and receives the length of the name.
    match unsafe { GetComputerNameExW(ComputerNameNetBIOS, Some(PWSTR(buffer.as_mut_ptr())), &mut length) } {
        Ok(()) => String::from_utf16_lossy(&buffer[..length as usize]),
        Err(_) => String::new(),
    }
}

/// True only when Windows is sure that the device runs on battery.
pub fn on_battery() -> bool {
    const OFFLINE: u8 = 0;
    let mut status = SYSTEM_POWER_STATUS::default();
    // SAFETY: `status` is valid during the call.
    unsafe { GetSystemPowerStatus(&mut status) }.is_ok() && status.ACLineStatus == OFFLINE
}

/// Size and free space of the Windows drive, in bytes.
pub fn disk_space() -> Result<(u64, u64), Failure> {
    let (mut total, mut free) = (0, 0);
    let drive = HSTRING::from(system_drive() + "\\");
    // SAFETY: the pointers are valid during the call.
    unsafe { GetDiskFreeSpaceExW(&drive, None, Some(&mut total), Some(&mut free)) }
        .map_err(|error| failure("Reading the free space", &error))?;
    Ok((total, free))
}

pub fn is_elevated() -> bool {
    let mut token = HANDLE::default();
    let mut elevation = TOKEN_ELEVATION::default();
    let size = size_of::<TOKEN_ELEVATION>() as u32;
    // SAFETY: `elevation` is large enough for this information class; the token is closed by `Owned`.
    unsafe {
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).is_err() {
            return false;
        }
        let token = Owned::new(token);
        let mut returned = 0;
        GetTokenInformation(*token, TokenElevation, Some((&raw mut elevation).cast()), size, &mut returned).is_ok()
            && elevation.TokenIsElevated != 0
    }
}

/// Waits until Windows Installer is not installing anything, up to `patience`. Windows Installer owns this mutex during
/// each installation, and other installers use it in the same way.
pub fn wait_for_installer(patience: Duration) {
    // SAFETY: the handle is closed by `Owned`, and the mutex is released as soon as it is obtained.
    unsafe {
        let Ok(mutex) = OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, false, w!("Global\\_MSIExecute")) else { return };
        let mutex = Owned::new(mutex);
        let answer = WaitForSingleObject(*mutex, patience.as_millis() as u32);
        if answer == WAIT_OBJECT_0 || answer == WAIT_ABANDONED {
            let _ = ReleaseMutex(*mutex);
        }
    }
}

/// When the current Windows session began. With Fast Startup, "shut down" hibernates the kernel and the tick counter
/// goes on, so the event that records each startup is checked too.
pub fn session_start() -> Option<Utc> {
    let now = now();
    // SAFETY: no arguments.
    let uptime = unsafe { GetTickCount64() } as i64 * (TICKS_PER_SECOND / 1000);
    let boot = Utc(now.0 - uptime);
    let fast_startup = last_startup_event().filter(|start| *start > boot && *start <= now);
    Some(fast_startup.unwrap_or(boot))
}

/// Time of the newest Kernel-Boot event 27 that is a startup: BootType 0 (full) or 1 (Fast Startup). 2 is a resume from
/// hibernation.
fn last_startup_event() -> Option<Utc> {
    struct Handle(EVT_HANDLE);
    impl Drop for Handle {
        fn drop(&mut self) {
            // SAFETY: the handle is open and closed only here.
            let _ = unsafe { EvtClose(self.0) };
        }
    }
    let query = w!("*[System[Provider[@Name='Microsoft-Windows-Kernel-Boot'] and EventID=27]]");
    let flags = EvtQueryChannelPath.0 | EvtQueryReverseDirection.0;
    // SAFETY: every handle is owned by `Handle`; the buffers are valid during each call.
    unsafe {
        let results = Handle(EvtQuery(None, w!("System"), query, flags).ok()?);
        for _ in 0..50 {
            let mut events = [0isize; 1];
            let mut returned = 0;
            EvtNext(results.0, &mut events, 2000, 0, &mut returned).ok()?;
            let event = Handle(EVT_HANDLE(events[0]));
            let mut buffer = vec![0u16; 4096];
            let (mut used, mut properties) = (0, 0);
            let size = (buffer.len() * 2) as u32;
            let target = Some(buffer.as_mut_ptr().cast());
            EvtRender(None, event.0, EvtRenderEventXml.0, size, target, &mut used, &mut properties).ok()?;
            let xml = String::from_utf16_lossy(&buffer[..(used as usize / 2).min(buffer.len())]);
            if let Some(start) = parse_startup_event(&xml) {
                return Some(start);
            }
        }
    }
    None
}

fn parse_startup_event(xml: &str) -> Option<Utc> {
    fn after<'a>(xml: &'a str, start: &str, end: char) -> Option<&'a str> {
        let from = xml.find(start)? + start.len();
        let length = xml[from..].find(end)?;
        Some(&xml[from..from + length])
    }
    // Windows writes attributes with single quotes.
    let xml = xml.replace('"', "'");
    let kind = after(&xml, "<Data Name='BootType'>", '<')?;
    if !matches!(kind.trim_start_matches("0x"), "0" | "1") {
        return None;
    }
    parse_iso(after(&xml, "SystemTime='", '\'')?, &crate::clock::FixedZone(0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_time_matches_windows() {
        let now = now();
        let zone = WindowsZone;
        let local = zone.to_local(now);
        assert_eq!(zone.to_utc(local), now);
        // SAFETY: no arguments.
        let expected = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
        assert_eq!((local.day, local.hour), (u32::from(expected.wDay), u32::from(expected.wHour)));
        assert!(zone.offset_minutes(now).abs() <= 14 * 60);
    }

    #[test]
    fn startup_events() {
        let event = |kind: &str| {
            format!(
                "<Event><System><Provider Name='Microsoft-Windows-Kernel-Boot'/><EventID>27</EventID>\
                 <TimeCreated SystemTime='2026-12-21T11:03:12.1234567Z'/></System>\
                 <EventData><Data Name='BootType'>{kind}</Data></EventData></Event>"
            )
        };
        let expected = parse_iso("2026-12-21T11:03:12.1234567Z", &crate::clock::FixedZone(0));
        assert_eq!(parse_startup_event(&event("0x0")), expected);
        assert_eq!(parse_startup_event(&event("0x1").replace('\'', "\"")), expected);
        assert_eq!(parse_startup_event(&event("1")), expected);
        assert_eq!(parse_startup_event(&event("0x2")), None);
        assert_eq!(parse_startup_event("<Event/>"), None);
    }

    #[test]
    fn this_device() {
        let device = read();
        assert!(!device.computer.is_empty() && !device.id.is_empty());
        assert!(device.build.split('.').next().unwrap().parse::<u32>().unwrap() >= OLDEST_BUILD);
        let (total, free) = disk_space().unwrap();
        assert!(total > free && free > 0);
        let start = session_start().unwrap();
        assert!(start < now());
        println!("{device:?} {} {}", windows_name(&device), WindowsZone.to_local(start));
    }
}
