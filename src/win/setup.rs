//! The part of the installation that is not files and registry values: the installer calls it.

use super::log::Log;
use super::registry::{self, RegistryStore};
use super::{device, eventlog, io_failure, lock, log_directory, previous, restore, task};
use crate::VERSION;
use crate::engine::{Failure, Level};
use crate::state::{self, Store};
use std::time::Duration;

/// A restore point takes less than a minute; Windows gives up after ten.
const PATIENCE: Duration = Duration::from_secs(180);

pub fn install() -> Result<(), Failure> {
    let log = Log::new(true);
    let program = std::env::current_exe().map_err(|error| io_failure("Finding the program", &error))?;
    task::register(&program)?;
    let mut store = RegistryStore::writable()?;
    store.set_text(state::INSTALLED_VERSION, VERSION)?;
    state::set_time(&mut store, state::INSTALLED_AT, device::now(), &device::WindowsZone)?;
    log.write(Level::Info, &format!("Version {VERSION} installed."));

    // Only now, so that a device never ends without any version. The engine tries again in every run.
    match previous::remove() {
        Ok(None) => {}
        Ok(Some(removed)) => log.write(Level::Info, &format!("Version 1 removed: {removed}.")),
        Err(failure) => log.write(Level::Warning, &format!("Version 1 could not be removed: {failure}")),
    }
    if let Err(failure) = task::start() {
        // It also starts by itself, in 15 minutes at most.
        log.write(Level::Warning, &failure.text);
    }
    Ok(())
}

/// Lets a restore point in progress finish, then ends the engine so its files can be replaced or removed.
pub fn stop() -> Result<(), Failure> {
    let _lock = lock::acquire(PATIENCE)?;
    task::stop(task::NAME)
}

/// Restore points already created are kept: they belong to Windows.
pub fn uninstall() -> Result<(), Failure> {
    let lock = lock::acquire(PATIENCE)?;
    task::delete(task::NAME)?;
    repair_creation_frequency();
    registry::remove_state()?;
    eventlog::unregister_source();
    drop(lock);
    let _ = std::fs::remove_dir_all(log_directory());
    Ok(())
}

/// If the last run was interrupted in the middle of a creation, no later run will repair this value.
fn repair_creation_frequency() {
    if let Some(saved) = RegistryStore::read_only().text(state::SAVED_FREQUENCY) {
        let _ = restore::set_creation_frequency(saved.parse().ok());
    }
}
