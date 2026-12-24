//! Events in the Application log, where any monitoring tool can read them.

use crate::engine::{Event, Level};
use windows::Win32::System::EventLog::{
    DeregisterEventSource, EVENTLOG_ERROR_TYPE, EVENTLOG_INFORMATION_TYPE, EVENTLOG_WARNING_TYPE, RegisterEventSourceW,
    ReportEventW,
};
use windows::core::{HSTRING, PCWSTR};
use windows_registry::LOCAL_MACHINE;

pub const SOURCE: &str = "RestorePointManager";
const SOURCE_KEY: &str = r"SYSTEM\CurrentControlSet\Services\EventLog\Application\RestorePointManager";

/// Part of every Windows 10 and 11: the texts that .NET programs use, where the text of any event id is the message
/// itself. With the texts inside this program, whoever reads events would keep the file open and delay upgrades.
const MESSAGE_FILE: &str = r"%SystemRoot%\Microsoft.NET\Framework\v4.0.30319\EventLogMessages.dll";

/// Writes an event. Problems are ignored: the log file and the state key have the same information.
pub fn write(event: Event, text: &str) {
    register_source();
    let kind = match event.level() {
        Level::Error => EVENTLOG_ERROR_TYPE,
        Level::Warning => EVENTLOG_WARNING_TYPE,
        Level::Info | Level::Debug => EVENTLOG_INFORMATION_TYPE,
    };
    let text = HSTRING::from(text);
    // SAFETY: the strings live during the call and the handle is closed right after.
    unsafe {
        let Ok(source) = RegisterEventSourceW(PCWSTR::null(), &HSTRING::from(SOURCE)) else { return };
        let _ = ReportEventW(source, kind, 0, event as u32, None, 0, Some(&[PCWSTR(text.as_ptr())]), None);
        let _ = DeregisterEventSource(source);
    }
}

/// The installer registers the source. This repairs it, for example after the uninstall script of version 1, which
/// deletes the source that both versions share.
fn register_source() {
    if LOCAL_MACHINE.open(SOURCE_KEY).and_then(|key| key.get_string("EventMessageFile")).is_ok() {
        return;
    }
    if let Ok(key) = LOCAL_MACHINE.create(SOURCE_KEY) {
        let _ = key.set_expand_string("EventMessageFile", MESSAGE_FILE);
        let _ = key.set_u32("TypesSupported", 7);
    }
}

pub fn unregister_source() {
    let _ = LOCAL_MACHINE.remove_tree(SOURCE_KEY);
}
