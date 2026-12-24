//! Space that Windows reserves for restore points (shadow copy storage) on the Windows drive.

use super::wmi::{Object, Wmi};
use super::{device, failure, system_drive};
use crate::engine::{Failure, Storage};
use windows::Win32::Storage::FileSystem::GetVolumeNameForVolumeMountPointW;
use windows::Win32::System::Variant::VARIANT;
use windows::core::HSTRING;

/// Windows does not accept a smaller limit.
const SMALLEST_LIMIT: u64 = 320 << 20;

/// The association between the Windows drive and its storage. `None` until Windows creates one.
fn find(wmi: &Wmi) -> Result<Option<Object>, Failure> {
    let volume = volume_id()?;
    Ok(wmi
        .query("SELECT * FROM Win32_ShadowStorage")?
        .into_iter()
        .find(|object| object.text("Volume").is_some_and(|path| path.to_ascii_lowercase().contains(&volume))))
}

pub fn read() -> Result<Option<Storage>, Failure> {
    let (volume, _) = device::disk_space()?;
    Ok(find(&Wmi::connect(r"root\cimv2")?)?.map(|object| Storage {
        used: object.number("UsedSpace").unwrap_or(0),
        limit: object.number("MaxSpace").unwrap_or(u64::MAX),
        volume,
    }))
}

/// Limits the storage to a percentage of the drive. This changes the WMI object instead of running
/// `vssadmin resize shadowstorage`, a command that security products report as ransomware behavior.
pub fn limit(percent: u32) -> Result<(), Failure> {
    let (volume, _) = device::disk_space()?;
    let bytes = (u128::from(volume) * u128::from(percent) / 100) as u64;
    let wmi = Wmi::connect(r"root\cimv2")?;
    let object = find(&wmi)?.ok_or_else(|| Failure::new("Windows has not reserved storage for restore points yet."))?;
    let value = VARIANT::from(bytes.max(SMALLEST_LIMIT).to_string().as_str());
    wmi.update(&object, "MaxSpace", &value)
}

/// `volume{...}` of the Windows drive, in lower case.
fn volume_id() -> Result<String, Failure> {
    let mut buffer = [0u16; 64];
    let drive = HSTRING::from(system_drive() + "\\");
    // SAFETY: the buffer is valid for its whole length.
    unsafe { GetVolumeNameForVolumeMountPointW(&drive, &mut buffer) }
        .map_err(|error| failure("Reading the volume name", &error))?;
    let text = String::from_utf16_lossy(&buffer).to_ascii_lowercase();
    let start = text.find("volume{").ok_or_else(|| Failure::new("The volume has no name."))?;
    let end = text.find('}').ok_or_else(|| Failure::new("The volume has no name."))?;
    Ok(text[start..=end].to_owned())
}

#[cfg(test)]
mod tests {
    #[test]
    fn volume_of_the_windows_drive() {
        let id = super::volume_id().unwrap();
        assert!(id.starts_with("volume{") && id.ends_with('}') && id.len() == 44, "{id}");
    }
}
