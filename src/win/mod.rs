//! Everything that talks to Windows.

pub mod com;
pub mod device;
pub mod diagnose;
pub mod eventlog;
pub mod host;
pub mod lock;
pub mod log;
pub mod previous;
pub mod registry;
pub mod report;
pub mod restore;
pub mod setup;
pub mod storage;
pub mod task;
pub mod wmi;

use crate::engine::Failure;
use std::path::PathBuf;
use windows::Win32::Foundation::WIN32_ERROR;
use windows::core::{Error, HRESULT};

/// Turns a Windows error into text: what was attempted, the code and the message of Windows.
pub fn failure(what: &str, error: &Error) -> Failure {
    let code = error.code();
    let message = wmi_message(code).map_or_else(|| error.message(), str::to_owned);
    let message = message.trim();
    let separator = if message.is_empty() { "" } else { " " };
    Failure::new(format!("{what} failed (0x{:08X}){separator}{message}", code.0))
}

/// Same, for functions that return a Win32 error code.
pub fn win32_failure(what: &str, code: u32) -> Failure {
    failure(what, &Error::from_hresult(WIN32_ERROR(code).to_hresult()))
}

pub fn io_failure(what: &str, error: &std::io::Error) -> Failure {
    match error.raw_os_error() {
        Some(code) => win32_failure(what, code as u32),
        None => Failure::new(format!("{what} failed: {error}")),
    }
}

/// WMI codes have no text in the system message table.
fn wmi_message(code: HRESULT) -> Option<&'static str> {
    Some(match code.0 as u32 {
        0x8004_1001 => "WMI: generic failure.",
        0x8004_1002 => "WMI: not found.",
        0x8004_1003 => "WMI: access denied. Use an elevated prompt.",
        0x8004_1008 => "WMI: invalid parameter.",
        0x8004_100E => "WMI: the namespace does not exist.",
        0x8004_1010 => "WMI: the class does not exist.",
        0x8004_1013 => "WMI: the provider could not be loaded.",
        0x8004_1014 => "WMI: the component failed to initialize.",
        0x8004_106C => "WMI: quota exceeded.",
        _ => return None,
    })
}

/// `C:\Windows`, from Windows itself. Environment variables can be changed by the user of an elevated prompt.
pub fn windows_directory() -> PathBuf {
    let mut buffer = [0u16; 260];
    // SAFETY: the buffer is valid for its whole length.
    let length =
        unsafe { windows::Win32::System::SystemInformation::GetSystemWindowsDirectoryW(Some(&mut buffer)) } as usize;
    if length == 0 || length >= buffer.len() {
        return PathBuf::from(r"C:\Windows");
    }
    PathBuf::from(String::from_utf16_lossy(&buffer[..length]))
}

/// `C:`
pub fn system_drive() -> String {
    let directory = windows_directory();
    let text = directory.to_string_lossy();
    text.get(..2).filter(|drive| drive.ends_with(':')).unwrap_or("C:").to_owned()
}

/// Where the log and the lock file live. Standard users can read it, only administrators can write to it.
pub fn log_directory() -> PathBuf {
    windows_directory().join(r"Logs\RestorePointManager")
}
