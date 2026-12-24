//! The real [`Host`].

use super::device::{self, WindowsZone};
use super::log::Log;
use super::{eventlog, previous, registry, restore, storage};
use crate::clock::{Utc, Zone};
use crate::engine::{Device, Event, Failure, Host, Level, Storage};
use crate::policy::{Policy, Values};
use crate::retention::RestorePoint;
use std::cell::OnceCell;
use std::time::Duration;

pub struct WindowsHost {
    device: Device,
    log: Log,
    session_start: OnceCell<Option<Utc>>,
}

impl WindowsHost {
    /// `echo` also shows the log on the screen.
    pub fn new(echo: bool) -> Self {
        Self { device: device::read(), log: Log::new(echo), session_start: OnceCell::new() }
    }
}

impl Host for WindowsHost {
    fn now(&self) -> Utc {
        device::now()
    }

    fn zone(&self) -> &dyn Zone {
        &WindowsZone
    }

    fn session_start(&self) -> Option<Utc> {
        *self.session_start.get_or_init(device::session_start)
    }

    fn device(&self) -> &Device {
        &self.device
    }

    fn policy(&self) -> Result<Values, Failure> {
        let values = registry::read_policy()?;
        self.log.verbose.set(Policy::read(&values).verbose_log);
        Ok(values)
    }

    fn remove_previous_version(&self) -> Result<Option<String>, Failure> {
        if previous::is_present() { previous::remove() } else { Ok(None) }
    }

    fn restore_is_disabled_by_policy(&self) -> bool {
        restore::is_disabled_by_policy()
    }

    fn on_battery(&self) -> bool {
        device::on_battery()
    }

    fn free_space(&self) -> Result<u64, Failure> {
        device::disk_space().map(|(_, free)| free)
    }

    fn restore_points(&self) -> Result<Vec<RestorePoint>, Failure> {
        restore::list()
    }

    fn protection_is_on(&self) -> bool {
        restore::protection_is_on()
    }

    fn turn_on_protection(&self) -> Result<(), Failure> {
        restore::turn_on_protection()
    }

    fn storage(&self) -> Result<Option<Storage>, Failure> {
        storage::read()
    }

    fn limit_storage(&self, percent: u32) -> Result<(), Failure> {
        storage::limit(percent)
    }

    fn creation_frequency(&self) -> Result<Option<u32>, Failure> {
        restore::creation_frequency()
    }

    fn set_creation_frequency(&self, value: Option<u32>) -> Result<(), Failure> {
        restore::set_creation_frequency(value)
    }

    fn create_restore_point(&self, name: &str, kind: u32) -> Result<(), Failure> {
        restore::create(name, kind)
    }

    fn remove_restore_point(&self, sequence: u32) -> Result<(), Failure> {
        restore::remove(sequence)
    }

    fn pause(&self, duration: Duration) {
        std::thread::sleep(duration);
    }

    fn log(&self, level: Level, text: &str) {
        self.log.write(level, text);
    }

    fn event(&self, event: Event, text: &str) {
        eventlog::write(event, text);
    }
}
