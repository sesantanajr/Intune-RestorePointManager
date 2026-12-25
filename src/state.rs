//! What the engine remembers between runs, kept in `HKLM\SOFTWARE\Jornada365\RestorePointManager\State`.
//!
//! The names are part of the public interface: reports, Remediations and custom compliance scripts read them. Names
//! that existed in version 1.0 keep their meaning and format.

use crate::clock::{Utc, Zone, format_iso, parse_iso};
use crate::engine::Failure;
use crate::retention::Owned;

pub const STATE_KEY: &str = r"SOFTWARE\Jornada365\RestorePointManager\State";

pub const ENGINE_VERSION: &str = "EngineVersion";
pub const LAST_RUN: &str = "LastRun";
/// Result of the last run that did something, or that could not. `NotDue` never hides a `Created` or a `Failed`.
pub const LAST_RESULT: &str = "LastResult";
pub const LAST_MESSAGE: &str = "LastMessage";
pub const LAST_RESULT_TIME: &str = "LastResultTime";
/// `Healthy`, `Waiting`, `Failing` or `Off`.
pub const HEALTH: &str = "Health";
pub const NEXT_DUE: &str = "NextDue";
pub const LAST_SATISFIED: &str = "LastSatisfied";
pub const LAST_CREATED_NAME: &str = "LastCreatedName";
pub const LAST_CREATED_TIME: &str = "LastCreatedTime";
pub const LAST_CREATED_SEQUENCE: &str = "LastCreatedSequence";
pub const LAST_ON_DEMAND_ID: &str = "LastOnDemandId";
/// When the engine last asked Windows for a restore point. Written before, so that the registry inside that restore point
/// has it too.
pub const LAST_ATTEMPT: &str = "LastAttempt";
pub const CONSECUTIVE_FAILURES: &str = "ConsecutiveFailures";
pub const LAST_FAILURE: &str = "LastFailure";
/// When the limits were last applied. Removed when they have to be applied at once.
pub const LAST_MAINTENANCE: &str = "LastMaintenance";
/// How many more checks delete nothing. Written after someone went back to a restore point.
pub const KEEP_ALL_CHECKS: &str = "KeepAllChecks";
/// When Windows created the last restore point that said so. This way each one counts only once.
pub const LAST_SYSTEM_RESTORE: &str = "LastSystemRestore";
pub const POLICY_FINGERPRINT: &str = "PolicyFingerprint";
pub const OWNED_RESTORE_POINTS: &str = "OwnedRestorePoints";
/// Original `SystemRestorePointCreationFrequency` while a restore point is being created.
pub const SAVED_FREQUENCY: &str = "SavedCreationFrequency";
pub const INSTALLED_VERSION: &str = "InstalledVersion";
pub const INSTALLED_AT: &str = "InstalledAt";

/// Written by the install script of version 1.0.
pub const V1_INSTALLED: &str = "InstalledEngineSha256";
/// Values that only version 1.0 used. The one that says that it was here is removed last.
pub const V1_LEFTOVERS: [&str; 3] = ["AppliedMaxStoragePercent", "OwnedSequences", V1_INSTALLED];

/// A set of named values. The registry in production, a map in the tests.
pub trait Store {
    fn text(&self, name: &str) -> Option<String>;
    fn number(&self, name: &str) -> Option<u32>;
    fn list(&self, name: &str) -> Option<Vec<String>>;
    fn set_text(&mut self, name: &str, value: &str) -> Result<(), Failure>;
    fn set_number(&mut self, name: &str, value: u32) -> Result<(), Failure>;
    fn set_list(&mut self, name: &str, value: &[String]) -> Result<(), Failure>;
    /// Removing a value that does not exist is not an error.
    fn remove(&mut self, name: &str) -> Result<(), Failure>;
}

pub fn time(store: &dyn Store, name: &str, zone: &dyn Zone) -> Option<Utc> {
    parse_iso(&store.text(name)?, zone)
}

pub fn set_time(store: &mut dyn Store, name: &str, value: Utc, zone: &dyn Zone) -> Result<(), Failure> {
    store.set_text(name, &format_iso(value, zone))
}

pub fn owned(store: &dyn Store) -> Vec<Owned> {
    store.list(OWNED_RESTORE_POINTS).unwrap_or_default().iter().filter_map(|text| Owned::decode(text)).collect()
}

pub fn set_owned(store: &mut dyn Store, owned: &[Owned]) -> Result<(), Failure> {
    let list: Vec<String> = owned.iter().map(Owned::encode).collect();
    store.set_list(OWNED_RESTORE_POINTS, &list)
}
