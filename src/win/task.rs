//! The scheduled task that runs the engine.

use super::{com, failure};
use crate::VERSION;
use crate::clock::{Civil, TICKS_PER_DAY};
use crate::engine::{Failure, STARTUP_DELAY_MINUTES, TASK_MINUTES};
use std::path::Path;
use std::time::{Duration, Instant};
use windows::Win32::Foundation::VARIANT_BOOL;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::Win32::System::TaskScheduler::{
    IRegisteredTask, ITaskFolder, ITaskService, TASK_CREATE_OR_UPDATE, TASK_LOGON_SERVICE_ACCOUNT, TASK_STATE,
    TASK_STATE_DISABLED, TASK_STATE_QUEUED, TASK_STATE_READY, TASK_STATE_RUNNING, TaskScheduler,
};
use windows::Win32::System::Variant::VARIANT;
use windows::core::{BSTR, Error, Result};

pub const FOLDER: &str = r"\Jornada365";
pub const NAME: &str = "Restore Point Manager";
pub const VERSION_1_NAME: &str = "RestorePointManager";

/// SYSTEM and Administrators control the task; users can see it, which helps support.
const PERMISSIONS: &str = "O:BAG:SYD:P(A;;FA;;;SY)(A;;FA;;;BA)(A;;FR;;;BU)";

const FILE_NOT_FOUND: u32 = 0x8007_0002;
const PATH_NOT_FOUND: u32 = 0x8007_0003;

fn is_missing(error: &Error) -> bool {
    matches!(error.code().0 as u32, FILE_NOT_FOUND | PATH_NOT_FOUND)
}

fn connect() -> std::result::Result<ITaskService, Failure> {
    com::start()?;
    let nothing = VARIANT::default();
    // SAFETY: plain COM calls with values that live during each call.
    unsafe {
        CoCreateInstance::<_, ITaskService>(&TaskScheduler, None, CLSCTX_INPROC_SERVER)
            .and_then(|service| service.Connect(&nothing, &nothing, &nothing, &nothing).map(|()| service))
    }
    .map_err(|error| failure("Connecting to Task Scheduler", &error))
}

fn find(service: &ITaskService, name: &str) -> Result<Option<(ITaskFolder, IRegisteredTask)>> {
    // SAFETY: plain COM calls with values that live during each call.
    let found = unsafe {
        service.GetFolder(&BSTR::from(FOLDER)).and_then(|folder| {
            let task = folder.GetTask(&BSTR::from(name))?;
            Ok((folder, task))
        })
    };
    match found {
        Ok(found) => Ok(Some(found)),
        Err(error) if is_missing(&error) => Ok(None),
        Err(error) => Err(error),
    }
}

/// Creates the task, or replaces it with this version.
pub fn register(program: &Path) -> std::result::Result<(), Failure> {
    let service = connect()?;
    let register = || -> Result<()> {
        // SAFETY: plain COM calls with values that live during each call.
        unsafe {
            let folder = match service.GetFolder(&BSTR::from(FOLDER)) {
                Err(error) if is_missing(&error) => {
                    let root = service.GetFolder(&BSTR::from("\\"))?;
                    root.CreateFolder(&BSTR::from(FOLDER), &VARIANT::default())?
                }
                other => other?,
            };
            folder.RegisterTask(
                &BSTR::from(NAME),
                &BSTR::from(definition(program)),
                TASK_CREATE_OR_UPDATE.0,
                &VARIANT::from("S-1-5-18"),
                &VARIANT::default(),
                TASK_LOGON_SERVICE_ACCOUNT,
                &VARIANT::from(PERMISSIONS),
            )?;
        }
        Ok(())
    };
    register().map_err(|error| failure("Creating the scheduled task", &error))
}

pub fn start() -> std::result::Result<(), Failure> {
    let service = connect()?;
    let what = "Starting the scheduled task";
    let (_, task) = find(&service, NAME)
        .map_err(|error| failure(what, &error))?
        .ok_or_else(|| Failure::new("The scheduled task does not exist."))?;
    // SAFETY: plain COM call.
    unsafe { task.Run(&VARIANT::default()) }.map(drop).map_err(|error| failure(what, &error))
}

/// Stops a running instance and waits for it to end, so its files can be replaced.
pub fn stop(name: &str) -> std::result::Result<(), Failure> {
    let service = connect()?;
    match find(&service, name).map_err(|error| failure("Finding the scheduled task", &error))? {
        Some((_, task)) => stop_task(&task).map_err(|error| failure("Stopping the scheduled task", &error)),
        None => Ok(()),
    }
}

fn stop_task(task: &IRegisteredTask) -> Result<()> {
    let limit = Instant::now() + Duration::from_secs(20);
    // SAFETY: plain COM calls.
    unsafe {
        while task.GetInstances(0)?.Count()? > 0 {
            if Instant::now() > limit {
                break;
            }
            task.Stop(0)?;
            std::thread::sleep(Duration::from_millis(250));
        }
    }
    Ok(())
}

/// Stops and deletes a task. Returns false when it did not exist.
pub fn delete(name: &str) -> std::result::Result<bool, Failure> {
    let service = connect()?;
    let delete = || -> Result<bool> {
        let Some((folder, task)) = find(&service, name)? else { return Ok(false) };
        // Deleting works even while it runs, but its files could not be removed.
        let _ = stop_task(&task);
        // SAFETY: plain COM calls with values that live during each call.
        unsafe {
            folder.DeleteTask(&BSTR::from(name), 0)?;
            // Other Jornada 365 tasks may live in the same folder; Windows only deletes it when it is empty.
            let _ = service.GetFolder(&BSTR::from("\\")).and_then(|root| root.DeleteFolder(&BSTR::from(FOLDER), 0));
        }
        Ok(true)
    };
    delete().map_err(|error| failure("Deleting the scheduled task", &error))
}

#[derive(Clone, Debug)]
pub struct TaskStatus {
    pub enabled: bool,
    pub state: &'static str,
    /// Local time.
    pub last_run: Option<Civil>,
    pub last_result: u32,
    pub next_run: Option<Civil>,
}

pub fn status() -> std::result::Result<Option<TaskStatus>, Failure> {
    let service = connect()?;
    let read = || -> Result<Option<TaskStatus>> {
        let Some((_, task)) = find(&service, NAME)? else { return Ok(None) };
        // SAFETY: plain COM calls.
        unsafe {
            Ok(Some(TaskStatus {
                enabled: task.Enabled()? != VARIANT_BOOL(0),
                state: state_name(task.State()?),
                last_run: task.LastRunTime().ok().and_then(from_ole_date),
                last_result: task.LastTaskResult()? as u32,
                next_run: task.NextRunTime().ok().and_then(from_ole_date),
            }))
        }
    };
    read().map_err(|error| failure("Reading the scheduled task", &error))
}

fn state_name(state: TASK_STATE) -> &'static str {
    match state {
        TASK_STATE_DISABLED => "Disabled",
        TASK_STATE_QUEUED => "Queued",
        TASK_STATE_READY => "Ready",
        TASK_STATE_RUNNING => "Running",
        _ => "Unknown",
    }
}

/// OLE automation date: days since 1899-12-30. Task Scheduler uses 1899-11-30 and similar dates for "never".
fn from_ole_date(date: f64) -> Option<Civil> {
    if !(40_000.0..200_000.0).contains(&date) {
        return None;
    }
    let seconds = (date * 86_400.0).round() as i64;
    let ticks = Civil::new(1899, 12, 30, 0, 0, 0).as_ticks() + seconds * (TICKS_PER_DAY / 86_400);
    Some(Civil::from_ticks(ticks))
}

/// Task definition. Low priority (7) also means low disk priority; nothing here wakes the device or needs the network.
fn definition(program: &Path) -> String {
    let program = program.display().to_string().replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    format!(
        r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.4" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo>
    <Author>Jornada 365</Author>
    <Version>{VERSION}</Version>
    <Description>Creates Windows restore points as defined by the Restore Point Manager policy (Intune or Group Policy). https://github.com/sesantanajr/Intune-RestorePointManager</Description>
    <URI>{FOLDER}\{NAME}</URI>
  </RegistrationInfo>
  <Triggers>
    <BootTrigger>
      <Enabled>true</Enabled>
      <Delay>PT{STARTUP_DELAY_MINUTES}M</Delay>
    </BootTrigger>
    <TimeTrigger>
      <Repetition>
        <Interval>PT{TASK_MINUTES}M</Interval>
        <StopAtDurationEnd>false</StopAtDurationEnd>
      </Repetition>
      <StartBoundary>2020-01-01T00:00:00</StartBoundary>
      <Enabled>true</Enabled>
    </TimeTrigger>
  </Triggers>
  <Principals>
    <Principal id="Author">
      <UserId>S-1-5-18</UserId>
      <RunLevel>HighestAvailable</RunLevel>
    </Principal>
  </Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <AllowHardTerminate>true</AllowHardTerminate>
    <StartWhenAvailable>true</StartWhenAvailable>
    <RunOnlyIfNetworkAvailable>false</RunOnlyIfNetworkAvailable>
    <IdleSettings>
      <StopOnIdleEnd>false</StopOnIdleEnd>
      <RestartOnIdle>false</RestartOnIdle>
    </IdleSettings>
    <AllowStartOnDemand>true</AllowStartOnDemand>
    <Enabled>true</Enabled>
    <Hidden>false</Hidden>
    <RunOnlyIfIdle>false</RunOnlyIfIdle>
    <WakeToRun>false</WakeToRun>
    <ExecutionTimeLimit>PT1H</ExecutionTimeLimit>
    <Priority>7</Priority>
  </Settings>
  <Actions Context="Author">
    <Exec>
      <Command>"{program}"</Command>
      <Arguments>run</Arguments>
    </Exec>
  </Actions>
</Task>
"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn definition_is_valid_xml() {
        let xml = definition(Path::new(r"C:\Program Files\A & B\RestorePointManager.exe"));
        let xml = xml.split_once("?>").unwrap().1.trim_start().to_owned();
        let document = roxmltree::Document::parse(&xml).unwrap();
        let text = |name: &str| document.descendants().find(|node| node.has_tag_name(name)).unwrap().text().unwrap();
        let text = |name: &str| {
            document
                .descendants()
                .find(|node| node.tag_name().name() == name)
                .and_then(|node| node.text())
                .unwrap_or_else(|| text(name))
        };
        assert_eq!(text("Command"), "\"C:\\Program Files\\A & B\\RestorePointManager.exe\"");
        assert_eq!((text("Arguments"), text("Delay"), text("Interval")), ("run", "PT5M", "PT15M"));
    }

    #[test]
    fn dates() {
        // 2026-12-24 12:00 is day 46380.5.
        assert_eq!(from_ole_date(46_380.5), Some(Civil::new(2026, 12, 24, 12, 0, 0)));
        assert_eq!(from_ole_date(0.0), None);
        assert_eq!(from_ole_date(f64::NAN), None);
    }
}
