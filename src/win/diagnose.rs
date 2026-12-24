//! The `diagnose` command: checks everything a restore point needs and says how to fix what is wrong.

use super::device::{self, OLDEST_BUILD, WindowsZone};
use super::registry::{self, RegistryStore};
use super::report::print;
use super::{log, previous, restore, storage, task};
use crate::VERSION;
use crate::clock::Zone;
use crate::engine::Failure;
use crate::json::Json;
use crate::policy::Policy;
use crate::state::{self, Store};

/// Windows stops System Restore below this.
const LEAST_FREE_SPACE: u64 = 300 << 20;
/// Room for about one restore point.
const SMALL_STORAGE: u64 = 2 << 30;
/// Windows 11 24H2 and later only go back to a restore point that passes security checks. Age is one of them.
const BUILD_WITH_60_DAYS: u32 = 26100;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Verdict {
    Ok,
    Warning,
    Failed,
}

impl Verdict {
    fn name(self) -> &'static str {
        match self {
            Self::Ok => "OK",
            Self::Warning => "WARN",
            Self::Failed => "FAIL",
        }
    }
}

struct Check {
    name: &'static str,
    verdict: Verdict,
    detail: String,
    fix: &'static str,
}

#[derive(Default)]
struct Checks(Vec<Check>);

impl Checks {
    fn ok(&mut self, name: &'static str, detail: impl Into<String>) {
        self.0.push(Check { name, verdict: Verdict::Ok, detail: detail.into(), fix: "" });
    }

    fn warn(&mut self, name: &'static str, detail: impl Into<String>, fix: &'static str) {
        self.0.push(Check { name, verdict: Verdict::Warning, detail: detail.into(), fix });
    }

    fn fail(&mut self, name: &'static str, detail: impl Into<String>, fix: &'static str) {
        self.0.push(Check { name, verdict: Verdict::Failed, detail: detail.into(), fix });
    }
}

pub fn run(json: bool) -> Result<bool, Failure> {
    let policy = Policy::read(&registry::read_policy()?);
    let mut checks = Checks::default();
    let elevated = device::is_elevated();
    windows(&mut checks, elevated);
    policies(&mut checks, &policy);
    engine(&mut checks);
    services(&mut checks);
    protection(&mut checks, &policy, elevated);
    last_result(&mut checks);

    let passed = checks.0.iter().all(|check| check.verdict != Verdict::Failed);
    if json {
        let rows = checks
            .0
            .iter()
            .map(|check| {
                Json::Object(vec![
                    ("check", Json::text(check.name)),
                    ("status", Json::text(check.verdict.name())),
                    ("detail", Json::text(&check.detail)),
                    ("fix", Json::optional(Some(check.fix).filter(|fix| !fix.is_empty()))),
                ])
            })
            .collect();
        print(&Json::List(rows).to_string());
        return Ok(passed);
    }
    print(&format!("Restore Point Manager {VERSION}\n"));
    for check in &checks.0 {
        print(&format!("[{:<4}] {:<20}{}", check.verdict.name(), check.name, check.detail));
        if !check.fix.is_empty() {
            print(&format!("{:<27}Fix: {}", "", check.fix));
        }
    }
    print(&format!("\nLog: {}", log::path().display()));
    Ok(passed)
}

fn windows(checks: &mut Checks, elevated: bool) {
    let device = device::read();
    let name = device::windows_name(&device);
    let build: u32 = device.build.split('.').next().and_then(|build| build.parse().ok()).unwrap_or(0);
    if !device.is_client {
        checks.fail("Windows", name, "System Restore exists only on Windows 10 and Windows 11.");
    } else if build < OLDEST_BUILD {
        checks.warn("Windows", name, "Tested on Windows 10 1809 and later.");
    } else {
        checks.ok("Windows", name);
    }
    if !elevated {
        checks.warn("Permissions", "Some checks were skipped.", "Run this in an elevated prompt.");
    }
}

fn policies(checks: &mut Checks, policy: &Policy) {
    let empty = registry::read_policy().is_ok_and(|values| values.is_empty());
    if policy.enabled {
        checks.ok("Policy", format!("Enabled, {}.", policy.describe_schedule()));
    } else if empty {
        checks.fail(
            "Policy",
            "No policy was found on this device.",
            "Assign the configuration profile to the device in Intune (or link the GPO) and sync it.",
        );
    } else {
        checks.warn(
            "Policy",
            "The policy is on the device but not enabled.",
            "Enable the policy \"Turn on scheduled restore points\".",
        );
    }
    for warning in &policy.warnings {
        checks.warn("Policy value", warning, "Correct the value in the profile.");
    }
    if restore::is_disabled_by_policy() {
        checks.fail(
            "Windows policy",
            "\"Turn off System Restore\" is enabled (DisableSR = 1).",
            "Set that policy to Not configured in Intune or Group Policy.",
        );
    }
}

fn engine(checks: &mut Checks) {
    const REPAIR: &str = if cfg!(target_arch = "aarch64") {
        "Install the application again, which repairs it (msiexec /i RestorePointManager-arm64.msi)."
    } else {
        "Install the application again, which repairs it (msiexec /i RestorePointManager-x64.msi)."
    };
    match task::status() {
        Err(failure) => checks.warn("Scheduled task", failure.text, "Run this in an elevated prompt."),
        Ok(None) => checks.fail("Scheduled task", "Missing.", REPAIR),
        Ok(Some(task)) if !task.enabled => checks.fail("Scheduled task", "Disabled.", REPAIR),
        Ok(Some(task)) => {
            let time =
                |time: Option<_>| time.map_or_else(|| "never".to_owned(), |time: crate::clock::Civil| time.to_string());
            let detail = format!("{}. Last run: {}. Next: {}.", task.state, time(task.last_run), time(task.next_run));
            // 0x41300-0x41306 are "ready", "running", "never ran" and the like.
            if task.last_result == 0 || (0x41300..=0x41306).contains(&task.last_result) {
                checks.ok("Scheduled task", detail);
            } else {
                let detail = format!("{detail} Last result: 0x{:X}.", task.last_result);
                checks.warn("Scheduled task", detail, "See the log file for the reason.");
            }
        }
    }
    if previous::is_present() {
        checks.warn(
            "Version 1",
            "The script version is still installed; the next run removes it.",
            "Remove the assignment of the version 1 Remediation or platform script in Intune.",
        );
    }
}

fn services(checks: &mut Checks) {
    const DISABLED: u32 = 4;
    for (service, name) in [("VSS", "Volume Shadow Copy"), ("swprv", "Microsoft Software Shadow Copy Provider")] {
        if registry::number(&format!(r"SYSTEM\CurrentControlSet\Services\{service}"), "Start") == Some(DISABLED) {
            checks.fail("Service", format!("{name} ({service}) is disabled."), "Set its startup type to Manual.");
        }
    }
}

fn protection(checks: &mut Checks, policy: &Policy, elevated: bool) {
    if restore::protection_is_on() {
        checks.ok("System Protection", "On for the Windows drive.");
    } else if policy.ensure_system_protection {
        checks.warn("System Protection", "Off; it is turned on together with the next restore point.", "");
    } else {
        checks.fail(
            "System Protection",
            "Off for the Windows drive.",
            "Enable the policy \"Turn on System Protection on the Windows drive\".",
        );
    }

    let gigabytes = |bytes: u64| format!("{:.1} GB", bytes as f64 / f64::from(1 << 30));
    match device::disk_space() {
        Ok((_, free)) if free < LEAST_FREE_SPACE => {
            checks.fail("Free space", gigabytes(free), "Windows needs at least 300 MB free to create restore points.");
        }
        Ok((_, free)) if free < u64::from(policy.min_free_space_gb) << 30 => {
            checks.warn("Free space", gigabytes(free), "Below the minimum of the policy; restore points are waiting.");
        }
        Ok((_, free)) => checks.ok("Free space", gigabytes(free)),
        Err(failure) => checks.warn("Free space", failure.text, ""),
    }

    if !elevated {
        return;
    }
    match storage::read() {
        Ok(Some(storage)) => {
            let limit = if storage.limit >= storage.volume {
                "no limit".to_owned()
            } else {
                format!("limit {} ({}%)", gigabytes(storage.limit), storage.limit_percent())
            };
            let detail = format!("{} used, {limit}.", gigabytes(storage.used));
            if storage.limit < SMALL_STORAGE {
                checks.warn(
                    "Storage",
                    detail,
                    "Little room: raise \"Maximum disk usage\" in the policy \"Turn on System Protection on the Windows drive\".",
                );
            } else {
                checks.ok("Storage", detail);
            }
        }
        Ok(None) => checks.ok("Storage", "Reserved by Windows together with the first restore point."),
        Err(failure) => checks.warn("Storage", failure.text, ""),
    }
    match restore::list() {
        Ok(points) => match points.last() {
            Some(newest) => {
                let created = newest.created.map_or_else(String::new, |time| WindowsZone.to_local(time).to_string());
                checks
                    .ok("Restore points", format!("{}, newest \"{}\" ({created}).", points.len(), newest.description));
            }
            None => checks.warn("Restore points", "None yet.", ""),
        },
        Err(failure) => {
            checks.fail("Restore points", failure.text, "Check the WMI repository (winmgmt /verifyrepository).")
        }
    }
    let build: u32 = device::read().build.split('.').next().and_then(|build| build.parse().ok()).unwrap_or(0);
    if build >= BUILD_WITH_60_DAYS && policy.max_age_days > 60 {
        checks.warn(
            "Retention",
            "Windows 11 24H2 and later may refuse to go back to restore points older than 60 days.",
            "",
        );
    }
}

fn last_result(checks: &mut Checks) {
    let store = RegistryStore::read_only();
    let text = |name| store.text(name).unwrap_or_default();
    match text(state::HEALTH).as_str() {
        "" => checks.warn("Last result", "The engine has not run yet.", "Start the scheduled task or wait 15 minutes."),
        "Failing" => {
            let failures = store.number(state::CONSECUTIVE_FAILURES).unwrap_or(1);
            let detail = format!("{} (failures in a row: {failures})", text(state::LAST_MESSAGE));
            checks.fail("Last result", detail, "Correct the items above; the next attempt is automatic.");
        }
        _ => checks.ok("Last result", format!("{}: {}", text(state::LAST_RESULT), text(state::LAST_MESSAGE))),
    }
}
