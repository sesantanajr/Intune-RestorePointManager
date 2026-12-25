//! What one run does, from reading the policy to saving the result.
//!
//! Windows is behind [`Host`] and the saved values behind [`Store`], so every path here is tested with fakes.

use crate::clock::{TICKS_PER_SECOND, Utc, Zone};
use crate::name;
use crate::policy::{Policy, Values};
use crate::retention::{self, Cause, Owned, RestorePoint};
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

/// Pauses before each look for a new restore point, in seconds. Windows shows it a second or two after it says that it
/// was created. A slow device gets a minute; after that the next runs look for it, before they create another one.
const LOOKS: [u64; 10] = [0, 1, 1, 1, 2, 5, 10, 10, 15, 15];

/// Longest time from the moment in the name of a restore point to its creation. Version 1 started PowerShell modules and
/// turned System Protection on in between.
const SECONDS_TO_CREATE: i64 = 120;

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

impl Engine<'_> {
    fn run(&mut self, request: &Request) -> Result<Outcome, Failure> {
        let now = self.host.now();
        self.recover_frequency();
        self.remove_previous_version();
        self.store.set_text(state::ENGINE_VERSION, VERSION)?;
        state::set_time(self.store, state::LAST_RUN, now, self.host.zone())?;

        let values = self.host.policy()?;
        let policy = Policy::read(&values);
        let policy_changed = self.note_policy_change(&values, &policy)?;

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
        self.adopt(&policy);
        if let Request::Create { name } = request {
            return self.create(&policy, &Reason::Manual, name.as_deref());
        }

        let situation = Situation {
            now,
            zone: self.host.zone(),
            last_satisfied: state::time(self.store, state::LAST_SATISFIED, self.host.zone()),
            // Costs an event log query, so only when the answer matters.
            session_start: if policy.watches_startup() { self.host.session_start() } else { None },
            delay_minutes: schedule::device_delay(&self.host.device().id, policy.random_delay_minutes),
        };
        let on_demand = policy
            .on_demand_id
            .clone()
            .filter(|id| self.store.text(state::LAST_ON_DEMAND_ID).as_deref() != Some(id.as_str()));
        let Some(reason) = on_demand.map(Reason::OnDemand).or_else(|| schedule::due(&policy, &situation)) else {
            return self.not_due(&policy, &situation, policy_changed);
        };

        let session_start = self.host.session_start();
        if let Some(ready) = session_start.map(|start| start.add_minutes(STARTUP_DELAY_MINUTES))
            && now < ready
            && now >= ready.add_minutes(-STARTUP_DELAY_MINUTES)
        {
            self.debug(&format!("Restore point due ({reason}), but Windows has just started; waiting."));
            return Ok(Outcome::WaitUntil(ready));
        }
        let failures = self.store.number(state::CONSECUTIVE_FAILURES).unwrap_or(0);
        let last_failure = state::time(self.store, state::LAST_FAILURE, self.host.zone());
        if let Some(next) = backoff::blocked_until(failures, last_failure, session_start, now) {
            self.debug(&format!("Restore point due ({reason}); next attempt after {}.", self.local(next)));
            let message = self.store.text(state::LAST_MESSAGE).unwrap_or_default();
            return Ok(Outcome::Finished { result: RunResult::Failed, message });
        }
        let on_demand = matches!(reason, Reason::OnDemand(_));
        if policy.skip_on_battery && !on_demand && self.host.on_battery() {
            return self.condition(
                RunResult::WaitingForACPower,
                "A restore point is due; waiting for the device to be plugged in.",
                None,
            );
        }
        if let Some(message) = self.lacks_space(&policy) {
            return self.condition(RunResult::WaitingForDiskSpace, &message, Some(Event::WaitingForDiskSpace));
        }
        if policy.skip_if_recent_minutes > 0
            && !on_demand
            && let Some(message) = self.recent_point(policy.skip_if_recent_minutes)
        {
            self.host.log(Level::Info, &message);
            self.host.event(Event::Skipped, &message);
            state::set_time(self.store, state::LAST_SATISFIED, now, self.host.zone())?;
            self.save_result(RunResult::SkippedRecentRestorePoint, &message)?;
            self.save_next_due(&policy, &situation)?;
            return Ok(Outcome::Finished { result: RunResult::SkippedRecentRestorePoint, message });
        }
        self.create(&policy, &reason, None)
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

    /// Invalid values are logged once per change of the policy, not in every run. A change also ends the wait after
    /// failures, because it may be the fix.
    fn note_policy_change(&mut self, values: &Values, policy: &Policy) -> Result<bool, Failure> {
        let fingerprint = values.fingerprint();
        if self.store.text(state::POLICY_FINGERPRINT).as_deref() == Some(fingerprint.as_str()) {
            return Ok(false);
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
        self.store.set_text(state::POLICY_FINGERPRINT, &fingerprint)?;
        Ok(true)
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

    fn recent_point(&self, minutes: u32) -> Option<String> {
        let points = match self.host.restore_points() {
            Ok(points) => points,
            Err(failure) => {
                self.warn(&format!("The existing restore points could not be read: {failure}"));
                return None;
            }
        };
        let now = self.host.now();
        // Dates in the future (a clock that was wrong when the restore point was created) do not count as recent.
        let (created, point) = points
            .iter()
            .filter_map(|point| Some((point.created?, point)))
            .filter(|(created, _)| *created <= now.add_minutes(5))
            .max_by_key(|(created, _)| *created)?;
        (now.minutes_since(created) < i64::from(minutes)).then(|| {
            format!("Skipped: restore point \"{}\" was created at {}.", point.description, self.local(created))
        })
    }

    // ---- Creation ----

    fn create(&mut self, policy: &Policy, reason: &Reason, fixed_name: Option<&str>) -> Result<Outcome, Failure> {
        let was_off = policy.ensure_system_protection && !self.host.protection_is_on();
        if was_off {
            self.turn_on_protection();
        }
        let storage_is_limited = self.apply_storage_limit(policy);

        let now = self.host.now();
        let request = if let Reason::OnDemand(id) = reason { Some(id.as_str()) } else { None };
        let name = self.name(policy, fixed_name.unwrap_or(&policy.name_template), now, request);
        self.host.log(Level::Info, &format!("Creating restore point \"{name}\" ({reason})."));

        let mut created = self.create_and_verify(&name, policy.restore_point_type, request);
        if policy.ensure_system_protection
            && !was_off
            && created.as_ref().is_err_and(|failure| failure.protection_off)
            && self.turn_on_protection()
        {
            // Windows said that protection was on, but the creation found it off.
            created = self.create_and_verify(&name, policy.restore_point_type, request);
        }
        let point = match created {
            Ok(point) => point,
            Err(failure) => return self.creation_failed(policy, reason, &name, &failure),
        };

        self.save_restore_point(&point, now, request)?;
        self.store.remove(state::PENDING_RESTORE_POINT)?;
        let message = format!("Restore point \"{}\" created (sequence {}).", point.description, point.sequence);
        self.host.log(Level::Info, &message);
        self.host.event(Event::Created, &message);

        if !storage_is_limited {
            // Windows reserves the storage together with the first restore point; now there is something to limit.
            self.apply_storage_limit(policy);
        }
        self.clean_up(policy);
        self.save_result(RunResult::Created, &message)?;
        if policy.enabled {
            let situation = Situation {
                now: self.host.now(),
                zone: self.host.zone(),
                last_satisfied: Some(now),
                session_start: self.host.session_start(),
                delay_minutes: schedule::device_delay(&self.host.device().id, policy.random_delay_minutes),
            };
            self.save_next_due(policy, &situation)?;
        }
        Ok(Outcome::Finished { result: RunResult::Created, message })
    }

    /// Saves what retention and the schedule depend on. The list of our restore points comes last: a run that ends in the
    /// middle of this leaves a restore point that is not in the list, and the next run saves everything.
    fn save_restore_point(
        &mut self,
        point: &RestorePoint,
        satisfied: Utc,
        request: Option<&str>,
    ) -> Result<(), Failure> {
        let zone = self.host.zone();
        state::set_time(self.store, state::LAST_SATISFIED, satisfied, zone)?;
        self.store.set_text(state::LAST_CREATED_NAME, &point.description)?;
        state::set_time(self.store, state::LAST_CREATED_TIME, point.created.unwrap_or(satisfied), zone)?;
        self.store.set_number(state::LAST_CREATED_SEQUENCE, point.sequence)?;
        if let Some(id) = request {
            self.store.set_text(state::LAST_ON_DEMAND_ID, id)?;
        }
        self.clear_failures()?;
        let mut owned = state::owned(self.store);
        owned.extend(Owned::new(point));
        state::set_owned(self.store, &owned)
    }

    fn name(&self, policy: &Policy, template: &str, at: Utc, request: Option<&str>) -> String {
        let device = self.host.device();
        name::resolve(&name::Input {
            template,
            date_format: &policy.date_format,
            time_format: &policy.time_format,
            now: self.host.zone().to_local(at),
            offset: self.host.zone().offset_minutes(at),
            computer: &device.computer,
            build: &device.build,
            request,
        })
    }

    fn create_and_verify(&mut self, name: &str, kind: u32, request: Option<&str>) -> Result<RestorePoint, Failure> {
        let before = self.host.restore_points()?;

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
        let pending = Owned { sequence: 0, created: self.host.now(), description: name.to_owned() };
        let journal: Vec<String> = [pending.encode()].into_iter().chain(request.map(str::to_owned)).collect();
        self.store.set_list(state::PENDING_RESTORE_POINT, &journal)?;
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
                        return Ok(point);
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

    /// Returns false when Windows has not reserved storage yet, so there is nothing to limit.
    fn apply_storage_limit(&self, policy: &Policy) -> bool {
        let percent = policy.max_storage_percent;
        if !policy.ensure_system_protection || percent == 0 {
            return true;
        }
        match self.host.storage() {
            Ok(None) => return false,
            Ok(Some(storage)) if storage.limit_percent() == percent => return true,
            Ok(Some(_)) => {}
            Err(failure) => self.debug(&format!("The storage limit is unknown: {failure}")),
        }
        match self.host.limit_storage(percent) {
            Ok(()) => {
                self.host
                    .log(Level::Info, &format!("Restore point storage limited to {percent}% of the Windows drive."));
            }
            Err(failure) => self.warn(&format!("The storage limit was not applied: {failure}")),
        }
        true
    }

    // ---- Retention ----

    /// Deletes owned restore points that are no longer needed. A problem here never changes the result of the run.
    fn clean_up(&mut self, policy: &Policy) {
        if let Err(failure) = self.try_clean_up(policy) {
            self.warn(&format!("Old restore points were not checked: {failure}"));
        }
    }

    fn try_clean_up(&mut self, policy: &Policy) -> Result<(), Failure> {
        let existing = self.host.restore_points()?;
        let mut owned = state::owned(self.store);
        // Windows deletes old restore points too.
        owned.retain(|mine| existing.iter().any(|point| mine.matches(point)));
        owned.sort_by_key(|point| (point.created, point.sequence));
        owned.dedup();
        for (point, cause) in
            retention::to_remove(&owned, policy.max_restore_points, policy.max_age_days, self.host.now())
        {
            if let Err(failure) = self.host.remove_restore_point(point.sequence) {
                self.warn(&format!("Restore point \"{}\" was not removed: {failure}", point.description));
                continue;
            }
            owned.retain(|mine| *mine != point);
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
        state::set_time(self.store, state::LAST_MAINTENANCE, self.host.now(), self.host.zone())
    }

    /// Finds restore points of ours that are not in the saved state. This comes before a new one is created, which would
    /// change what the state says about the last one.
    fn adopt(&mut self, policy: &Policy) {
        if let Err(failure) = self.adopt_unsaved(policy).and_then(|()| self.adopt_version_1(policy)) {
            // The next run tries again. When the problem lasts, the next creation reports it.
            self.debug(&format!("The restore points of earlier runs were not checked: {failure}"));
        }
    }

    /// The last restore point, when its run ended before it was saved: the device was turned off, or Windows took too long
    /// to show it. This is also the state after someone goes back to that restore point with System Restore, because the
    /// registry is again the one of that moment. Windows then keeps the newer restore points as well.
    fn adopt_unsaved(&mut self, policy: &Policy) -> Result<(), Failure> {
        let journal = self.store.list(state::PENDING_RESTORE_POINT).unwrap_or_default();
        let Some(pending) = journal.first().and_then(|text| Owned::decode(text)) else { return Ok(()) };
        let owned = state::owned(self.store);
        let mut points = self.host.restore_points()?;
        points.sort_by_key(|point| (point.created, point.sequence));
        let (mut is_found, mut are_new) = (false, false);
        for point in points {
            let Some(created) = point.created.filter(|created| *created >= pending.created.add_minutes(-1)) else {
                continue;
            };
            let is_pending = point.description == pending.description;
            is_found |= is_pending;
            if owned.iter().any(|mine| mine.matches(&point)) || !(is_pending || self.has_our_name(policy, &point)) {
                continue;
            }
            are_new = true;
            let message = format!(
                "Restore point \"{}\" was created by an earlier run (sequence {}).",
                point.description, point.sequence
            );
            self.host.log(Level::Info, &message);
            if is_pending {
                self.host.event(Event::Created, &message);
                self.save_restore_point(&point, created.max(pending.created), journal.get(1).map(String::as_str))?;
            } else {
                self.save_restore_point(&point, created, None)?;
            }
            self.save_result(RunResult::Created, &message)?;
        }
        if is_found {
            self.store.remove(state::PENDING_RESTORE_POINT)?;
        }
        if are_new {
            // There may be more now than the policy allows.
            self.clean_up(policy);
        }
        Ok(())
    }

    /// Whether the policy gives this name to a restore point created at that moment.
    fn has_our_name(&self, policy: &Policy, point: &RestorePoint) -> bool {
        let Some(created) = point.created else { return false };
        point.kind == policy.restore_point_type
            && (0..=SECONDS_TO_CREATE).any(|seconds| {
                let started = Utc(created.0 - seconds * TICKS_PER_SECOND);
                self.name(policy, &policy.name_template, started, None) == point.description
            })
    }

    /// The restore points of version 1, in the first run after it was removed.
    /// - It remembered only sequence numbers. They count as ours when the restore point is not newer than the last one
    ///   that version 1 created.
    /// - It looked for a new restore point only once, before Windows shows it, and so it did not know about most of
    ///   them. They count as ours when they have our name.
    fn adopt_version_1(&mut self, policy: &Policy) -> Result<(), Failure> {
        let sequences = self.store.list(state::V1_OWNED_SEQUENCES);
        if sequences.is_none() && self.store.text(state::V1_INSTALLED).is_none() {
            return Ok(());
        }
        let sequences: Vec<u32> =
            sequences.unwrap_or_default().iter().filter_map(|text| text.trim().parse().ok()).collect();
        let newest = state::time(self.store, state::LAST_CREATED_TIME, self.host.zone());
        let mut owned = state::owned(self.store);
        let mut found = 0;
        for point in self.host.restore_points()? {
            let Some(created) = point.created else { continue };
            let is_ours = (sequences.contains(&point.sequence)
                && newest.is_some_and(|newest| created <= newest.add_minutes(1)))
                || self.has_our_name(policy, &point);
            if is_ours && !owned.iter().any(|mine| mine.matches(&point)) {
                owned.extend(Owned::new(&point));
                found += 1;
            }
        }
        state::set_owned(self.store, &owned)?;
        self.host.log(Level::Info, &format!("Restore points of version 1 on this device: {found}."));
        for name in state::V1_LEFTOVERS {
            self.store.remove(name)?;
        }
        Ok(())
    }

    // ---- Results ----

    fn not_due(&mut self, policy: &Policy, at: &Situation<'_>, policy_changed: bool) -> Result<Outcome, Failure> {
        let next = schedule::next_due(policy, at);
        if let Some(next) = next.filter(|next| *next < at.now.add_minutes(LONGEST_WAIT_MINUTES)) {
            self.debug(&format!("Next restore point at {}; waiting.", self.local(next)));
            return Ok(Outcome::WaitUntil(next));
        }
        let last = state::time(self.store, state::LAST_MAINTENANCE, at.zone);
        let maintenance_is_due = last.is_none_or(|last| {
            let elapsed = at.now.minutes_since(last);
            !(0..MAINTENANCE_MINUTES).contains(&elapsed)
        });
        if policy_changed || maintenance_is_due {
            self.apply_storage_limit(policy);
            self.clean_up(policy);
        }
        let message = match next {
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
        self.save_next_due(policy, at)?;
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

    fn save_next_due(&mut self, policy: &Policy, at: &Situation<'_>) -> Result<(), Failure> {
        let now_satisfied = state::time(self.store, state::LAST_SATISFIED, at.zone);
        match schedule::next_due(policy, &Situation { last_satisfied: now_satisfied, ..*at }) {
            Some(next) => state::set_time(self.store, state::NEXT_DUE, next, at.zone),
            None => self.store.remove(state::NEXT_DUE),
        }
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
