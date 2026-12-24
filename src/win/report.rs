//! What people and scripts read: the `status`, `list` and `detect` commands.

use super::device::{self, WindowsZone};
use super::registry::{self, RegistryStore};
use super::{restore, task};
use crate::VERSION;
use crate::clock::{TICKS_PER_DAY, Utc, Zone};
use crate::engine::Failure;
use crate::json::Json;
use crate::policy::Policy;
use crate::state::{self, Store};
use std::io::Write;

/// Days without a run after which the scheduled task is considered broken. Long, because devices take vacations.
const STALE_DAYS: i64 = 7;

/// Hours a new installation has for its first run, which waits for Windows Installer and for the device to start.
const FIRST_RUN_HOURS: i64 = 24;

/// Prints a line. A closed pipe is not an error.
pub fn print(text: &str) {
    let _ = writeln!(std::io::stdout().lock(), "{text}");
}

/// Everything the state key says, plus the policy.
struct Status {
    store: RegistryStore,
    policy: Policy,
}

impl Status {
    fn read() -> Result<Self, Failure> {
        Ok(Self { store: RegistryStore::read_only(), policy: Policy::read(&registry::read_policy()?) })
    }

    fn text(&self, name: &str) -> Option<String> {
        self.store.text(name).filter(|text| !text.is_empty())
    }

    fn time(&self, name: &str) -> Option<Utc> {
        state::time(&self.store, name, &WindowsZone)
    }

    /// `2026-12-24 12:00:03`, or a dash.
    fn local(&self, name: &str) -> String {
        self.time(name).map_or_else(|| "-".to_owned(), |time| WindowsZone.to_local(time).to_string())
    }
}

pub fn status(json: bool) -> Result<bool, Failure> {
    let status = Status::read()?;
    let schedule = if status.policy.enabled { status.policy.describe_schedule() } else { "not enabled".to_owned() };
    let owned = state::owned(&status.store).len();
    let failures = status.store.number(state::CONSECUTIVE_FAILURES).unwrap_or(0);
    let text = |name| status.text(name);
    if json {
        let last = text(state::LAST_CREATED_NAME).map_or(Json::Null, |name| {
            Json::Object(vec![
                ("name", Json::text(name)),
                ("time", Json::optional(text(state::LAST_CREATED_TIME))),
                (
                    "sequence",
                    status.store.number(state::LAST_CREATED_SEQUENCE).map_or(Json::Null, |n| Json::Int(n.into())),
                ),
            ])
        });
        let report = Json::Object(vec![
            ("version", Json::text(VERSION)),
            ("windows", Json::text(device::windows_name(&device::read()))),
            ("health", Json::optional(text(state::HEALTH))),
            ("policyEnabled", Json::Bool(status.policy.enabled)),
            ("schedule", Json::text(schedule)),
            ("policyWarnings", Json::List(status.policy.warnings.iter().map(Json::text).collect())),
            ("lastCheck", Json::optional(text(state::LAST_RUN))),
            ("lastResult", Json::optional(text(state::LAST_RESULT))),
            ("lastResultTime", Json::optional(text(state::LAST_RESULT_TIME))),
            ("lastMessage", Json::optional(text(state::LAST_MESSAGE))),
            ("lastRestorePoint", last),
            ("nextRestorePoint", Json::optional(text(state::NEXT_DUE))),
            ("restorePointsCreatedHere", Json::Int(owned as i64)),
            ("consecutiveFailures", Json::Int(failures.into())),
        ]);
        print(&report.to_string());
        return Ok(true);
    }

    let or_dash = |name| text(name).unwrap_or_else(|| "-".to_owned());
    let next = match status.time(state::NEXT_DUE) {
        Some(next) => WindowsZone.to_local(next).to_string(),
        None if status.policy.enabled && !status.policy.has_time_of_day() => "when the device starts".to_owned(),
        None => "-".to_owned(),
    };
    let last = match text(state::LAST_CREATED_NAME) {
        Some(name) => format!("{name} ({})", status.local(state::LAST_CREATED_TIME)),
        None => "-".to_owned(),
    };
    let result = format!("{} ({})", or_dash(state::LAST_RESULT), status.local(state::LAST_RESULT_TIME));
    let mut rows = vec![
        ("Health", or_dash(state::HEALTH)),
        ("Policy", schedule),
        ("Last restore point", last),
        ("Next restore point", next),
        ("Last result", result),
        ("", or_dash(state::LAST_MESSAGE)),
        ("Last check", status.local(state::LAST_RUN)),
        ("Created here", format!("{owned} restore point{} still on this device", if owned == 1 { "" } else { "s" })),
        ("Windows", device::windows_name(&device::read())),
    ];
    if failures > 0 {
        rows.push(("Failures in a row", failures.to_string()));
    }
    rows.extend(status.policy.warnings.iter().map(|warning| ("Invalid value", warning.clone())));
    print(&format!("Restore Point Manager {VERSION}\n"));
    for (label, value) in rows {
        print(&format!("{label:<20}{value}"));
    }
    Ok(true)
}

pub fn list(json: bool) -> Result<bool, Failure> {
    let points = restore::list()?;
    let owned = state::owned(&RegistryStore::read_only());
    let is_ours = |point: &_| owned.iter().any(|mine| mine.matches(point));
    let kind = |kind: u32| match kind {
        0 => "Application install",
        1 => "Application uninstall",
        6 => "Restore",
        7 | 12 => "Settings change",
        10 => "Driver install",
        16 => "Critical update",
        18 => "Windows Update",
        _ => "Other",
    };
    if json {
        let rows = points
            .iter()
            .map(|point| {
                Json::Object(vec![
                    ("sequence", Json::Int(point.sequence.into())),
                    ("name", Json::text(&point.description)),
                    ("time", Json::optional(point.created.map(|time| crate::clock::format_iso(time, &WindowsZone)))),
                    ("type", Json::Int(point.kind.into())),
                    ("createdHere", Json::Bool(is_ours(point))),
                ])
            })
            .collect();
        print(&Json::List(rows).to_string());
        return Ok(true);
    }
    if points.is_empty() {
        print("This device has no restore points.");
        return Ok(true);
    }
    print("Sequence  Created              Here  Type                   Name");
    for point in &points {
        let created = point.created.map_or_else(|| "-".to_owned(), |time| WindowsZone.to_local(time).to_string());
        let here = if is_ours(point) { "yes" } else { "no" };
        print(&format!("{:<10}{created:<21}{here:<6}{:<23}{}", point.sequence, kind(point.kind), point.description));
    }
    Ok(true)
}

/// One line for Remediations and other scripts. The result is false when someone should look at the device.
pub fn detect() -> Result<bool, Failure> {
    let status = Status::read()?;
    let text = |name| status.text(name).unwrap_or_else(|| "-".to_owned());
    let now = device::now();
    let is_new = status
        .time(state::INSTALLED_AT)
        .is_some_and(|installed| (0..FIRST_RUN_HOURS * 60).contains(&now.minutes_since(installed)));
    let problem = match task::status() {
        Ok(None) => Some("the scheduled task is missing".to_owned()),
        Ok(Some(task)) if !task.enabled => Some("the scheduled task is disabled".to_owned()),
        // Without permission to see the task, the last run says enough.
        _ => match status.time(state::LAST_RUN) {
            None if is_new => None,
            None => Some("the engine never ran".to_owned()),
            Some(last) if now.0 - last.0 > STALE_DAYS * TICKS_PER_DAY => {
                Some(format!("the engine has not run since {}", status.local(state::LAST_RUN)))
            }
            Some(_) if text(state::HEALTH) == "Failing" => Some(text(state::LAST_MESSAGE)),
            Some(_) => None,
        },
    };
    let health = match status.text(state::HEALTH) {
        _ if problem.is_some() => "Problem".to_owned(),
        Some(health) => health,
        None => "Installed, waiting for the first run".to_owned(),
    };
    let mut line = format!(
        "{health} | {VERSION} | Result: {} | Last check: {} | Last restore point: {} ({})",
        text(state::LAST_RESULT),
        status.local(state::LAST_RUN),
        text(state::LAST_CREATED_NAME),
        status.local(state::LAST_CREATED_TIME),
    );
    if let Some(problem) = &problem {
        line.push_str(&format!(" | {problem}"));
    }
    print(&line);
    Ok(problem.is_none())
}
