//! What one run does, from reading the policy to saving the result.
//!
//! Windows is behind [`Host`] and the saved values behind [`Store`], so every path here is tested with fakes.

use crate::clock::{TICKS_PER_MINUTE, TICKS_PER_SECOND, Utc, Zone};
use crate::name;
use crate::policy::{Policy, Values};
use crate::retention::{self, Cause, Owned, RestorePoint, SYSTEM_RESTORE};
use crate::schedule::{self, Reason, Situation};
use crate::state::{self, Store};
use crate::{VERSION, backoff};
use std::fmt;
use std::time::Duration;

/// How often the scheduled task runs.
pub const TASK_MINUTES: i64 = 15;

/// When the next restore point is due before the next run, this run waits for it instead of leaving it for later.
const LONGEST_WAIT_MINUTES: i64 = TASK_MINUTES - 1;

/// Right after startup the disk is busy; restore points wait until then.
pub const STARTUP_DELAY_MINUTES: i64 = 5;

/// How often retention and the storage limit are checked when no restore point is created.
const MAINTENANCE_MINUTES: i64 = 6 * 60;

/// How many checks delete nothing after someone goes back to a restore point. The policy in the registry is then as old as
/// the restore point, and Intune sends the current one when a user signs in and about every 8 hours. These are 10 hours of
/// use; hours alone would also pass while the device is off.
const KEEP_ALL_CHECKS: u32 = 40;

/// Pauses before each look for a new restore point, in seconds. Windows shows it a second or two after it says that it
/// was created. A slow device gets 5 minutes; after that the next attempt looks for it, before it creates another one.
const LOOKS: [u64; 13] = [0, 1, 1, 1, 2, 5, 10, 10, 30, 60, 60, 60, 60];

/// Longest time from the moment in the name of a restore point to its creation. Windows needs less than a second, but
/// version 1 started PowerShell modules and turned System Protection on in between.
const SECONDS_TO_CREATE: i64 = 120;

/// How many minutes before and after a moment the name must be another one. If it is not, it does not say when the restore
/// point was created, and anyone may have typed it. Two hours, because one of them comes twice when daylight saving time
/// ends.
const OTHER_TIMES: [i64; 4] = [-120, -1, 1, 120];

const GIGABYTE: u64 = 1 << 30;

/// Something Windows refused to do, in words an administrator can act on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
    pub text: String,
    /// System Protection is off for the Windows drive.
    pub protection_off: bool,
}

impl Failure {
    pub fn new(text: impl Into<String>) -> Self {
        Self { text: text.into(), protection_off: false }
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    /// Written only when the policy "Write a detailed log" is enabled.
    Debug,
    Info,
    Warning,
    Error,
}

/// Events in the Application log, source `RestorePointManager`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Created = 1000,
    Failed = 1001,
    Removed = 1002,
    Skipped = 1003,
    ProtectionTurnedOn = 1004,
    NotAvailable = 1005,
    WaitingForDiskSpace = 1006,
    PreviousVersionRemoved = 1007,
}

impl Event {
    pub fn level(self) -> Level {
        match self {
            Self::Failed => Level::Error,
            Self::NotAvailable | Self::WaitingForDiskSpace => Level::Warning,
            _ => Level::Info,
        }
    }
}

/// Outcome of a run. The names are written to the `LastResult` value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunResult {
    Created,
    NotDue,
    NotEnabled,
    NotSupported,
    DisabledByWindowsPolicy,
    WaitingForACPower,
    WaitingForDiskSpace,
    SkippedRecentRestorePoint,
    Failed,
    Error,
}

impl RunResult {
    /// Results that describe something that happened. The others describe a condition that lasts.
    fn is_action(self) -> bool {
        matches!(self, Self::Created | Self::SkippedRecentRestorePoint | Self::Failed | Self::Error)
    }

    pub fn is_failure(self) -> bool {
        matches!(self, Self::Failed | Self::Error)
    }

    pub fn health(self) -> &'static str {
        match self {
            Self::Created | Self::NotDue | Self::SkippedRecentRestorePoint => "Healthy",
            Self::WaitingForACPower | Self::WaitingForDiskSpace => "Waiting",
            Self::Failed | Self::Error => "Failing",
            Self::NotEnabled | Self::NotSupported | Self::DisabledByWindowsPolicy => "Off",
        }
    }
}

impl fmt::Display for RunResult {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(self, f)
    }
}

/// Facts about the device that do not change during a run.
#[derive(Clone, Debug, Default)]
pub struct Device {
    pub computer: String,
    /// `26100.4061`
    pub build: String,
    /// Windows 10 or 11. System Restore does not exist on Windows Server.
    pub is_client: bool,
    /// Identifies the device for the fixed delay; never leaves it.
    pub id: String,
}

/// Restore point storage of the Windows drive, in bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Storage {
    pub used: u64,
    /// `u64::MAX` when there is no limit.
    pub limit: u64,
    pub volume: u64,
}

impl Storage {
    /// The limit as a whole percentage of the drive.
    pub fn limit_percent(&self) -> u32 {
        if self.volume == 0 || self.limit >= self.volume {
            return 100;
        }
        ((u128::from(self.limit) * 100 + u128::from(self.volume) / 2) / u128::from(self.volume)) as u32
    }
}

/// Everything the engine needs from Windows.
pub trait Host {
    fn now(&self) -> Utc;
    fn zone(&self) -> &dyn Zone;
    /// When Windows started; a Fast Startup counts as a start.
    fn session_start(&self) -> Option<Utc>;
    fn device(&self) -> &Device;
    fn policy(&self) -> Result<Values, Failure>;
    /// Removes the task and files of version 1.0 if they are there, and says what was removed.
    fn remove_previous_version(&self) -> Result<Option<String>, Failure>;
    /// The Windows policy "Turn off System Restore".
    fn restore_is_disabled_by_policy(&self) -> bool;
    fn on_battery(&self) -> bool;
    fn free_space(&self) -> Result<u64, Failure>;

    fn restore_points(&self) -> Result<Vec<RestorePoint>, Failure>;
    fn protection_is_on(&self) -> bool;
    fn turn_on_protection(&self) -> Result<(), Failure>;
    /// `None` when Windows has not reserved any storage yet.
    fn storage(&self) -> Result<Option<Storage>, Failure>;
    fn limit_storage(&self, percent: u32) -> Result<(), Failure>;
    /// `SystemRestorePointCreationFrequency`: minutes Windows requires between two restore points.
    fn creation_frequency(&self) -> Result<Option<u32>, Failure>;
    fn set_creation_frequency(&self, value: Option<u32>) -> Result<(), Failure>;
    fn create_restore_point(&self, name: &str, kind: u32) -> Result<(), Failure>;
    fn remove_restore_point(&self, sequence: u32) -> Result<(), Failure>;

    fn pause(&self, duration: Duration);
    fn log(&self, level: Level, text: &str);
    fn event(&self, event: Event, text: &str);
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Request {
    /// The scheduled task: create a restore point if one is due.
    Check,
    /// Create one now, whatever the schedule says. `name` replaces the template of the policy.
    Create { name: Option<String> },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Finished {
        result: RunResult,
        message: String,
    },
    /// Nothing to do yet: run again at this time, a few minutes from now.
    WaitUntil(Utc),
}

pub fn run(host: &dyn Host, store: &mut dyn Store, request: &Request) -> Outcome {
    let mut engine = Engine { host, store };
    engine.run(request).unwrap_or_else(|failure| {
        let message = format!("Unexpected error: {failure}");
        host.log(Level::Error, &message);
        // The state key itself may be the problem, so there is nothing else to do if this fails.
        let _ = engine.save_result(RunResult::Error, &message);
        Outcome::Finished { result: RunResult::Error, message }
    })
}

struct Engine<'a> {
    host: &'a dyn Host,
    store: &'a mut dyn Store,
}

impl<'a> Engine<'a> {
    fn run(&mut self, request: &Request) -> Result<Outcome, Failure> {
        let now = self.host.now();
        self.recover_frequency();
        self.remove_previous_version();
        self.forget_version_1()?;
        self.store.set_text(state::ENGINE_VERSION, VERSION)?;
        state::set_time(self.store, state::LAST_RUN, now, self.host.zone())?;

        let values = self.host.policy()?;
        let policy = Policy::read(&values);
        self.note_policy_change(&values, &policy)?;

        let manual = matches!(request, Request::Create { .. });
        if !policy.enabled && !manual {
            return self.condition(
                RunResult::NotEnabled,
                "The policy \"Turn on scheduled restore points\" is not enabled.",
                None,
            );
        }
        if !self.host.device().is_client {
            return self.condition(
                RunResult::NotSupported,
                "System Restore does not exist on Windows Server.",
                Some(Event::NotAvailable),
            );
        }
        if self.host.restore_is_disabled_by_policy() {
            return self.condition(
                RunResult::DisabledByWindowsPolicy,
                "System Restore is turned off by Windows policy (DisableSR = 1).",
                Some(Event::NotAvailable),
            );
        }
        match request {
            Request::Check => {
                self.count_check()?;
                self.check(&policy)
            }
            Request::Create { name } => self.create(&policy, &Reason::Manual, name.as_deref()),
        }
    }

    /// Creates a restore point if one is due and nothing stands in the way.
    fn check(&mut self, policy: &Policy) -> Result<Outcome, Failure> {
        let situation = self.situation(policy);
        let now = situation.now;
        let on_demand = self.on_demand(policy)?.map(Reason::OnDemand);
        let Some(reason) = on_demand.or_else(|| schedule::due(policy, &situation)) else {
            return self.not_due(policy, &situation);
        };

        let session_start = self.host.session_start();
        if let Some(ready) = session_start.map(|start| start.add_minutes(STARTUP_DELAY_MINUTES))
            && now < ready
            && now >= ready.add_minutes(-STARTUP_DELAY_MINUTES)
        {
            self.debug(&format!("Restore point due ({reason}), but Windows has just started; waiting."));
            return Ok(Outcome::WaitUntil(ready));
        }
        if let Some((result, message, event)) = self.obstacle(policy, &reason, session_start) {
            // It can last for weeks, and the limits apply meanwhile. The clean-up can also free the space that is missing,
            // or find the restore point that is due.
            if self.clean_up_is_due() && self.clean_up(policy) {
                return self.check(policy);
            }
            if result == RunResult::Failed {
                return Ok(Outcome::Finished { result, message }); // Reported when it failed.
            }
            return self.condition(result, &message, event);
        }
        self.create(policy, &reason, None)
    }

    /// Why a restore point that is due has to wait.
    fn obstacle(
        &self,
        policy: &Policy,
        reason: &Reason,
        session_start: Option<Utc>,
    ) -> Option<(RunResult, String, Option<Event>)> {
        let failures = self.store.number(state::CONSECUTIVE_FAILURES).unwrap_or(0);
        let last_failure = state::time(self.store, state::LAST_FAILURE, self.host.zone());
        if let Some(next) = backoff::blocked_until(failures, last_failure, session_start, self.host.now()) {
            self.debug(&format!("Restore point due ({reason}); next attempt after {}.", self.local(next)));
            return Some((RunResult::Failed, self.store.text(state::LAST_MESSAGE).unwrap_or_default(), None));
        }
        if policy.skip_on_battery && !matches!(reason, Reason::OnDemand(_)) && self.host.on_battery() {
            let message = "A restore point is due; waiting for the device to be plugged in.";
            return Some((RunResult::WaitingForACPower, message.to_owned(), None));
        }
        let message = self.lacks_space(policy)?;
        Some((RunResult::WaitingForDiskSpace, message, Some(Event::WaitingForDiskSpace)))
    }

    /// The on-demand restore point that does not exist yet.
    fn on_demand(&mut self, policy: &Policy) -> Result<Option<String>, Failure> {
        let Some(id) = &policy.on_demand_id else { return Ok(None) };
        if self.store.text(state::LAST_ON_DEMAND_ID).as_ref() == Some(id) {
            return Ok(None);
        }
        // An earlier run may have created it, without the time to save that, or before someone went back to a restore
        // point.
        if state::owned(self.store).iter().any(|point| self.is_our_name(policy, point, Some(id))) {
            self.store.set_text(state::LAST_ON_DEMAND_ID, id)?;
            return Ok(None);
        }
        Ok(Some(id.clone()))
    }

    /// What the schedule depends on, at this moment.
    fn situation(&self, policy: &Policy) -> Situation<'a> {
        let zone = self.host.zone();
        Situation {
            now: self.host.now(),
            zone,
            last_satisfied: state::time(self.store, state::LAST_SATISFIED, zone),
            // Costs an event log query, so only when the answer matters.
            session_start: if policy.watches_startup() { self.host.session_start() } else { None },
            delay_minutes: schedule::device_delay(&self.host.device().id, policy.random_delay_minutes),
        }
    }

    // ---- Steps before the decision ----

    /// If the last run was interrupted in the middle of a creation, `SystemRestorePointCreationFrequency` is still 0.
    /// This also happens after a system restore, because the restore point itself was taken in that moment.
    fn recover_frequency(&mut self) {
        if self.store.text(state::SAVED_FREQUENCY).is_some() {
            self.host
                .log(Level::Warning, "An earlier run was interrupted; restoring SystemRestorePointCreationFrequency.");
            self.restore_frequency();
        }
    }

    fn restore_frequency(&mut self) {
        let Some(saved) = self.store.text(state::SAVED_FREQUENCY) else { return };
        let done = self.host.set_creation_frequency(saved.parse().ok()).and_then(|()| {
            // Only forget the original value after it is back in place.
            self.store.remove(state::SAVED_FREQUENCY)
        });
        if let Err(failure) = done {
            self.warn(&format!("SystemRestorePointCreationFrequency was not restored: {failure}"));
        }
    }

    fn remove_previous_version(&mut self) {
        match self.host.remove_previous_version() {
            Ok(None) => {}
            Ok(Some(removed)) => {
                let message = format!(
                    "Version 1 was found and removed ({removed}). If it comes back, remove the version 1 script \
                     (Remediation or platform script) assignment in Intune."
                );
                self.host.log(Level::Warning, &message);
                self.host.event(Event::PreviousVersionRemoved, &message);
            }
            Err(failure) => self.warn(&format!("Version 1 could not be removed: {failure}")),
        }
    }

    /// The first run after version 1 removes the values that only that version used. Its restore points are recognized by
    /// their names, like the others. The numbers that it remembered prove nothing, because Windows can use them again.
    fn forget_version_1(&mut self) -> Result<(), Failure> {
        if self.store.text(state::V1_INSTALLED).is_none() {
            return Ok(());
        }
        // It took the 0 that an interrupted creation leaves behind for the original value, and always put it back.
        if self.host.creation_frequency() == Ok(Some(0)) {
            if let Err(failure) = self.host.set_creation_frequency(None) {
                self.warn(&format!("SystemRestorePointCreationFrequency was not restored: {failure}"));
                return Ok(()); // The next run tries again.
            }
            self.host.log(
                Level::Info,
                "SystemRestorePointCreationFrequency was 0, as version 1 can leave it. The value was removed, so the \
                 24-hour limit of Windows applies again.",
            );
        }
        for name in state::V1_LEFTOVERS {
            self.store.remove(name)?;
        }
        Ok(())
    }

    /// Invalid values are logged once per change of the policy, not in every run. A change also ends the wait after
    /// failures, because it may be the fix, and new limits apply at once.
    fn note_policy_change(&mut self, values: &Values, policy: &Policy) -> Result<(), Failure> {
        let fingerprint = values.fingerprint();
        if self.store.text(state::POLICY_FINGERPRINT).as_deref() == Some(fingerprint.as_str()) {
            return Ok(());
        }
        for warning in &policy.warnings {
            self.warn(warning);
        }
        let summary = if policy.enabled {
            format!("Policy read: enabled, {}.", policy.describe_schedule())
        } else {
            "Policy read: not enabled.".to_owned()
        };
        self.host.log(Level::Info, &summary);
        self.clear_failures()?;
        self.store.remove(state::LAST_MAINTENANCE)?;
        self.store.set_text(state::POLICY_FINGERPRINT, &fingerprint)
    }

    // ---- Conditions ----

    fn lacks_space(&self, policy: &Policy) -> Option<String> {
        let needed = u64::from(policy.min_free_space_gb) * GIGABYTE;
        if needed == 0 {
            return None;
        }
        match self.host.free_space() {
            Ok(free) if free < needed => Some(format!(
                "A restore point is due; waiting for {} GB free on the Windows drive ({:.1} GB now).",
                policy.min_free_space_gb,
                free as f64 / GIGABYTE as f64
            )),
            Ok(_) => None,
            Err(failure) => {
                self.warn(&format!("Free space is unknown: {failure}"));
                None
            }
        }
    }

    /// The policy "Skip if a recent restore point exists".
    fn recent_point(&self, policy: &Policy, points: &[RestorePoint]) -> Option<String> {
        if policy.skip_if_recent_minutes == 0 {
            return None;
        }
        let now = self.host.now();
        let (created, point) = points
            .iter()
            .filter_map(|point| Some((point.created?, point)))
            .filter(|(created, _)| created.has_come(now))
            .max_by_key(|(created, _)| *created)?;
        (now.minutes_since(created) < i64::from(policy.skip_if_recent_minutes)).then(|| {
            format!("Skipped: restore point \"{}\" was created at {}.", point.description, self.local(created))
        })
    }

    // ---- Creation ----

    /// Creates a restore point, unless the one that is due is already there.
    fn create(&mut self, policy: &Policy, reason: &Reason, fixed_name: Option<&str>) -> Result<Outcome, Failure> {
        let was_off = policy.ensure_system_protection && !self.host.protection_is_on();
        if was_off {
            self.turn_on_protection();
        }

        let now = self.host.now();
        let request = if let Reason::OnDemand(id) = reason { Some(id.as_str()) } else { None };
        let template = fixed_name.unwrap_or(&policy.name_template);
        let name = name::resolve(&name::Input { template, request, ..self.naming(policy, now) });
        let before = match self.host.restore_points() {
            Ok(points) => points,
            Err(failure) => return self.creation_failed(policy, reason, &name, &failure),
        };
        if self.catch_up(policy, &before)? && *reason != Reason::Manual {
            // One of the restore points that were missing may be the one that is due.
            return self.check(policy);
        }
        // Before the creation, because Windows may have no room for it without a higher limit.
        self.apply_storage_limit(policy);
        if !matches!(reason, Reason::Manual | Reason::OnDemand(_))
            && let Some(message) = self.recent_point(policy, &before)
        {
            self.host.log(Level::Info, &message);
            self.host.event(Event::Skipped, &message);
            state::set_time(self.store, state::LAST_SATISFIED, now, self.host.zone())?;
            self.save_result(RunResult::SkippedRecentRestorePoint, &message)?;
            self.save_next_due(policy)?;
            return Ok(Outcome::Finished { result: RunResult::SkippedRecentRestorePoint, message });
        }

        state::set_time(self.store, state::LAST_ATTEMPT, now, self.host.zone())?;
        self.host.log(Level::Info, &format!("Creating restore point \"{name}\" ({reason})."));
        let mut created = self.create_and_verify(&name, policy.restore_point_type, &before);
        if policy.ensure_system_protection
            && !was_off
            && created.as_ref().is_err_and(|failure| failure.protection_off)
            && self.turn_on_protection()
        {
            // Windows said that protection was on, but the creation found it off.
            created = self.create_and_verify(&name, policy.restore_point_type, &before);
        }
        let point = match created {
            Ok(point) => point,
            Err(failure) => return self.creation_failed(policy, reason, &name, &failure),
        };

        // The list comes last. A run that ends in the middle of this leaves a restore point that is missing in it.
        self.save_last(&point, now)?;
        if let Some(id) = request {
            self.store.set_text(state::LAST_ON_DEMAND_ID, id)?;
        }
        let mut owned = state::owned(self.store);
        owned.push(point.clone());
        state::set_owned(self.store, &owned)?;
        let message = format!("Restore point \"{}\" created (sequence {}).", point.description, point.sequence);
        self.host.log(Level::Info, &message);
        self.host.event(Event::Created, &message);

        self.clean_up(policy);
        self.save_result(RunResult::Created, &message)?;
        if policy.enabled {
            self.save_next_due(policy)?;
        }
        Ok(Outcome::Finished { result: RunResult::Created, message })
    }

    /// Saves which restore point is the last one, and since when the schedule is satisfied.
    fn save_last(&mut self, point: &Owned, satisfied: Utc) -> Result<(), Failure> {
        let (now, zone) = (self.host.now(), self.host.zone());
        let known = state::time(self.store, state::LAST_SATISFIED, zone).filter(|known| known.has_come(now));
        if known.is_none_or(|known| satisfied > known) {
            state::set_time(self.store, state::LAST_SATISFIED, satisfied, zone)?;
        }
        self.store.set_text(state::LAST_CREATED_NAME, &point.description)?;
        state::set_time(self.store, state::LAST_CREATED_TIME, point.created, zone)?;
        self.store.set_number(state::LAST_CREATED_SEQUENCE, point.sequence)?;
        self.clear_failures()
    }

    /// What the policy says about the name of a restore point created at that moment.
    fn naming<'b>(&'b self, policy: &'b Policy, at: Utc) -> name::Input<'b> {
        let (device, zone) = (self.host.device(), self.host.zone());
        name::Input {
            template: &policy.name_template,
            date_format: &policy.date_format,
            time_format: &policy.time_format,
            now: zone.to_local(at),
            offset: zone.offset_minutes(at),
            computer: &device.computer,
            build: &device.build,
            request: None,
        }
    }

    fn create_and_verify(&mut self, name: &str, kind: u32, before: &[RestorePoint]) -> Result<Owned, Failure> {
        // Windows ignores a request when the last restore point is newer than this value (1440 minutes by default). It
        // is set to 0 only for this call. The original value is saved first, so an interruption can be repaired.
        let frequency = self.host.creation_frequency()?;
        if frequency != Some(0) {
            let saved = frequency.map_or_else(|| "none".to_owned(), |minutes| minutes.to_string());
            self.store.set_text(state::SAVED_FREQUENCY, &saved)?;
            if let Err(failure) = self.host.set_creation_frequency(Some(0)) {
                self.store.remove(state::SAVED_FREQUENCY)?;
                return Err(failure);
            }
        }
        let created = self.host.create_restore_point(name, kind);
        self.restore_frequency();
        created?;

        // Windows can report success without creating anything, so look for the new restore point.
        let mut problem = None;
        for seconds in LOOKS {
            self.host.pause(Duration::from_secs(seconds));
            match self.host.restore_points() {
                Ok(mut points) => {
                    points.retain(|point| point.description == name && !before.contains(point));
                    if let Some(point) = points.into_iter().max_by_key(|point| (point.created, point.sequence)) {
                        let created = point.created.unwrap_or_else(|| self.host.now());
                        return Ok(Owned { sequence: point.sequence, created, description: point.description });
                    }
                    problem = None;
                }
                // The restore point is probably there. Giving up now would create another one later.
                Err(failure) => problem = Some(failure),
            }
        }
        Err(problem.unwrap_or_else(|| Failure {
            text: "Windows reported success but no new restore point was found.".to_owned(),
            protection_off: !self.host.protection_is_on(),
        }))
    }

    fn creation_failed(
        &mut self,
        policy: &Policy,
        reason: &Reason,
        name: &str,
        failure: &Failure,
    ) -> Result<Outcome, Failure> {
        let mut message = format!("Restore point \"{name}\" was not created: {failure}");
        if failure.protection_off {
            message.push_str(" System Protection is off for the Windows drive (SystemProtectionOff).");
            if !policy.ensure_system_protection {
                message.push_str(" The policy \"Turn on System Protection on the Windows drive\" fixes that.");
            }
        }
        if *reason != Reason::Manual {
            let now = self.host.now();
            let failures = self.store.number(state::CONSECUTIVE_FAILURES).unwrap_or(0).saturating_add(1);
            self.store.set_number(state::CONSECUTIVE_FAILURES, failures)?;
            state::set_time(self.store, state::LAST_FAILURE, now, self.host.zone())?;
            if let Some(next) = backoff::blocked_until(failures, Some(now), None, now) {
                message.push_str(&format!(" Next attempt after {}.", self.local(next)));
                state::set_time(self.store, state::NEXT_DUE, next, self.host.zone())?;
            }
        }
        self.host.log(Level::Error, &message);
        self.host.event(Event::Failed, &message);
        self.save_result(RunResult::Failed, &message)?;
        Ok(Outcome::Finished { result: RunResult::Failed, message })
    }

    fn turn_on_protection(&self) -> bool {
        match self.host.turn_on_protection() {
            Ok(()) => {
                let message = "System Protection was off for the Windows drive and was turned on.";
                self.host.log(Level::Info, message);
                self.host.event(Event::ProtectionTurnedOn, message);
                true
            }
            Err(failure) => {
                self.warn(&format!("System Protection could not be turned on: {failure}"));
                false
            }
        }
    }

    // ---- Limits ----

    /// Every 6 hours, after a change of the policy, and when the limits apply again after a while. It stays due until one
    /// works.
    fn clean_up_is_due(&self) -> bool {
        let last = state::time(self.store, state::LAST_MAINTENANCE, self.host.zone());
        last.is_none_or(|last| !(0..MAINTENANCE_MINUTES).contains(&self.host.now().minutes_since(last)))
    }

    /// Applies the limits of the policy: number, age and disk space. A problem here never changes the result of the run.
    /// Says whether it worked.
    fn clean_up(&mut self, policy: &Policy) -> bool {
        let done = self.try_clean_up(policy);
        if let Err(failure) = &done {
            self.warn(&format!("Old restore points were not checked: {failure}"));
        }
        done.is_ok()
    }

    fn try_clean_up(&mut self, policy: &Policy) -> Result<(), Failure> {
        let existing = self.host.restore_points()?;
        self.catch_up(policy, &existing)?;
        let mut owned = state::owned(self.store);
        // Windows deletes old restore points too.
        owned.retain(|mine| existing.iter().any(|point| mine.matches(point)));
        owned.sort_by_key(|point| (point.created, point.sequence));
        owned.dedup();
        let old = if self.keeps_all() {
            Vec::new()
        } else {
            retention::to_remove(&owned, policy.max_restore_points, policy.max_age_days, self.host.now())
        };
        // Windows is only told the number, so every restore point that has it must be an old one of ours.
        let is_safe = |sequence: u32| {
            existing
                .iter()
                .filter(|point| point.sequence == sequence)
                .all(|point| old.iter().any(|(mine, _)| mine.matches(point)))
        };
        for (point, cause) in &old {
            if !is_safe(point.sequence) {
                self.debug(&format!(
                    "Restore point \"{}\" stays: another one has the same number ({}).",
                    point.description, point.sequence
                ));
                continue;
            }
            if let Err(failure) = self.host.remove_restore_point(point.sequence) {
                self.warn(&format!("Restore point \"{}\" was not removed: {failure}", point.description));
                continue;
            }
            owned.retain(|mine| mine != point);
            let limit = match cause {
                Cause::Count => format!("only the newest {} are kept", policy.max_restore_points),
                Cause::Age => format!("older than {} days", policy.max_age_days),
            };
            let message =
                format!("Restore point \"{}\" removed (sequence {}): {limit}.", point.description, point.sequence);
            self.host.log(Level::Info, &message);
            self.host.event(Event::Removed, &message);
        }
        state::set_owned(self.store, &owned)?;
        self.apply_storage_limit(policy);
        state::set_time(self.store, state::LAST_MAINTENANCE, self.host.now(), self.host.zone())
    }

    fn apply_storage_limit(&self, policy: &Policy) {
        let percent = policy.max_storage_percent;
        if !policy.ensure_system_protection || percent == 0 {
            return;
        }
        let current = match self.host.storage() {
            Ok(Some(storage)) => Some(storage.limit_percent()),
            Ok(None) => return, // Windows reserves the storage together with the first restore point.
            Err(failure) => {
                self.debug(&format!("The storage limit is unknown: {failure}"));
                None
            }
        };
        if current == Some(percent) {
            return;
        }
        // With less room Windows deletes the oldest restore points, whoever created them.
        if self.keeps_all() && current.is_none_or(|current| percent < current) {
            self.debug("The storage limit is not lowered, because the policy may be old.");
            return;
        }
        match self.host.limit_storage(percent) {
            Ok(()) => {
                self.host
                    .log(Level::Info, &format!("Restore point storage limited to {percent}% of the Windows drive."));
            }
            Err(failure) => self.warn(&format!("The storage limit was not applied: {failure}")),
        }
    }

    // ---- After someone goes back to a restore point ----

    fn keeps_all(&self) -> bool {
        self.store.number(state::KEEP_ALL_CHECKS).is_some()
    }

    fn keep_all(&mut self) -> Result<(), Failure> {
        if self.store.number(state::KEEP_ALL_CHECKS) == Some(KEEP_ALL_CHECKS) {
            return Ok(());
        }
        let message = format!(
            "The registry is new, or as old as the restore point to which Windows went back. The policy may be old too, so \
             in the next {KEEP_ALL_CHECKS} checks no restore point is deleted and the storage limit is not lowered."
        );
        self.host.log(Level::Info, &message);
        self.store.set_number(state::KEEP_ALL_CHECKS, KEEP_ALL_CHECKS)
    }

    fn count_check(&mut self) -> Result<(), Failure> {
        match self.store.number(state::KEEP_ALL_CHECKS) {
            None => Ok(()),
            Some(0 | 1) => {
                // The limits apply again in this check.
                self.store.remove(state::LAST_MAINTENANCE)?;
                self.store.remove(state::KEEP_ALL_CHECKS)
            }
            Some(left) => self.store.set_number(state::KEEP_ALL_CHECKS, left - 1),
        }
    }

    /// Compares the registry with what Windows has, before anything is created, deleted or limited. Says whether the list
    /// missed restore points of ours.
    fn catch_up(&mut self, policy: &Policy, points: &[RestorePoint]) -> Result<bool, Failure> {
        self.notice_system_restore(points)?;
        self.adopt_missing(policy, points)
    }

    /// Windows creates a restore point before it goes back to another one, so a new one of that type says that it did.
    fn notice_system_restore(&mut self, points: &[RestorePoint]) -> Result<(), Failure> {
        let (now, zone) = (self.host.now(), self.host.zone());
        let has_come = |time: &Utc| time.has_come(now);
        let times = points.iter().filter(|point| point.kind == SYSTEM_RESTORE).filter_map(|point| point.created);
        let Some(newest) = times.filter(has_come).max() else { return Ok(()) };
        let known = state::time(self.store, state::LAST_SYSTEM_RESTORE, zone).filter(has_come);
        if known.is_none_or(|known| newest > known) {
            self.keep_all()?;
            state::set_time(self.store, state::LAST_SYSTEM_RESTORE, newest, zone)?;
        }
        Ok(())
    }

    /// Adds the restore points of ours that are not in the list.
    ///
    /// The list misses one when the device was turned off, or when Windows was too slow, before the run could save it. It
    /// misses all the newer ones after someone goes back to a restore point, because the registry goes back too. And
    /// version 1 did not save most of its own, because it looked for them only once, before Windows shows them.
    fn adopt_missing(&mut self, policy: &Policy, points: &[RestorePoint]) -> Result<bool, Failure> {
        let mut owned = state::owned(self.store);
        let mut missing: Vec<Owned> = points
            .iter()
            .filter(|point| point.kind == policy.restore_point_type && !owned.iter().any(|mine| mine.matches(point)))
            .filter_map(Owned::new)
            .filter(|point| {
                let mut requests = name::requests(&point.description).map(Some).chain([None]);
                requests.any(|request| self.is_our_name(policy, point, request))
            })
            .collect();
        missing.sort_by_key(|point| (point.created, point.sequence));
        let Some(newest) = missing.last() else { return Ok(false) };
        self.host
            .log(Level::Info, &format!("Restore points of earlier runs that were not in the list: {}.", missing.len()));
        // The last attempt can only leave its own restore point behind. When there is a newer one, the registry is from
        // the past.
        let (now, zone) = (self.host.now(), self.host.zone());
        let last_attempt = state::time(self.store, state::LAST_ATTEMPT, zone);
        if last_attempt.is_none_or(|at| newest.created > at.add_minutes(TASK_MINUTES)) {
            self.keep_all()?;
        }

        let last_created = state::time(self.store, state::LAST_CREATED_TIME, zone);
        if let Some(point) = missing.iter().rev().find(|point| point.created.has_come(now))
            && last_created.is_none_or(|last| point.created > last || !last.has_come(now))
        {
            let message = format!(
                "Restore point \"{}\" was created by an earlier run (sequence {}).",
                point.description, point.sequence
            );
            self.host.log(Level::Info, &message);
            self.host.event(Event::Created, &message);
            self.save_result(RunResult::Created, &message)?;
            self.save_last(point, point.created)?;
        }
        owned.append(&mut missing);
        state::set_owned(self.store, &owned)?;
        Ok(true)
    }

    /// Whether this is exactly the name that the policy gives to a restore point created at that moment.
    fn is_our_name(&self, policy: &Policy, point: &Owned, request: Option<&str>) -> bool {
        // An update of Windows changes the build, and going back to a restore point changes it back.
        let mut builds: Vec<_> = name::builds(&point.description).collect();
        builds.push(&self.host.device().build);
        builds.into_iter().any(|build| {
            let name_at = |at: Utc| name::resolve(&name::Input { request, build, ..self.naming(policy, at) });
            let is_name_at = |at: Utc| name_at(at) == point.description;
            let earlier = |seconds: i64| Utc(point.created.0 - seconds * TICKS_PER_SECOND);
            // Most names change only once a minute.
            let minute = Utc(point.created.0.div_euclid(TICKS_PER_MINUTE) * TICKS_PER_MINUTE);
            let step = if name_at(minute) == name_at(Utc(minute.0 + TICKS_PER_SECOND)) { 60 } else { 1 };
            (0..=SECONDS_TO_CREATE)
                .step_by(step)
                .map(earlier)
                .any(|at| is_name_at(at) && OTHER_TIMES.iter().all(|minutes| !is_name_at(at.add_minutes(*minutes))))
        })
    }

    // ---- Results ----

    fn not_due(&mut self, policy: &Policy, at: &Situation<'_>) -> Result<Outcome, Failure> {
        let next = schedule::next_due(policy, at);
        if let Some(next) = next.filter(|next| *next < at.now.add_minutes(LONGEST_WAIT_MINUTES)) {
            self.debug(&format!("Next restore point at {}; waiting.", self.local(next)));
            return Ok(Outcome::WaitUntil(next));
        }
        if self.clean_up_is_due() {
            self.clean_up(policy);
        }
        // Again, because the clean-up may have found restore points.
        let message = match self.save_next_due(policy)? {
            Some(next) => format!("No restore point is due. Next: {}.", self.local(next)),
            None => "No restore point is due. Next: when the device starts.".to_owned(),
        };
        self.debug(&message);
        let keep = self.store.text(state::LAST_RESULT).is_some_and(|last| {
            [RunResult::Created, RunResult::SkippedRecentRestorePoint].iter().any(|result| last == result.to_string())
        });
        if !keep {
            self.save_result(RunResult::NotDue, &message)?;
        }
        Ok(Outcome::Finished { result: RunResult::NotDue, message })
    }

    /// A condition that lasts: logged when it begins, not in every run.
    fn condition(&mut self, result: RunResult, message: &str, event: Option<Event>) -> Result<Outcome, Failure> {
        if self.store.text(state::LAST_RESULT).as_deref() != Some(result.to_string().as_str()) {
            let level = event.map_or(Level::Info, Event::level);
            self.host.log(level, message);
            if let Some(event) = event {
                self.host.event(event, message);
            }
        }
        self.save_result(result, message)?;
        self.store.remove(state::NEXT_DUE)?;
        Ok(Outcome::Finished { result, message: message.to_owned() })
    }

    fn save_result(&mut self, result: RunResult, message: &str) -> Result<(), Failure> {
        let text = result.to_string();
        if result.is_action() || self.store.text(state::LAST_RESULT).as_deref() != Some(text.as_str()) {
            state::set_time(self.store, state::LAST_RESULT_TIME, self.host.now(), self.host.zone())?;
        }
        self.store.set_text(state::LAST_RESULT, &text)?;
        self.store.set_text(state::LAST_MESSAGE, message)?;
        self.store.set_text(state::HEALTH, result.health())
    }

    fn save_next_due(&mut self, policy: &Policy) -> Result<Option<Utc>, Failure> {
        let next = schedule::next_due(policy, &self.situation(policy));
        match next {
            Some(next) => state::set_time(self.store, state::NEXT_DUE, next, self.host.zone())?,
            None => self.store.remove(state::NEXT_DUE)?,
        }
        Ok(next)
    }

    fn clear_failures(&mut self) -> Result<(), Failure> {
        self.store.remove(state::CONSECUTIVE_FAILURES)?;
        self.store.remove(state::LAST_FAILURE)
    }

    fn local(&self, utc: Utc) -> String {
        self.host.zone().to_local(utc).to_string()
    }

    fn warn(&self, text: &str) {
        self.host.log(Level::Warning, text);
    }

    fn debug(&self, text: &str) {
        self.host.log(Level::Debug, text);
    }
}

#[cfg(test)]
mod tests;
