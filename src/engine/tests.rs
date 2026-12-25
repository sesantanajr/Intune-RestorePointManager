use super::*;
use crate::clock::{Civil, Dst, FixedZone, TICKS_PER_DAY, parse_iso};
use crate::policy::Raw;
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;

/// Behaves like Windows, including its traps.
struct Fake {
    now: Cell<Utc>,
    zone: Dst,
    session_start: Cell<Option<Utc>>,
    device: RefCell<&'static Device>,
    values: RefCell<Values>,
    previous_version: RefCell<Option<String>>,
    disabled_by_policy: Cell<bool>,
    battery: Cell<bool>,
    free: Cell<u64>,
    /// What each restore point takes from the free space.
    space_per_point: Cell<u64>,
    points: RefCell<Vec<RestorePoint>>,
    next_sequence: Cell<u32>,
    protection: Cell<bool>,
    /// What `protection_is_on` answers when it is wrong.
    wrong_protection: Cell<Option<bool>>,
    protection_can_be_turned_on: Cell<bool>,
    storage: Cell<Option<Storage>>,
    storage_is_unknown: Cell<bool>,
    /// Each restore point needs 1% of the drive, and Windows deletes the oldest ones when the limit gets smaller.
    room_is_short: Cell<bool>,
    frequency: Cell<Option<u32>>,
    /// The device loses power while the restore point is being created.
    power_loss: Cell<Option<PowerLoss>>,
    creation_error: RefCell<Option<String>>,
    /// Windows says that it created a restore point, and did nothing.
    creates_nothing: Cell<bool>,
    /// Seconds until Windows shows a new restore point.
    appears_after: Cell<i64>,
    hidden_until: RefCell<BTreeMap<u32, Utc>>,
    removal_error: Cell<bool>,
    /// How many times the list of restore points cannot be read from now on.
    enumeration_errors: Cell<u32>,
    /// How many times the list of restore points cannot be read after the next creation.
    enumeration_errors_after_creation: Cell<u32>,
    log: RefCell<Vec<(Level, String)>>,
    events: RefCell<Vec<(Event, String)>>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PowerLoss {
    BeforeItExists,
    BeforeItIsSaved,
}

fn device(is_client: bool) -> &'static Device {
    Box::leak(Box::new(Device {
        computer: "PC-01".into(),
        build: "26100.4061".into(),
        is_client,
        id: "4c4c4544-0042-3510-8051".into(),
    }))
}

fn local(text: &str) -> Utc {
    parse_iso(text, &FixedZone(-180)).unwrap()
}

impl Fake {
    fn new(now: &str) -> Self {
        Self {
            now: Cell::new(local(now)),
            zone: Dst { change: Utc(0), before: -180, after: -180 },
            session_start: Cell::new(Some(local("2026-12-01T08:00:00"))),
            device: RefCell::new(device(true)),
            values: RefCell::default(),
            previous_version: RefCell::default(),
            disabled_by_policy: Cell::new(false),
            battery: Cell::new(false),
            free: Cell::new(100 * GIGABYTE),
            space_per_point: Cell::new(0),
            points: RefCell::default(),
            next_sequence: Cell::new(100),
            protection: Cell::new(true),
            wrong_protection: Cell::new(None),
            protection_can_be_turned_on: Cell::new(true),
            storage: Cell::new(Some(Storage { used: 0, limit: 2 * GIGABYTE, volume: 200 * GIGABYTE })),
            storage_is_unknown: Cell::new(false),
            room_is_short: Cell::new(true),
            frequency: Cell::new(None),
            power_loss: Cell::new(None),
            creation_error: RefCell::default(),
            creates_nothing: Cell::new(false),
            appears_after: Cell::new(2),
            hidden_until: RefCell::default(),
            removal_error: Cell::new(false),
            enumeration_errors: Cell::new(0),
            enumeration_errors_after_creation: Cell::new(0),
            log: RefCell::default(),
            events: RefCell::default(),
        }
        .with(&[("Enabled", 1)])
    }

    fn with(self, numbers: &[(&str, u64)]) -> Self {
        self.set(numbers);
        self
    }

    fn set(&self, numbers: &[(&str, u64)]) {
        for (name, value) in numbers {
            self.values.borrow_mut().set(name, Raw::Number(*value));
        }
    }

    fn set_text(&self, name: &str, value: &str) {
        self.values.borrow_mut().set(name, Raw::Text(value.into()));
    }

    fn at(&self, now: &str) -> &Self {
        self.now.set(local(now));
        self
    }

    /// Another program creates a restore point.
    fn foreign(&self, description: &str, created: &str) -> u32 {
        self.point(description, local(created), 0)
    }

    fn point(&self, description: &str, created: Utc, kind: u32) -> u32 {
        let sequence = self.next_sequence.get();
        self.next_sequence.set(sequence + 1);
        let point = RestorePoint { sequence, description: description.into(), created: Some(created), kind };
        self.points.borrow_mut().push(point);
        sequence
    }

    fn names(&self) -> Vec<String> {
        self.points.borrow().iter().map(|point| point.description.clone()).collect()
    }

    fn event_ids(&self) -> Vec<Event> {
        self.events.borrow().iter().map(|(event, _)| *event).collect()
    }

    fn logged(&self, text: &str) -> usize {
        self.log.borrow().iter().filter(|(_, line)| line.contains(text)).count()
    }

    fn storage_limit(&self) -> u32 {
        self.storage.get().unwrap().limit_percent()
    }
}

impl Host for Fake {
    fn now(&self) -> Utc {
        self.now.get()
    }
    fn zone(&self) -> &dyn Zone {
        &self.zone
    }
    fn session_start(&self) -> Option<Utc> {
        self.session_start.get()
    }
    fn device(&self) -> &Device {
        *self.device.borrow()
    }
    fn policy(&self) -> Result<Values, Failure> {
        Ok(self.values.borrow().clone())
    }
    fn remove_previous_version(&self) -> Result<Option<String>, Failure> {
        Ok(self.previous_version.borrow_mut().take())
    }
    fn restore_is_disabled_by_policy(&self) -> bool {
        self.disabled_by_policy.get()
    }
    fn on_battery(&self) -> bool {
        self.battery.get()
    }
    fn free_space(&self) -> Result<u64, Failure> {
        Ok(self.free.get() - self.points.borrow().len() as u64 * self.space_per_point.get())
    }
    fn restore_points(&self) -> Result<Vec<RestorePoint>, Failure> {
        let errors = self.enumeration_errors.get();
        if errors > 0 {
            self.enumeration_errors.set(errors - 1);
            return Err(Failure::new("WMI is broken"));
        }
        let errors = self.enumeration_errors_after_creation.get();
        if errors > 0 && !self.hidden_until.borrow().is_empty() {
            self.enumeration_errors_after_creation.set(errors - 1);
            return Err(Failure::new("WMI is busy"));
        }
        let hidden = self.hidden_until.borrow();
        let is_new = |point: &RestorePoint| {
            let until = hidden.get(&point.sequence);
            until.is_some_and(|until| (point.created.unwrap()..*until).contains(&self.now.get()))
        };
        Ok(self.points.borrow().iter().filter(|point| !is_new(point)).cloned().collect())
    }
    fn protection_is_on(&self) -> bool {
        self.wrong_protection.get().unwrap_or(self.protection.get())
    }
    fn turn_on_protection(&self) -> Result<(), Failure> {
        if !self.protection_can_be_turned_on.get() {
            return Err(Failure::new("access denied"));
        }
        self.protection.set(true);
        Ok(())
    }
    fn storage(&self) -> Result<Option<Storage>, Failure> {
        if self.storage_is_unknown.get() { Err(Failure::new("VSS is busy")) } else { Ok(self.storage.get()) }
    }
    fn limit_storage(&self, percent: u32) -> Result<(), Failure> {
        let storage = self.storage.get().expect("Windows refuses to resize storage that does not exist");
        let limit = (u128::from(storage.volume) * u128::from(percent) / 100) as u64;
        self.storage.set(Some(Storage { limit, ..storage }));
        if self.room_is_short.get() {
            let mut points = self.points.borrow_mut();
            points.sort_by_key(|point| point.created);
            let too_many = points.len().saturating_sub(percent as usize);
            points.drain(..too_many);
        }
        Ok(())
    }
    fn creation_frequency(&self) -> Result<Option<u32>, Failure> {
        Ok(self.frequency.get())
    }
    fn set_creation_frequency(&self, value: Option<u32>) -> Result<(), Failure> {
        self.frequency.set(value);
        Ok(())
    }
    fn create_restore_point(&self, name: &str, kind: u32) -> Result<(), Failure> {
        if let Some(text) = &*self.creation_error.borrow() {
            return Err(Failure::new(text.clone()));
        }
        assert!(self.power_loss.get() != Some(PowerLoss::BeforeItExists), "power loss");
        if !self.protection.get() {
            return Err(Failure { text: "SRSetRestorePointW failed: 1058".into(), protection_off: true });
        }
        // Windows answers "success" and creates nothing when the last restore point is too recent.
        let minutes = i64::from(self.frequency.get().unwrap_or(1440));
        let newest = self.points.borrow().iter().filter_map(|point| point.created).max();
        let is_too_recent = minutes > 0 && newest.is_some_and(|newest| self.now.get().minutes_since(newest) < minutes);
        if is_too_recent || self.creates_nothing.get() {
            return Ok(());
        }
        let sequence = self.point(name, self.now.get(), kind);
        self.pause(Duration::from_secs(9));
        let shown = Utc(self.now.get().0 + self.appears_after.get() * TICKS_PER_SECOND);
        self.hidden_until.borrow_mut().insert(sequence, shown);
        if self.storage.get().is_none() {
            self.storage.set(Some(Storage { used: 1, limit: 4 * GIGABYTE, volume: 200 * GIGABYTE }));
        }
        assert!(self.power_loss.get() != Some(PowerLoss::BeforeItIsSaved), "power loss");
        Ok(())
    }
    fn remove_restore_point(&self, sequence: u32) -> Result<(), Failure> {
        if self.removal_error.get() {
            return Err(Failure::new("denied"));
        }
        self.points.borrow_mut().retain(|point| point.sequence != sequence);
        Ok(())
    }
    fn pause(&self, duration: Duration) {
        self.now.set(Utc(self.now.get().0 + duration.as_secs() as i64 * TICKS_PER_SECOND));
    }
    fn log(&self, level: Level, text: &str) {
        self.log.borrow_mut().push((level, text.into()));
    }
    fn event(&self, event: Event, text: &str) {
        self.events.borrow_mut().push((event, text.into()));
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Value {
    Text(String),
    Number(u32),
    List(Vec<String>),
}

#[derive(Clone, Debug, Default)]
struct Map {
    values: BTreeMap<String, Value>,
    read_only: bool,
    /// How many more values can be written, and what happens then.
    writes: Option<(u32, WriteProblem)>,
}

#[derive(Clone, Copy, Debug)]
enum WriteProblem {
    PowerLoss,
    /// Only this write fails.
    Error,
}

impl Map {
    fn write(&mut self, name: &str, value: Option<Value>) -> Result<(), Failure> {
        if self.read_only {
            return Err(Failure::new("access denied"));
        }
        match &mut self.writes {
            Some((0, problem)) => {
                let problem = *problem;
                self.writes = None;
                assert!(matches!(problem, WriteProblem::Error), "power loss");
                return Err(Failure::new("the registry is busy"));
            }
            Some((left, _)) => *left -= 1,
            None => {}
        }
        match value {
            Some(value) => self.values.insert(name.into(), value),
            None => self.values.remove(name),
        };
        Ok(())
    }
}

impl Store for Map {
    fn text(&self, name: &str) -> Option<String> {
        if let Some(Value::Text(text)) = self.values.get(name) { Some(text.clone()) } else { None }
    }
    fn number(&self, name: &str) -> Option<u32> {
        if let Some(Value::Number(number)) = self.values.get(name) { Some(*number) } else { None }
    }
    fn list(&self, name: &str) -> Option<Vec<String>> {
        if let Some(Value::List(list)) = self.values.get(name) { Some(list.clone()) } else { None }
    }
    fn set_text(&mut self, name: &str, value: &str) -> Result<(), Failure> {
        self.write(name, Some(Value::Text(value.into())))
    }
    fn set_number(&mut self, name: &str, value: u32) -> Result<(), Failure> {
        self.write(name, Some(Value::Number(value)))
    }
    fn set_list(&mut self, name: &str, value: &[String]) -> Result<(), Failure> {
        self.write(name, Some(Value::List(value.into())))
    }
    fn remove(&mut self, name: &str) -> Result<(), Failure> {
        self.write(name, None)
    }
}

fn check(host: &Fake, store: &mut Map) -> RunResult {
    match run(host, store, &Request::Check) {
        Outcome::Finished { result, .. } => result,
        Outcome::WaitUntil(until) => panic!("waits until {}", host.zone.to_local(until)),
    }
}

/// A check that ends with a power loss. What is in `store` afterwards is also what the restore point itself has, and what
/// the registry has again after someone goes back to it with System Restore.
fn interrupted(host: &Fake, store: &mut Map, moment: PowerLoss) {
    host.power_loss.set(Some(moment));
    let crash = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| check(host, store)));
    assert!(crash.is_err());
    host.power_loss.set(None);
}

fn waits_until(host: &Fake, store: &mut Map) -> String {
    match run(host, store, &Request::Check) {
        Outcome::WaitUntil(until) => host.zone.to_local(until).to_string(),
        Outcome::Finished { result, message } => panic!("{result}: {message}"),
    }
}

/// Some time of use, with a check every 15 minutes.
fn checks(host: &Fake, store: &mut Map, count: u32) {
    for _ in 0..count {
        host.now.set(host.now.get().add_minutes(TASK_MINUTES));
        run(host, store, &Request::Check);
    }
}

/// One restore point at noon on each of these days. Returns the registry that each of them has inside.
fn daily(host: &Fake, store: &mut Map, days: std::ops::RangeInclusive<u32>) -> Vec<Map> {
    let create = |day| {
        let noon = format!("2026-12-{day:02}T12:00:00");
        let (mut inside, points, sequence) = (store.clone(), host.points.borrow().clone(), host.next_sequence.get());
        interrupted(host.at(&noon), &mut inside, PowerLoss::BeforeItIsSaved);
        *host.points.borrow_mut() = points;
        host.next_sequence.set(sequence);
        host.frequency.set(None);
        assert_eq!(check(host.at(&noon), store), RunResult::Created);
        inside
    };
    days.map(create).collect()
}

/// Someone goes back to the restore point that has this registry inside. Windows creates one more before that, keeps all
/// the others, removes the limit of their storage, and starts again.
fn go_back(host: &Fake, inside: &Map) -> Map {
    host.point("Restore Operation", host.now.get(), retention::SYSTEM_RESTORE);
    host.storage.set(host.storage.get().map(|storage| Storage { limit: u64::MAX, ..storage }));
    host.frequency.set(inside.text(state::SAVED_FREQUENCY).map(|_| 0));
    host.now.set(host.now.get().add_minutes(20));
    host.session_start.set(Some(host.now.get().add_minutes(-10)));
    inside.clone()
}

#[test]
fn first_run_creates_a_restore_point_and_saves_the_result() {
    let host = Fake::new("2026-12-12T10:00:00");
    let mut store = Map::default();
    assert_eq!(check(&host, &mut store), RunResult::Created);
    assert_eq!(host.names(), ["Intune - 2026-12-12 10:00"]);
    let text = |name| store.text(name).unwrap_or_default();
    assert_eq!(text(state::LAST_RESULT), "Created");
    assert_eq!(text(state::HEALTH), "Healthy");
    assert_eq!(text(state::LAST_MESSAGE), "Restore point \"Intune - 2026-12-12 10:00\" created (sequence 100).");
    assert_eq!(text(state::LAST_CREATED_NAME), "Intune - 2026-12-12 10:00");
    assert_eq!(text(state::LAST_CREATED_TIME), "2026-12-12T10:00:00.0000000-03:00");
    assert_eq!(text(state::LAST_SATISFIED), "2026-12-12T10:00:00.0000000-03:00");
    assert_eq!(text(state::NEXT_DUE), "2026-12-12T12:00:00.0000000-03:00");
    assert_eq!(text(state::ENGINE_VERSION), VERSION);
    assert_eq!(store.number(state::LAST_CREATED_SEQUENCE), Some(100));
    assert_eq!(state::owned(&store).len(), 1);
    assert_eq!(host.event_ids(), [Event::Created]);
    assert_eq!(host.points.borrow()[0].kind, 12);
}

#[test]
fn a_check_that_finds_nothing_to_do_keeps_the_last_result() {
    let host = Fake::new("2026-12-12T12:00:00");
    let mut store = Map::default();
    assert_eq!(check(&host, &mut store), RunResult::Created);
    let when = store.text(state::LAST_RESULT_TIME);
    assert_eq!(check(host.at("2026-12-12T12:15:00"), &mut store), RunResult::NotDue);
    assert_eq!(store.text(state::LAST_RESULT).as_deref(), Some("Created"));
    assert_eq!(store.text(state::LAST_RESULT_TIME), when);
    assert_eq!(store.text(state::LAST_RUN).as_deref(), Some("2026-12-12T12:15:00.0000000-03:00"));
    assert_eq!(store.text(state::NEXT_DUE).as_deref(), Some("2026-12-13T12:00:00.0000000-03:00"));
    assert_eq!(check(host.at("2026-12-13T12:00:01"), &mut store), RunResult::Created);
    assert_eq!(host.names().len(), 2);
}

#[test]
fn waits_for_a_time_that_comes_before_the_next_check() {
    let host = Fake::new("2026-12-12T10:00:00");
    host.set_text("TimeOfDay", "12:07");
    let mut store = Map::default();
    check(&host, &mut store);
    assert_eq!(check(host.at("2026-12-12T11:45:00"), &mut store), RunResult::NotDue);
    assert_eq!(waits_until(host.at("2026-12-12T12:00:00"), &mut store), "2026-12-12 12:07:00");
    assert_eq!(check(host.at("2026-12-12T12:07:00"), &mut store), RunResult::Created);
    assert_eq!(host.names()[1], "Intune - 2026-12-12 12:07");
    // The next check happens at the scheduled minute, so there is nothing to wait for.
    host.set_text("TimeOfDay", "18:00");
    assert_eq!(check(host.at("2026-12-12T17:45:02"), &mut store), RunResult::NotDue);
}

#[test]
fn never_in_the_first_minutes_after_startup() {
    let host = Fake::new("2026-12-12T09:01:00").with(&[("Frequency", 5)]);
    let mut store = Map::default();
    host.session_start.set(Some(local("2026-12-12T09:00:00")));
    assert_eq!(waits_until(&host, &mut store), "2026-12-12 09:05:00");
    assert_eq!(check(host.at("2026-12-12T09:05:00"), &mut store), RunResult::Created);
    assert_eq!(check(host.at("2026-12-12T09:15:00"), &mut store), RunResult::NotDue);
    assert_eq!(store.text(state::NEXT_DUE), None);
    host.session_start.set(Some(local("2026-12-12T14:00:00")));
    assert_eq!(check(host.at("2026-12-12T14:05:02"), &mut store), RunResult::Created);
}

#[test]
fn on_demand_creates_exactly_one() {
    let host = Fake::new("2026-12-12T12:00:00").with(&[("SkipOnBattery", 1), ("SkipIfRecentMinutes", 1440)]);
    let mut store = Map::default();
    check(&host, &mut store);
    host.battery.set(true);
    host.set_text("OnDemandId", "CHG-1042");
    assert_eq!(check(host.at("2026-12-12T14:30:00"), &mut store), RunResult::Created);
    assert_eq!(host.names()[1], "Intune - 2026-12-12 14:30 [CHG-1042]");
    assert_eq!(check(host.at("2026-12-12T14:45:00"), &mut store), RunResult::NotDue);
    host.set_text("OnDemandId", "CHG-1043");
    assert_eq!(check(host.at("2026-12-12T15:00:00"), &mut store), RunResult::Created);
    assert_eq!(host.names().len(), 3);
}

#[test]
fn on_demand_is_tried_again_after_a_failure() {
    let host = Fake::new("2026-12-12T12:00:00");
    let mut store = Map::default();
    check(&host, &mut store);
    host.set_text("OnDemandId", "CHG-1042");
    *host.creation_error.borrow_mut() = Some("VSS error".into());
    assert_eq!(check(host.at("2026-12-12T13:00:00"), &mut store), RunResult::Failed);
    *host.creation_error.borrow_mut() = None;
    assert_eq!(check(host.at("2026-12-12T13:15:00"), &mut store), RunResult::Created);
    assert_eq!(check(host.at("2026-12-12T13:30:00"), &mut store), RunResult::NotDue);
}

#[test]
fn waits_for_power() {
    let host = Fake::new("2026-12-12T12:00:00").with(&[("SkipOnBattery", 1)]);
    let mut store = Map::default();
    host.battery.set(true);
    for minute in [0, 15, 30] {
        host.at(&format!("2026-12-12T12:{minute:02}:00"));
        assert_eq!(check(&host, &mut store), RunResult::WaitingForACPower);
    }
    assert_eq!(store.text(state::HEALTH).as_deref(), Some("Waiting"));
    assert_eq!(store.text(state::LAST_RESULT_TIME).as_deref(), Some("2026-12-12T12:00:00.0000000-03:00"));
    assert_eq!(host.logged("waiting for the device to be plugged in"), 1);
    host.battery.set(false);
    assert_eq!(check(host.at("2026-12-12T12:45:00"), &mut store), RunResult::Created);
}

#[test]
fn waits_for_disk_space() {
    let host = Fake::new("2026-12-12T12:00:00").with(&[("MinFreeSpaceGB", 10)]);
    let mut store = Map::default();
    host.free.set(10 * GIGABYTE - 1);
    assert_eq!(check(&host, &mut store), RunResult::WaitingForDiskSpace);
    assert_eq!(check(host.at("2026-12-12T12:15:00"), &mut store), RunResult::WaitingForDiskSpace);
    assert_eq!(host.event_ids(), [Event::WaitingForDiskSpace]);
    host.free.set(10 * GIGABYTE);
    assert_eq!(check(host.at("2026-12-12T12:30:00"), &mut store), RunResult::Created);
}

/// That can take weeks.
#[test]
fn the_limits_also_apply_while_a_restore_point_waits() {
    for obstacle in ["battery", "little space", "failures"] {
        let host = Fake::new("2026-12-01T12:00:00").with(&[
            ("EnsureSystemProtection", 1),
            ("MaxStoragePercent", 10),
            ("SkipOnBattery", 1),
            ("MinFreeSpaceGB", 10),
        ]);
        let mut store = Map::default();
        daily(&host, &mut store, 1..=4);
        match obstacle {
            "battery" => host.battery.set(true),
            "little space" => host.free.set(GIGABYTE),
            _ => *host.creation_error.borrow_mut() = Some("VSS error".into()),
        }
        let result = check(host.at("2026-12-05T12:00:00"), &mut store);
        host.set(&[("MaxRestorePoints", 2), ("MaxStoragePercent", 5)]);
        checks(&host, &mut store, 3);
        assert_eq!((host.names().len(), host.storage_limit()), (2, 5), "{obstacle}");
        // They are also corrected later.
        host.limit_storage(50).unwrap();
        checks(&host, &mut store, 30);
        assert_eq!(host.storage_limit(), 5, "{obstacle}");
        assert_eq!(check(&host, &mut store), result, "{obstacle}");
        assert_ne!(result, RunResult::Created);
    }
}

#[test]
fn the_limits_can_free_the_space_that_is_missing() {
    let host = Fake::new("2026-12-01T12:00:00").with(&[("MinFreeSpaceGB", 10)]);
    let mut store = Map::default();
    host.free.set(13 * GIGABYTE);
    host.space_per_point.set(GIGABYTE);
    daily(&host, &mut store, 1..=4);
    assert_eq!(check(host.at("2026-12-05T12:00:00"), &mut store), RunResult::WaitingForDiskSpace);
    host.set(&[("MaxRestorePoints", 2)]);
    assert_eq!(check(host.at("2026-12-05T12:15:00"), &mut store), RunResult::Created);
    assert_eq!(host.names(), ["Intune - 2026-12-04 12:00", "Intune - 2026-12-05 12:15"]);
}

#[test]
fn new_limits_are_tried_again_until_they_apply() {
    let host = Fake::new("2026-12-01T12:00:00");
    let mut store = Map::default();
    daily(&host, &mut store, 1..=4);
    host.set(&[("MaxRestorePoints", 2)]);
    host.enumeration_errors.set(1);
    assert_eq!(check(host.at("2026-12-04T15:00:00"), &mut store), RunResult::NotDue);
    assert_eq!(host.names().len(), 4);
    assert_eq!(check(host.at("2026-12-04T15:15:00"), &mut store), RunResult::NotDue);
    assert_eq!(host.names().len(), 2);
}

/// The device was turned off before the run could save the restore point, and now it uses the battery.
#[test]
fn a_restore_point_that_is_found_is_not_waited_for() {
    let host = Fake::new("2026-12-01T12:00:00").with(&[("SkipOnBattery", 1)]);
    let mut store = Map::default();
    check(&host, &mut store);
    interrupted(host.at("2026-12-02T12:00:00"), &mut store, PowerLoss::BeforeItIsSaved);
    host.battery.set(true);
    assert_eq!(check(host.at("2026-12-02T12:15:00"), &mut store), RunResult::NotDue);
    assert_eq!(host.names().len(), 2);
}

#[test]
fn skips_when_another_program_has_just_created_one() {
    let host = Fake::new("2026-12-12T12:00:00").with(&[("SkipIfRecentMinutes", 120)]);
    let mut store = Map::default();
    host.foreign("Windows Update", "2026-12-12T10:30:00");
    assert_eq!(check(&host, &mut store), RunResult::SkippedRecentRestorePoint);
    assert_eq!(host.event_ids(), [Event::Skipped]);
    assert_eq!(check(host.at("2026-12-12T12:45:00"), &mut store), RunResult::NotDue);
    assert_eq!(store.text(state::LAST_RESULT).as_deref(), Some("SkippedRecentRestorePoint"));
    assert_eq!(check(host.at("2026-12-13T12:00:00"), &mut store), RunResult::Created);
}

#[test]
fn skips_nothing_when_the_policy_says_zero_minutes() {
    let host = Fake::new("2026-12-12T12:00:00");
    host.foreign("The clock was two minutes ahead", "2026-12-12T12:02:00");
    host.frequency.set(Some(0));
    assert_eq!(check(&host, &mut Map::default()), RunResult::Created);
}

#[test]
fn a_restore_point_dated_in_the_future_is_not_recent() {
    let host = Fake::new("2026-12-12T12:00:00").with(&[("SkipIfRecentMinutes", 120)]);
    host.foreign("Wrong clock", "2027-12-12T10:30:00");
    host.frequency.set(Some(0));
    assert_eq!(check(&host, &mut Map::default()), RunResult::Created);
}

#[test]
fn failures_are_retried_with_growing_waits() {
    let host = Fake::new("2026-12-12T12:00:00");
    let mut store = Map::default();
    *host.creation_error.borrow_mut() = Some("VSS error".into());
    for check_number in 0..96 {
        host.now.set(Utc(local("2026-12-12T12:00:00").0 + check_number * 15 * TICKS_PER_MINUTE));
        assert_eq!(check(&host, &mut store), RunResult::Failed);
        assert_eq!(store.text(state::LAST_RESULT).as_deref(), Some("Failed"));
        assert_eq!(store.text(state::HEALTH).as_deref(), Some("Failing"));
    }
    assert_eq!(host.event_ids(), [Event::Failed; 8]);
    assert_eq!(store.number(state::CONSECUTIVE_FAILURES), Some(8));
    let message = store.text(state::LAST_MESSAGE).unwrap();
    assert!(
        message.contains("was not created: VSS error Next attempt after") || message.contains("VSS error"),
        "{message}"
    );

    // A restart allows a new attempt at once, and a success clears everything.
    *host.creation_error.borrow_mut() = None;
    host.session_start.set(Some(local("2026-12-13T12:00:00")));
    assert_eq!(check(host.at("2026-12-13T12:05:00"), &mut store), RunResult::Created);
    assert_eq!(store.number(state::CONSECUTIVE_FAILURES), None);
    assert_eq!(store.text(state::LAST_FAILURE), None);
}

#[test]
fn changing_the_policy_allows_a_new_attempt() {
    let host = Fake::new("2026-12-12T12:00:00");
    let mut store = Map::default();
    host.protection.set(false);
    assert_eq!(check(&host, &mut store), RunResult::Failed);
    let message = store.text(state::LAST_MESSAGE).unwrap();
    assert!(message.contains("SystemProtectionOff") && message.contains("fixes that"), "{message}");
    host.set(&[("EnsureSystemProtection", 1)]);
    assert_eq!(check(host.at("2026-12-12T12:01:00"), &mut store), RunResult::Created);
    assert_eq!(host.event_ids(), [Event::Failed, Event::ProtectionTurnedOn, Event::Created]);
}

#[test]
fn protection_that_cannot_be_turned_on_is_a_failure() {
    let host = Fake::new("2026-12-12T12:00:00").with(&[("EnsureSystemProtection", 1)]);
    host.protection.set(false);
    host.protection_can_be_turned_on.set(false);
    assert_eq!(check(&host, &mut Map::default()), RunResult::Failed);
    assert_eq!(host.logged("System Protection could not be turned on: access denied"), 1);
}

#[test]
fn protection_is_turned_on_even_when_windows_says_that_it_is_on() {
    let host = Fake::new("2026-12-12T12:00:00").with(&[("EnsureSystemProtection", 1)]);
    host.protection.set(false);
    host.wrong_protection.set(Some(true));
    assert_eq!(check(&host, &mut Map::default()), RunResult::Created);
    assert_eq!(host.event_ids(), [Event::ProtectionTurnedOn, Event::Created]);
}

#[test]
fn the_creation_limit_of_windows_is_put_back() {
    for original in [None, Some(1440), Some(0)] {
        let host = Fake::new("2026-12-12T12:00:00");
        let mut store = Map::default();
        host.foreign("Windows Update", "2026-12-12T11:00:00");
        host.frequency.set(original);
        assert_eq!(check(&host, &mut store), RunResult::Created, "{original:?}");
        assert_eq!(host.frequency.get(), original);
        assert_eq!(store.text(state::SAVED_FREQUENCY), None);

        *host.creation_error.borrow_mut() = Some("VSS error".into());
        assert_eq!(check(host.at("2026-12-13T12:00:00"), &mut store), RunResult::Failed);
        assert_eq!(host.frequency.get(), original);
    }
}

#[test]
fn an_interrupted_creation_is_repaired_in_the_next_run() {
    for original in [None, Some(720)] {
        let host = Fake::new("2026-12-12T12:00:00");
        let mut store = Map::default();
        host.frequency.set(original);
        interrupted(&host, &mut store, PowerLoss::BeforeItExists);
        assert_eq!(host.frequency.get(), Some(0), "the trap of version 1");
        assert_eq!(check(host.at("2026-12-12T12:15:00"), &mut store), RunResult::Created);
        assert_eq!(host.frequency.get(), original);
        assert_eq!(host.logged("An earlier run was interrupted"), 1);
    }
}

#[test]
fn a_restore_point_that_an_interrupted_run_did_not_save_is_found_by_the_next_one() {
    let host = Fake::new("2026-12-11T12:00:00").with(&[("MaxRestorePoints", 1)]);
    let mut store = Map::default();
    check(&host, &mut store);
    interrupted(host.at("2026-12-12T12:00:00"), &mut store, PowerLoss::BeforeItIsSaved);
    assert_eq!(check(host.at("2026-12-12T12:15:00"), &mut store), RunResult::NotDue);
    assert_eq!(host.names(), ["Intune - 2026-12-12 12:00"], "one restore point, and it counts for the maximum");
    assert_eq!(state::owned(&store).len(), 1);
    let text = |name| store.text(name).unwrap_or_default();
    assert_eq!(text(state::LAST_RESULT), "Created");
    assert_eq!(text(state::LAST_CREATED_NAME), "Intune - 2026-12-12 12:00");
    assert_eq!(text(state::LAST_SATISFIED), "2026-12-12T12:00:00.0000000-03:00");
    assert_eq!(text(state::NEXT_DUE), "2026-12-13T12:00:00.0000000-03:00");
    assert_eq!(host.event_ids(), [Event::Created, Event::Created, Event::Removed]);
}

/// Slower than the engine waits. Creating another one in every attempt is the trap of version 1.
#[test]
fn a_restore_point_that_windows_shows_only_after_the_run_is_found_by_the_next_attempt() {
    let host = Fake::new("2026-12-12T12:00:00");
    host.appears_after.set(600);
    let mut store = Map::default();
    for (time, id) in [("12:00", ""), ("13:00", "CHG-1042")] {
        host.set_text("OnDemandId", id);
        assert_eq!(check(host.at(&format!("2026-12-12T{time}:00")), &mut store), RunResult::Failed);
        host.pause(Duration::from_secs(16 * 60));
        assert_eq!(check(&host, &mut store), RunResult::NotDue);
        assert_eq!(store.text(state::LAST_RESULT).as_deref(), Some("Created"));
        assert_eq!(store.number(state::CONSECUTIVE_FAILURES), None);
        host.pause(Duration::from_secs(16 * 60));
        assert_eq!(check(&host, &mut store), RunResult::NotDue);
    }
    assert_eq!(host.names(), ["Intune - 2026-12-12 12:00", "Intune - 2026-12-12 13:00 [CHG-1042]"]);
    assert_eq!(state::owned(&store).len(), 2);
    assert_eq!(host.event_ids(), [Event::Failed, Event::Created, Event::Failed, Event::Created]);
}

/// Windows shows it so late that the second attempt has already created another one.
#[test]
fn an_older_restore_point_that_is_found_is_not_the_last_one() {
    let host = Fake::new("2026-12-12T12:00:00");
    host.appears_after.set(40 * 60);
    let mut store = Map::default();
    assert_eq!(check(&host, &mut store), RunResult::Failed);
    host.appears_after.set(2);
    assert_eq!(check(host.at("2026-12-12T12:20:00"), &mut store), RunResult::Created);
    host.set_text("OnDemandId", "CHG-1042");
    *host.creation_error.borrow_mut() = Some("VSS error".into());
    assert_eq!(check(host.at("2026-12-12T15:00:00"), &mut store), RunResult::Failed);
    assert_eq!(state::owned(&store).len(), 2);
    assert_eq!(store.text(state::LAST_CREATED_NAME).as_deref(), Some("Intune - 2026-12-12 12:20"));
    assert_eq!(host.event_ids(), [Event::Failed, Event::Created, Event::Failed]);
}

/// It is on for one hour a day, and no run ever sees the restore point that it created.
#[test]
fn the_limits_also_apply_on_a_slow_device() {
    let host = Fake::new("2026-12-01T12:00:00").with(&[("MaxRestorePoints", 3)]);
    host.appears_after.set(600);
    let mut store = Map::default();
    for day in 1..=20 {
        for time in ["12:00", "12:16", "12:32", "12:48"] {
            check(host.at(&format!("2026-12-{day:02}T{time}:00")), &mut store);
        }
        assert_eq!(host.names().len(), day.min(3), "{:?}", host.names());
        assert_eq!(host.names().pop(), Some(format!("Intune - 2026-12-{day:02} 12:00")));
    }
}

/// Windows puts back the registry of the moment in which the restore point was created, and keeps all restore points.
#[test]
fn going_back_to_a_restore_point_does_not_lose_any() {
    for goes_back_to_ours in [true, false] {
        let host = Fake::new("2026-12-01T12:00:00").with(&[("MaxRestorePoints", 4)]);
        let mut store = Map::default();
        daily(&host, &mut store, 1..=2);
        host.foreign("Another program", "2026-12-02T14:00:00");
        let inside_the_other = store.clone();
        host.set_text("OnDemandId", "CHG [1042]");
        interrupted(host.at("2026-12-02T15:00:00"), &mut store, PowerLoss::BeforeItIsSaved);
        let inside_ours = store.clone();
        daily(&host, &mut store, 3..=4);
        let expected = [
            "Intune - 2026-12-02 12:00",
            "Another program",
            "Intune - 2026-12-02 15:00 [CHG [1042]]",
            "Intune - 2026-12-03 12:00",
            "Intune - 2026-12-04 12:00",
            "Restore Operation",
        ];
        let inside = if goes_back_to_ours { inside_ours } else { inside_the_other };
        let mut store = go_back(host.at("2026-12-04T12:55:00"), &inside);
        assert_eq!(check(&host, &mut store), RunResult::NotDue);
        assert_eq!(host.names(), expected, "nothing new, and nothing lost");
        assert_eq!(host.frequency.get(), None);
        assert_eq!(state::owned(&store).len(), 4);
        assert_eq!(store.text(state::LAST_CREATED_NAME).as_deref(), Some("Intune - 2026-12-04 12:00"));
        assert_eq!(store.text(state::LAST_ON_DEMAND_ID).as_deref(), Some("CHG [1042]"));
        // The next day the limits apply again.
        checks(&host, &mut store, 80);
        assert_eq!(check(host.at("2026-12-05T12:00:00"), &mut store), RunResult::Created);
        assert_eq!(host.names()[..2], ["Another program", "Intune - 2026-12-02 15:00 [CHG [1042]]"]);
        assert_eq!(state::owned(&store).len(), 4);
    }
}

/// The policy goes back too. Its old limits must not delete anything before Intune sends the current ones.
#[test]
fn nothing_is_deleted_in_the_first_hours_after_going_back() {
    for case in ["in Windows", "in the recovery environment", "and then the device loses power"] {
        let host = Fake::new("2026-12-01T12:00:00").with(&[("MaxRestorePoints", 2)]);
        let mut store = Map::default();
        let inside = daily(&host, &mut store, 1..=2);
        host.set(&[("MaxRestorePoints", 10)]);
        daily(&host, &mut store, 3..=6);
        host.set(&[("MaxRestorePoints", 2)]);
        let mut store = go_back(host.at("2026-12-06T20:00:00"), &inside[1]);
        if case.contains("recovery") {
            assert_eq!(host.points.borrow_mut().pop().unwrap().description, "Restore Operation");
        }
        check(&host, &mut store);
        // The hours of the night do not count, because the device was off. And not even a new one pushes the others out.
        host.at("2026-12-07T12:00:00");
        if case.contains("power") {
            interrupted(&host, &mut store, PowerLoss::BeforeItIsSaved);
            check(host.at("2026-12-07T12:20:00"), &mut store);
        } else {
            assert_eq!(check(&host, &mut store), RunResult::Created);
        }
        checks(&host, &mut store, 4);
        assert_eq!(state::owned(&store).len(), 7, "{case}: {:?}", host.names());

        // It really is the current policy when nothing else arrives.
        let (now, points, mut same_policy) = (host.now.get(), host.points.borrow().clone(), store.clone());
        checks(&host, &mut same_policy, 64);
        assert_eq!(state::owned(&same_policy).len(), 2, "{case}: {:?}", host.names());

        host.now.set(now);
        *host.points.borrow_mut() = points;
        host.set(&[("MaxRestorePoints", 10)]);
        checks(&host, &mut store, 100);
        assert_eq!(state::owned(&store).len(), 8, "{case}: {:?}", host.names());
    }
}

/// Only the restore point that Windows creates before it goes back says what happened.
#[test]
fn going_back_is_noticed_even_when_nothing_of_ours_is_newer() {
    let mut cases = Vec::new();

    // To the newest one, with an old policy that keeps only one.
    let host = Fake::new("2026-12-01T12:00:00").with(&[("MaxRestorePoints", 1)]);
    let mut store = Map::default();
    let inside = daily(&host, &mut store, 1..=3).pop().unwrap();
    cases.push((host, inside));

    // The old policy gives another name, so the newer ones are not recognized.
    let host = Fake::new("2026-12-01T12:00:00").with(&[("MaxRestorePoints", 2)]);
    host.set_text("NameTemplate", "Old {DATE} {TIME}");
    let mut store = Map::default();
    let inside = daily(&host, &mut store, 1..=2).pop().unwrap();
    host.set(&[("MaxRestorePoints", 10)]);
    host.set_text("NameTemplate", "New {DATE} {TIME}");
    daily(&host, &mut store, 3..=3);
    host.set(&[("MaxRestorePoints", 2)]);
    host.set_text("NameTemplate", "Old {DATE} {TIME}");
    cases.push((host, inside));

    // Nothing is due in the first check, and the old policy keeps them for less time.
    let host = Fake::new("2026-12-01T12:00:00").with(&[("Frequency", 4), ("MaxAgeDays", 1)]);
    let mut store = Map::default();
    check(&host, &mut store);
    host.set_text("OnDemandId", "CHG-1");
    check(host.at("2026-12-03T12:00:00"), &mut store);
    cases.push((host, store));

    for (host, inside) in &cases {
        let before = host.names();
        let mut store = go_back(host.at("2026-12-04T18:00:00"), inside);
        checks(host, &mut store, 12);
        checks(host.at("2026-12-05T12:00:00"), &mut store, 8);
        assert!(before.iter().all(|name| host.names().contains(name)), "{before:?}: {:?}", host.names());
    }
}

/// Then the first check deletes without creating anything. In the recovery environment Windows leaves no sign.
#[test]
fn going_back_is_noticed_even_when_nothing_is_due() {
    let host = Fake::new("2026-12-01T12:00:00").with(&[("Frequency", 1), ("IntervalHours", 72), ("MaxAgeDays", 1)]);
    let mut store = Map::default();
    check(&host, &mut store);
    host.set_text("OnDemandId", "CHG-1");
    check(host.at("2026-12-01T13:00:00"), &mut store);
    let inside = store.clone();
    host.set(&[("MaxAgeDays", 90)]);
    host.set_text("OnDemandId", "CHG-2");
    check(host.at("2026-12-02T20:00:00"), &mut store);
    let expected = host.names();
    assert_eq!(expected.len(), 3);

    host.set(&[("MaxAgeDays", 1)]);
    host.set_text("OnDemandId", "CHG-1");
    let mut store = go_back(host.at("2026-12-03T10:00:00"), &inside);
    host.points.borrow_mut().pop();
    let Outcome::Finished { result, message } = run(&host, &mut store, &Request::Check) else { panic!() };
    assert_eq!((result, message.as_str()), (RunResult::NotDue, "No restore point is due. Next: 2026-12-05 20:00:00."));
    assert_eq!(host.names(), expected);
    assert_eq!(state::owned(&store).len(), 3);
}

/// With a lower limit Windows deletes the oldest restore points, whoever created them.
#[test]
fn the_storage_limit_is_not_lowered_after_going_back() {
    // In the first check after that, a restore point is due, or none is, or Windows does not say what the limit is.
    for (hours, is_unknown) in [(24, false), (720, false), (24, true)] {
        let host = Fake::new("2026-12-01T12:00:00").with(&[("EnsureSystemProtection", 1), ("MaxStoragePercent", 5)]);
        let mut store = Map::default();
        let inside = daily(&host, &mut store, 1..=2);
        host.foreign("Driver", "2026-12-02T14:00:00");
        host.set(&[("MaxStoragePercent", 15)]);
        daily(&host, &mut store, 3..=9);
        host.set(&[("MaxStoragePercent", 5), ("Frequency", 1), ("IntervalHours", hours)]);
        let mut store = go_back(host.at("2026-12-09T20:00:00"), &inside[1]);
        let before = host.names();
        host.storage_is_unknown.set(is_unknown);
        checks(&host, &mut store, 1);
        host.storage_is_unknown.set(false);
        checks(&host, &mut store, 39);
        assert!(before.iter().all(|name| host.names().contains(name)), "{hours}, {is_unknown}: {:?}", host.names());
        assert_eq!(host.storage_limit(), 100, "as Windows left it");
        // After 10 hours of use it really is the current policy.
        checks(&host, &mut store, 1);
        assert_eq!(host.storage_limit(), 5);
    }
}

/// There may be no room for a new restore point without it.
#[test]
fn the_storage_limit_is_raised_at_once_after_going_back() {
    let host = Fake::new("2026-12-01T12:00:00").with(&[("EnsureSystemProtection", 1), ("MaxStoragePercent", 15)]);
    let mut store = Map::default();
    let inside = daily(&host, &mut store, 1..=2);
    host.set(&[("MaxStoragePercent", 5)]);
    check(host.at("2026-12-02T18:00:00"), &mut store);
    assert_eq!(host.storage_limit(), 5);
    host.set(&[("MaxStoragePercent", 15)]);
    let mut store = go_back(host.at("2026-12-02T20:00:00"), &inside[1]);
    host.limit_storage(5).unwrap();
    check(&host, &mut store);
    assert_eq!(host.storage_limit(), 15);
    assert!(store.number(state::KEEP_ALL_CHECKS).is_some());
}

/// The battery of the clock is empty, so every day begins in the past, and once someone went back to a restore point.
#[test]
fn a_clock_that_is_wrong_at_every_start_does_not_suspend_the_limits() {
    let host = Fake::new("2026-12-01T12:00:00").with(&[("MaxRestorePoints", 3)]);
    let mut store = Map::default();
    let inside = daily(&host, &mut store, 1..=4);
    let mut store = go_back(host.at("2026-12-04T15:00:00"), &inside[2]);
    for day in 5..=30 {
        check(host.at("2020-01-01T00:10:00"), &mut store);
        checks(host.at(&format!("2026-12-{day:02}T10:00:00")), &mut store, 16);
    }
    assert!(state::owned(&store).len() <= 3, "{:?}", host.names());
}

#[test]
fn a_system_restore_is_noticed_once() {
    // The second one was created while the clock was a year ahead.
    for created in ["2026-12-01T10:00:00.1234567", "2027-12-01T10:00:00"] {
        let host = Fake::new("2026-12-01T11:55:00").with(&[("MaxRestorePoints", 1)]);
        host.point("Restore Operation", local(created), retention::SYSTEM_RESTORE);
        host.frequency.set(Some(0));
        let mut store = Map::default();
        checks(&host, &mut store, 3 * 96);
        assert_eq!(host.names().len(), 2, "{:?}", host.names());
        assert!(host.logged("no restore point is deleted") <= 1);
    }
}

/// The first time the clock was a year ahead.
#[test]
fn every_system_restore_is_noticed() {
    let host = Fake::new("2027-12-01T15:00:00").with(&[("MaxRestorePoints", 1)]);
    let mut store = Map::default();
    for now in ["2027-12-01T15:00:00", "2026-12-02T15:00:00", "2026-12-04T15:00:00"] {
        store.remove(state::KEEP_ALL_CHECKS).unwrap();
        host.at(now).point("Restore Operation", local(now), retention::SYSTEM_RESTORE);
        check(&host, &mut store);
        assert_eq!(store.number(state::KEEP_ALL_CHECKS), Some(KEEP_ALL_CHECKS), "{now}");
    }
}

/// The policy with the request arrives again after someone went back to a restore point that is older than it.
#[test]
fn going_back_does_not_repeat_an_on_demand_restore_point() {
    for old_id in ["", "CHG-1"] {
        let host = Fake::new("2026-12-01T09:00:00").with(&[("MaxRestorePoints", 9)]);
        host.set_text("OnDemandId", old_id);
        let mut store = Map::default();
        check(&host, &mut store);
        let inside = daily(&host, &mut store, 1..=2);
        host.set_text("OnDemandId", "CHG-2");
        assert_eq!(check(host.at("2026-12-02T15:00:00"), &mut store), RunResult::Created);
        host.set_text("OnDemandId", old_id);
        let mut store = go_back(host.at("2026-12-02T18:00:00"), &inside[0]);
        let expected = host.names();
        checks(&host, &mut store, 3);
        host.set_text("OnDemandId", "CHG-2");
        checks(&host, &mut store, 3);
        assert_eq!(host.names(), expected);
        assert_eq!(store.text(state::LAST_ON_DEMAND_ID).as_deref(), Some("CHG-2"));
        // It stays done when that restore point is gone.
        host.points.borrow_mut().retain(|point| !point.description.contains("CHG"));
        checks(&host, &mut store, 60);
        assert_eq!(host.names().iter().filter(|name| name.contains("CHG")).count(), 0);
    }
}

/// A problem with an update is the usual reason to go back.
#[test]
fn going_back_to_before_a_windows_update_does_not_lose_any() {
    let host = Fake::new("2026-12-01T12:00:00").with(&[("MaxRestorePoints", 4)]);
    host.set_text("NameTemplate", "{COMPUTER} {BUILD} {DATE} {TIME}");
    let mut store = Map::default();
    let inside = daily(&host, &mut store, 1..=2);
    let updated = Device { build: "26100.4770".into(), ..device(true).clone() };
    let before_the_update = host.device.replace(Box::leak(Box::new(updated)));
    daily(&host, &mut store, 3..=4);
    host.device.replace(before_the_update);
    let mut store = go_back(host.at("2026-12-04T14:00:00"), &inside[1]);
    assert_eq!(check(&host, &mut store), RunResult::NotDue);
    assert_eq!(store.text(state::LAST_CREATED_NAME).as_deref(), Some("PC-01 26100.4770 2026-12-04 12:00"));
    assert_eq!(state::owned(&store).len(), 4);
}

/// When daylight saving time ends, the same local time comes twice.
#[test]
fn a_restore_point_from_the_hour_that_repeats_is_found() {
    for hour in ["01", "02"] {
        let mut host = Fake::new("2026-12-11T12:00:00");
        // 24:00 becomes 23:00, at 02:00 UTC.
        host.zone = Dst { change: Utc(Civil::new(2026, 12, 13, 2, 0, 0).as_ticks()), before: -120, after: -180 };
        host.set_text("TimeOfDay", "23:30");
        let mut store = Map::default();
        check(&host, &mut store);
        let first = parse_iso(&format!("2026-12-13T{hour}:30:00Z"), &host.zone).unwrap();
        host.now.set(first);
        interrupted(&host, &mut store, PowerLoss::BeforeItIsSaved);
        host.now.set(first.add_minutes(4 * 60));
        assert_eq!(check(&host, &mut store), RunResult::NotDue);
        assert_eq!(state::owned(&store).len(), 2, "{hour}:30 UTC");
    }
}

/// The administrator creates by hand what the engine could not create.
#[test]
fn a_name_that_anyone_can_type_does_not_make_a_restore_point_ours() {
    for (template, time_format, name) in [
        ("Backup {DATE}", "HH:mm", "Backup 2026-12-12"),
        ("Backup {DATE} {TIME}", "HH'h'", "Backup 2026-12-12 12h"),
        ("{DATE} {TIME}", "HH:mm", "2026-12-12 12:10"),
        ("{COMPUTER} {DATE} {TIME}", "HH:mm", "PC-02 2026-12-12 12:13"),
        ("Intune - {DATE} {TIME}", "HH:mm", "Before the change 2026-12-12 12:13"),
    ] {
        let host = Fake::new("2026-12-12T12:00:00").with(&[("MaxRestorePoints", 1), ("RestorePointType", 0)]);
        host.set_text("NameTemplate", template);
        host.set_text("TimeFormat", time_format);
        let mut store = Map::default();
        *host.creation_error.borrow_mut() = Some("disk error".into());
        let by_hand = Request::Create { name: Some("Before the change".into()) };
        run(&host, &mut store, &by_hand);
        assert_eq!(check(&host, &mut store), RunResult::Failed);
        *host.creation_error.borrow_mut() = None;
        host.foreign(name, "2026-12-12T12:13:30");
        for time in ["12T13:00:00", "12T20:00:00", "13T12:00:00", "14T12:00:00"] {
            check(host.at(&format!("2026-12-{time}")), &mut store);
        }
        assert_eq!(host.names().len(), 2, "{:?}", host.names());
        assert_eq!(host.names()[0], name);
    }
}

/// Windows deletes by number, and nobody knows which one it would choose.
#[test]
fn a_restore_point_whose_number_exists_twice_stays() {
    let host = Fake::new("2026-12-11T12:00:00").with(&[("MaxRestorePoints", 1)]);
    let mut store = Map::default();
    check(&host, &mut store);
    host.next_sequence.set(100);
    host.foreign("Another program", "2026-12-11T15:00:00");
    assert_eq!(check(host.at("2026-12-12T12:00:00"), &mut store), RunResult::Created);
    let expected = ["Intune - 2026-12-11 12:00", "Another program", "Intune - 2026-12-12 12:00"];
    assert_eq!(host.names(), expected);
    // When the other one is gone, the number is safe again.
    host.points.borrow_mut().remove(1);
    assert_eq!(check(host.at("2026-12-13T12:00:00"), &mut store), RunResult::Created);
    assert_eq!(host.names(), ["Intune - 2026-12-13 12:00"]);
}

/// The clock was a year ahead when this restore point was created.
#[test]
fn a_restore_point_dated_in_the_future_never_pushes_a_new_one_out() {
    for is_in_the_list in [true, false] {
        let host = Fake::new("2027-12-11T12:00:00").with(&[("MaxRestorePoints", 1)]);
        let mut store = Map::default();
        assert_eq!(check(&host, &mut store), RunResult::Created);
        host.hidden_until.borrow_mut().clear();
        if !is_in_the_list {
            store = Map::default();
        }
        for day in 11..=12 {
            assert_eq!(check(host.at(&format!("2026-12-{day}T12:00:00")), &mut store), RunResult::Created);
            assert_eq!(host.names().pop(), Some(format!("Intune - 2026-12-{day} 12:00")));
            checks(&host, &mut store, 40);
        }
        assert_eq!(host.names().len(), 1, "{:?}", host.names());
    }
}

#[test]
fn an_interrupted_creation_that_left_nothing_changes_nothing() {
    let host = Fake::new("2026-12-11T12:00:00");
    let mut store = Map::default();
    check(&host, &mut store);
    interrupted(host.at("2026-12-12T12:00:00"), &mut store, PowerLoss::BeforeItExists);
    // The same name, but older than the interrupted run: someone else created it.
    host.foreign("Intune - 2026-12-12 12:00", "2026-12-12T11:00:00");
    assert_eq!(check(host.at("2026-12-12T12:15:00"), &mut store), RunResult::Created);
    let expected = ["Intune - 2026-12-11 12:00", "Intune - 2026-12-12 12:00", "Intune - 2026-12-12 12:15"];
    assert_eq!(host.names(), expected);
    assert_eq!(state::owned(&store).len(), 2);
}

#[test]
fn success_without_a_restore_point_is_a_failure() {
    let host = Fake::new("2026-12-12T12:00:00");
    host.creates_nothing.set(true);
    // The same name already exists: it must not be taken for the new one.
    host.foreign("Intune - 2026-12-12 12:00", "2026-12-12T11:00:00");
    let Outcome::Finished { result, message } = run(&host, &mut Map::default(), &Request::Check) else { panic!() };
    assert_eq!(result, RunResult::Failed);
    assert!(message.contains("no new restore point was found"), "{message}");
}

/// The trap that made version 1 create a restore point every 15 minutes.
#[test]
fn a_restore_point_that_windows_shows_late_is_found() {
    for seconds in [0, 1, 2, 30, 299] {
        let host = Fake::new("2026-12-12T12:00:00");
        host.appears_after.set(seconds);
        let mut store = Map::default();
        assert_eq!(check(&host, &mut store), RunResult::Created, "{seconds} s");
        assert_eq!(check(host.at("2026-12-12T12:15:00"), &mut store), RunResult::NotDue);
        assert_eq!(host.names().len(), 1);
    }
}

#[test]
fn a_problem_while_looking_for_the_new_restore_point_does_not_lose_it() {
    let host = Fake::new("2026-12-12T12:00:00");
    host.enumeration_errors_after_creation.set(3);
    assert_eq!(check(&host, &mut Map::default()), RunResult::Created);
    assert_eq!(host.names().len(), 1);

    let host = Fake::new("2026-12-12T12:00:00");
    host.enumeration_errors_after_creation.set(u32::MAX);
    let mut store = Map::default();
    let Outcome::Finished { result, message } = run(&host, &mut store, &Request::Check) else { panic!() };
    assert_eq!(result, RunResult::Failed);
    assert!(message.contains("WMI is busy"), "{message}");
    host.enumeration_errors_after_creation.set(0);
    assert_eq!(check(host.at("2026-12-12T12:20:00"), &mut store), RunResult::NotDue);
    assert_eq!(host.names().len(), 1);
}

#[test]
fn storage_limit() {
    let host = Fake::new("2026-12-12T12:00:00").with(&[("EnsureSystemProtection", 1), ("MaxStoragePercent", 10)]);
    let mut store = Map::default();
    check(&host, &mut store);
    assert_eq!(host.storage_limit(), 10);
    assert_eq!(host.logged("storage limited to 10%"), 1);
    let first = |text: &str| host.log.borrow().iter().position(|(_, line)| line.contains(text)).unwrap();
    assert!(first("storage limited") < first("Creating restore point"), "there may be no room without it");

    // Someone changed it: corrected 6 hours after the last time, and never applied twice for nothing. Asking Windows
    // costs more than the rest of a check.
    host.storage.set(Some(Storage { used: 0, limit: 200 * GIGABYTE, volume: 200 * GIGABYTE }));
    checks(&host, &mut store, 23);
    assert_eq!(host.storage_limit(), 100);
    checks(&host, &mut store, 1);
    assert_eq!(host.storage_limit(), 10);
    check(host.at("2026-12-13T12:00:00"), &mut store);
    assert_eq!(host.logged("storage limited to 10%"), 2);
}

#[test]
fn storage_that_does_not_exist_yet_is_limited_after_the_first_restore_point() {
    let host = Fake::new("2026-12-12T12:00:00").with(&[("EnsureSystemProtection", 1), ("MaxStoragePercent", 5)]);
    host.storage.set(None);
    assert_eq!(check(&host, &mut Map::default()), RunResult::Created);
    assert_eq!(host.storage_limit(), 5);
}

#[test]
fn retention_removes_only_what_this_policy_created() {
    let host = Fake::new("2026-12-01T12:00:00").with(&[("MaxRestorePoints", 3)]);
    let mut store = Map::default();
    let foreign = host.foreign("Windows Update", "2026-11-01T10:00:00");
    for day in 1..=9 {
        assert_eq!(check(host.at(&format!("2026-12-{day:02}T12:00:00")), &mut store), RunResult::Created);
    }
    let expected =
        ["Windows Update", "Intune - 2026-12-07 12:00", "Intune - 2026-12-08 12:00", "Intune - 2026-12-09 12:00"];
    assert_eq!(host.names(), expected);
    assert_eq!(host.points.borrow()[0].sequence, foreign);
    assert_eq!(state::owned(&store).len(), 3);
    assert_eq!(host.event_ids().iter().filter(|event| **event == Event::Removed).count(), 6);

    // A lower limit is applied by the next check, not by the next creation.
    host.set(&[("MaxRestorePoints", 1)]);
    assert_eq!(check(host.at("2026-12-09T12:15:00"), &mut store), RunResult::NotDue);
    assert_eq!(host.names(), ["Windows Update", "Intune - 2026-12-09 12:00"]);
}

#[test]
fn a_reused_sequence_number_is_never_removed() {
    let host = Fake::new("2026-12-01T12:00:00").with(&[("MaxRestorePoints", 1)]);
    let mut store = Map::default();
    check(&host, &mut store);
    let sequence = host.points.borrow()[0].sequence;
    // System Restore was reset: the numbers start again and another program now has ours.
    host.points.borrow_mut().clear();
    host.next_sequence.set(sequence);
    assert_eq!(host.foreign("Driver", "2026-12-02T11:00:00"), sequence);
    assert_eq!(check(host.at("2026-12-02T12:00:00"), &mut store), RunResult::Created);
    assert_eq!(host.names(), ["Driver", "Intune - 2026-12-02 12:00"]);
}

#[test]
fn retention_by_age() {
    let host = Fake::new("2026-12-01T12:00:00").with(&[("Frequency", 4), ("MaxAgeDays", 40)]);
    let mut store = Map::default();
    for (month, expected) in [("2026-12", 1), ("2027-01", 2), ("2027-02", 2), ("2027-03", 2)] {
        assert_eq!(check(host.at(&format!("{month}-01T12:00:00")), &mut store), RunResult::Created);
        assert_eq!(host.names().len(), expected, "{month}");
    }
    assert_eq!(host.logged("older than 40 days"), 2);
}

#[test]
fn a_problem_with_old_restore_points_does_not_hide_the_new_one() {
    let host = Fake::new("2026-12-01T12:00:00").with(&[("MaxRestorePoints", 1)]);
    let mut store = Map::default();
    check(&host, &mut store);
    host.removal_error.set(true);
    assert_eq!(check(host.at("2026-12-02T12:00:00"), &mut store), RunResult::Created);
    assert_eq!(host.names().len(), 2);
    assert_eq!(state::owned(&store).len(), 2, "still ours, to be removed later");
    host.removal_error.set(false);
    check(host.at("2026-12-02T18:15:00"), &mut store);
    assert_eq!(host.names(), ["Intune - 2026-12-02 12:00"]);
}

/// Its list has only numbers, and Windows can use a number again.
#[test]
fn restore_points_of_version_1_are_recognized_by_their_name_and_not_by_their_number() {
    let host = Fake::new("2026-12-10T10:20:00").with(&[("MaxRestorePoints", 2)]);
    host.set_text("NameTemplate", "V1 {DATE} {TIME}");
    host.set_text("TimeFormat", "HH:mm:ss");
    for (name, created, kind) in [
        ("V1 2026-12-10 09:30:00", "2026-12-10T09:30:02", 12),
        ("V1 2026-12-10 09:45:00", "2026-12-10T09:46:55", 12),
        ("V1 2026-12-10 10:00:00", "2026-12-10T10:00:00", 12),
        // Almost: another time, another type, another name.
        ("V1 2026-12-10 09:30:00", "2026-12-10T10:05:00", 12),
        ("V1 2026-12-10 10:06:00", "2026-12-10T10:06:01", 0),
        ("Intune - 2026-12-10 10:07", "2026-12-10T10:07:01", 12),
    ] {
        host.point(name, local(created), kind);
    }
    let mut store = Map::default();
    let numbers: Vec<String> = host.points.borrow().iter().map(|point| point.sequence.to_string()).collect();
    store.set_list("OwnedSequences", &numbers).unwrap();
    store.set_text(state::V1_INSTALLED, "ABCDEF").unwrap();
    store.set_number("AppliedMaxStoragePercent", 10).unwrap();
    store.set_text(state::LAST_CREATED_TIME, "2026-12-10T09:30:02.0000000-03:00").unwrap();
    store.set_text(state::LAST_RESULT, "Failed").unwrap();
    // The newest one is enough until the next scheduled time.
    assert_eq!(check(&host, &mut store), RunResult::NotDue);
    assert!(state::V1_LEFTOVERS.iter().all(|name| !store.values.contains_key(*name)));
    assert_eq!(state::owned(&store).len(), 3);
    assert_eq!(check(host.at("2026-12-10T12:00:00"), &mut store), RunResult::Created);
    // The limits start some hours later, because the registry is new.
    assert_eq!(host.names().len(), 7);
    checks(&host, &mut store, 48);
    let others = ["V1 2026-12-10 09:30:00", "V1 2026-12-10 10:06:00", "Intune - 2026-12-10 10:07"];
    let expected: Vec<_> =
        ["V1 2026-12-10 10:00:00"].into_iter().chain(others).chain(["V1 2026-12-10 12:00:00"]).collect();
    assert_eq!(host.names(), expected);
}

/// What it leaves when it always fails, as on recent versions of Windows: no list, and no last restore point.
#[test]
fn restore_points_that_version_1_did_not_notice_count_for_the_schedule() {
    let host = Fake::new("2026-12-10T12:20:00");
    for time in ["12:00", "12:15"] {
        host.point(&format!("Intune - 2026-12-10 {time}"), local(&format!("2026-12-10T{time}:03")), 12);
    }
    let mut store = Map::default();
    store.set_text(state::V1_INSTALLED, "ABCDEF").unwrap();
    store.set_text(state::LAST_RESULT, "Failed").unwrap();
    assert_eq!(check(&host, &mut store), RunResult::NotDue);
    assert_eq!(store.text(state::HEALTH).as_deref(), Some("Healthy"));
    assert_eq!(store.text(state::LAST_CREATED_NAME).as_deref(), Some("Intune - 2026-12-10 12:15"));
    assert_eq!(host.names().len(), 2);
}

/// Version 1 took the 0 that an interrupted creation left behind for the original value, and always put it back.
#[test]
fn the_creation_limit_that_version_1_lost_is_repaired() {
    for (found, expected) in [(Some(0), None), (Some(1440), Some(1440)), (None, None)] {
        // Whatever the policy says, and even when the restore points cannot be read.
        for (enabled, disabled_by_policy, errors) in [(1, false, 0), (0, false, 0), (1, true, 0), (1, false, u32::MAX)]
        {
            let host = Fake::new("2026-12-12T10:00:00").with(&[("Enabled", enabled)]);
            host.disabled_by_policy.set(disabled_by_policy);
            host.enumeration_errors.set(errors);
            host.frequency.set(found);
            let mut store = Map::default();
            store.set_text(state::V1_INSTALLED, "ABCDEF").unwrap();
            check(&host, &mut store);
            assert_eq!(host.frequency.get(), expected);
            assert_eq!(host.logged("24-hour limit"), usize::from(found == Some(0)));
            // Later it is the choice of the administrator.
            host.frequency.set(Some(0));
            check(host.at("2026-12-13T12:00:00"), &mut store);
            assert_eq!(host.frequency.get(), Some(0));
        }
    }
}

#[test]
fn conditions_are_reported_once() {
    let host = Fake::new("2026-12-12T12:00:00").with(&[("Enabled", 0)]);
    let mut store = Map::default();
    assert_eq!(check(&host, &mut store), RunResult::NotEnabled);
    assert_eq!(check(&host, &mut store), RunResult::NotEnabled);
    assert_eq!(store.text(state::HEALTH).as_deref(), Some("Off"));
    assert_eq!(host.logged("is not enabled"), 1);
    assert!(host.event_ids().is_empty());

    host.set(&[("Enabled", 1)]);
    host.disabled_by_policy.set(true);
    assert_eq!(check(&host, &mut store), RunResult::DisabledByWindowsPolicy);
    assert_eq!(check(&host, &mut store), RunResult::DisabledByWindowsPolicy);
    *host.device.borrow_mut() = device(false);
    assert_eq!(check(&host, &mut store), RunResult::NotSupported);
    assert_eq!(check(&host, &mut store), RunResult::NotSupported);
    assert_eq!(host.event_ids(), [Event::NotAvailable; 2]);
    assert!(host.names().is_empty());
}

#[test]
fn a_condition_that_ends_does_not_stay_in_the_report() {
    let host = Fake::new("2026-12-12T12:00:00");
    let mut store = Map::default();
    check(&host, &mut store);
    host.set(&[("Enabled", 0)]);
    check(host.at("2026-12-12T12:15:00"), &mut store);
    host.set(&[("Enabled", 1)]);
    assert_eq!(check(host.at("2026-12-12T12:30:00"), &mut store), RunResult::NotDue);
    assert_eq!(store.text(state::LAST_RESULT).as_deref(), Some("NotDue"));
    assert_eq!(store.text(state::HEALTH).as_deref(), Some("Healthy"));
    assert_eq!(host.names().len(), 1);
}

#[test]
fn created_by_hand() {
    let host = Fake::new("2026-12-12T12:00:00").with(&[("Enabled", 0), ("SkipOnBattery", 1)]);
    let mut store = Map::default();
    host.battery.set(true);
    let create = |name: Option<&str>, store: &mut Map| match run(
        &host,
        store,
        &Request::Create { name: name.map(str::to_owned) },
    ) {
        Outcome::Finished { result, .. } => result,
        Outcome::WaitUntil(_) => panic!("a person is waiting for this"),
    };
    assert_eq!(create(None, &mut store), RunResult::Created);
    assert_eq!(create(Some("Before driver {DATE}"), &mut store), RunResult::Created);
    assert_eq!(host.names(), ["Intune - 2026-12-12 12:00", "Before driver 2026-12-12"]);
    *host.creation_error.borrow_mut() = Some("VSS error".into());
    assert_eq!(create(None, &mut store), RunResult::Failed);
    assert_eq!(store.number(state::CONSECUTIVE_FAILURES), None, "the schedule is not affected");
    host.disabled_by_policy.set(true);
    assert_eq!(create(None, &mut store), RunResult::DisabledByWindowsPolicy);
}

#[test]
fn invalid_values_are_logged_once_per_change() {
    let host = Fake::new("2026-12-12T12:00:00").with(&[("Frequency", 9)]);
    let mut store = Map::default();
    check(&host, &mut store);
    check(host.at("2026-12-12T12:15:00"), &mut store);
    assert_eq!(host.logged("Frequency=\"9\" is outside 1-5"), 1);
    assert_eq!(host.logged("Policy read: enabled, every day at 12:00."), 1);
    host.set(&[("Frequency", 3)]);
    check(host.at("2026-12-12T12:30:00"), &mut store);
    assert_eq!(host.logged("Policy read: enabled, every Monday at 12:00."), 1);
}

#[test]
fn version_1_is_removed_whenever_it_comes_back() {
    let host = Fake::new("2026-12-12T12:00:00");
    let mut store = Map::default();
    *host.previous_version.borrow_mut() = Some("scheduled task".into());
    check(&host, &mut store);
    assert_eq!(host.event_ids(), [Event::PreviousVersionRemoved, Event::Created]);
    check(host.at("2026-12-12T12:15:00"), &mut store);
    assert_eq!(host.logged("Version 1 was found and removed (scheduled task)"), 1);
}

#[test]
fn problems_with_wmi_or_the_registry_are_reported() {
    let host = Fake::new("2026-12-12T12:00:00").with(&[("SkipIfRecentMinutes", 60)]);
    let mut store = Map::default();
    host.enumeration_errors.set(u32::MAX);
    assert_eq!(check(&host, &mut store), RunResult::Failed);
    assert!(store.text(state::LAST_MESSAGE).unwrap().contains("WMI is broken"));
    assert_eq!(host.frequency.get(), None);

    store.read_only = true;
    assert_eq!(check(&host, &mut store), RunResult::Error);
    assert_eq!(host.logged("Unexpected error: access denied"), 1);
}

/// Ends a run at each of its writes, one after the other, and looks at what the next checks make of it.
#[test]
fn a_run_that_ends_at_any_write_neither_loses_nor_repeats_a_restore_point() {
    for problem in [WriteProblem::PowerLoss, WriteProblem::Error] {
        for (on_demand, kept) in [(false, 5), (true, 5), (false, 1)] {
            for writes in 0.. {
                let case = format!("{problem:?} after {writes} writes, on demand: {on_demand}, kept: {kept}");
                let host = Fake::new("2026-12-10T12:00:00").with(&[("MaxRestorePoints", kept)]);
                let mut store = Map::default();
                assert_eq!(check(&host, &mut store), RunResult::Created);
                host.foreign("Windows Update", "2026-12-10T13:00:00");
                let (day, time) = if on_demand { (10, "15") } else { (11, "12") };
                host.set_text("OnDemandId", if on_demand { "CHG-1" } else { "" });
                host.at(&format!("2026-12-{day}T{time}:00:00"));

                store.writes = Some((writes, problem));
                let run = || run(&host, &mut store, &Request::Check);
                let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(run));
                let is_complete = store.writes.take().is_some();
                // The rest of that day, and the creation of the next one, which completes the list.
                for minutes in [16, 32, 48] {
                    check(host.at(&format!("2026-12-{day}T{time}:{minutes}:00")), &mut store);
                }
                for time in ["12:00", "12:16", "19:00"] {
                    check(host.at(&format!("2026-12-{}T{time}:00", day + 1)), &mut store);
                }

                let expected = kept.min(3) as usize;
                assert_eq!(host.points.borrow().len(), expected + 1, "{case}: {:?}", host.names());
                assert!(host.names().contains(&"Windows Update".to_owned()), "{case}");
                assert_eq!(state::owned(&store).len(), expected, "{case}");
                assert_eq!(host.frequency.get(), None, "{case}");
                assert_eq!(store.text(state::HEALTH).as_deref(), Some("Healthy"), "{case}");
                if is_complete {
                    assert!(writes > 10, "{case}");
                    break;
                }
            }
        }
    }
}

/// Two years of a laptop that is slow, fails, and is turned off, all at random. Other programs create restore points,
/// Windows is updated, the policy changes, and sometimes someone goes back to a restore point, ours or not.
#[test]
fn long_simulation() {
    let mut seed = 20_261_224u64;
    let mut random = |limit: u64| {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (seed >> 33) % limit
    };
    // What the administrator wants now. The device may have an older policy for some checks after going back.
    let (mut maximum, mut storage) = (5, 8);
    let mut policy_arrives_after = 0;
    let host = Fake::new("2026-01-01T00:00:00").with(&[
        ("MaxRestorePoints", maximum),
        ("MaxAgeDays", 30),
        ("SkipOnBattery", 1),
        ("RandomDelayMinutes", 90),
        ("EnsureSystemProtection", 1),
        ("MaxStoragePercent", storage),
        ("MinFreeSpaceGB", 10),
    ]);
    host.set_text("NameTemplate", "Intune {BUILD} {DATE} {TIME}");
    host.room_is_short.set(false);
    let mut store = Map::default();
    let start = host.now.get();
    let mut now = start;
    let mut foreign = 0;
    // The day of every restore point of ours that Windows ever had, by sequence number.
    let mut created = BTreeMap::<u32, i64>::new();
    // The last restore point to which someone may go back, and what it has inside.
    let mut way_back = None;
    let (mut interruptions, mut returns) = (0, 0);
    let mut on_days = std::collections::BTreeSet::new();
    let delay = i64::from(schedule::device_delay(&host.device().id, 90)) * TICKS_PER_MINUTE;
    let ours = || -> Vec<RestorePoint> {
        host.points.borrow().iter().filter(|point| point.description.starts_with("Intune")).cloned().collect()
    };
    while now.0 < start.0 + 730 * TICKS_PER_DAY {
        now = now.max(host.now.get()).add_minutes(15);
        if random(60) == 0 {
            now = now.add_minutes(random(3000) as i64); // off for up to two days
            host.session_start.set(Some(now.add_minutes(-1)));
        }
        host.now.set(now);
        host.battery.set(random(3) == 0);
        if random(40) == 0 {
            host.free.set(if random(5) == 0 { 5 } else { 50 } * GIGABYTE);
        }
        *host.creation_error.borrow_mut() = (random(8) == 0).then(|| "random failure".to_owned());
        if random(700) == 0 {
            (maximum, storage) = (3 + random(6), 5 + random(6));
            policy_arrives_after = policy_arrives_after.max(1);
        }
        if policy_arrives_after > 0 {
            policy_arrives_after -= 1;
            if policy_arrives_after == 0 {
                host.set(&[("MaxRestorePoints", maximum), ("MaxStoragePercent", storage)]);
            }
        }
        if random(3000) == 0 {
            let build = format!("26100.{}", 4061 + random(5000));
            host.device.replace(Box::leak(Box::new(Device { build, ..host.device().clone() })));
        }
        let inside =
            |store: &Map| (store.clone(), host.frequency.get(), host.values.borrow().clone(), *host.device.borrow());
        if random(400) == 0 {
            foreign += 1;
            host.point(&format!("Program {foreign}"), now, 12 * (random(2) as u32));
            way_back = Some((format!("Program {foreign}"), inside(&store)));
        }
        if random(1000) == 0 {
            host.protection.set(false);
        }
        host.appears_after.set(if random(6) == 0 { random(1200) as i64 } else { 2 });
        host.storage_is_unknown.set(random(50) == 0);
        let storage_before = host.storage_limit();
        if random(1500) == 0
            && let Some((name, (registry, frequency, policy, device))) = way_back.take()
            && host.names().contains(&name)
        {
            returns += 1;
            store = go_back(&host, &registry);
            host.frequency.set(frequency);
            host.values.replace(policy);
            host.device.replace(device);
            policy_arrives_after = 1 + random(20);
            now = host.now.get();
        }
        let is_interrupted = random(12) == 0;
        let mut was_interrupted = false;
        let before = ours();
        let day = |utc: Utc| host.zone.to_local(utc).as_ticks().div_euclid(TICKS_PER_DAY);
        // Daily at 12:00 plus the delay of this device: the scheduled time that must have been met by now.
        let slot = |utc: Utc| {
            let days = (host.zone.to_local(utc).as_ticks() - delay - TICKS_PER_DAY / 2).div_euclid(TICKS_PER_DAY);
            days * TICKS_PER_DAY + TICKS_PER_DAY / 2
        };
        for _ in 0..3 {
            let slot = slot(host.now.get());
            let is_met = |store: &Map| {
                let last = state::time(store, state::LAST_SATISFIED, &host.zone);
                last.is_some_and(|last| host.zone.to_local(last).as_ticks() >= slot)
            };
            let was_met = is_met(&store);
            host.power_loss.set(is_interrupted.then_some(PowerLoss::BeforeItIsSaved));
            let done =
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(&host, &mut store, &Request::Check)));
            let Ok(outcome) = done else {
                interruptions += 1;
                was_interrupted = true;
                way_back = Some((host.names().pop().unwrap(), inside(&store)));
                now = host.now.get().add_minutes(15);
                host.session_start.set(Some(now.add_minutes(-5)));
                break;
            };
            match outcome {
                Outcome::WaitUntil(until) => {
                    assert!(until > host.now.get() && until <= host.now.get().add_minutes(TASK_MINUTES));
                    host.now.set(until);
                }
                Outcome::Finished { result, message } => {
                    assert_ne!(result, RunResult::Error, "{message}");
                    let expected = match result {
                        RunResult::Created => (false, true),
                        // What an earlier run did not save may be found now.
                        RunResult::NotDue => (was_met, true),
                        _ => (false, false),
                    };
                    let when = host.zone.to_local(host.now.get());
                    assert_eq!((was_met, is_met(&store)), expected, "{result} at {when}: {message}");
                    // The limits never wait for more than 6 hours, whatever the restore point waits for.
                    let last = state::time(&store, state::LAST_MAINTENANCE, &host.zone);
                    let is_recent = last.is_some_and(|last| host.now.get().minutes_since(last) < MAINTENANCE_MINUTES);
                    assert!(is_recent || result == RunResult::Failed, "{result} at {when}: {last:?}");
                    break;
                }
            }
        }
        on_days.insert(day(now));
        assert!(host.frequency.get().is_none() || was_interrupted);
        let points = host.points.borrow();
        assert_eq!(points.iter().filter(|point| point.description.starts_with("Program")).count(), foreign);
        assert_eq!(points.iter().filter(|point| point.kind == retention::SYSTEM_RESTORE).count(), returns);
        drop(points);
        let after = ours();
        created.extend(after.iter().map(|point| (point.sequence, day(point.created.unwrap()))));
        // Not even an old policy deletes what the administrator wants to keep now.
        for gone in before.iter().filter(|point| !after.contains(point)) {
            let newer = after.iter().filter(|point| point.created > gone.created).count() as u64;
            let age = now.0 - gone.created.unwrap().0;
            assert!(newer >= maximum || age > 30 * TICKS_PER_DAY, "{gone:?} at {}", host.zone.to_local(now));
        }
        // Nor does it leave Windows less room for them.
        assert!(host.storage_limit() >= storage_before.min(storage as u32), "{storage} at {}", host.zone.to_local(now));
        // After every clean-up the list has all the restore points of ours that Windows shows, and no more than the policy
        // allows.
        let owned = state::owned(&store);
        let last_maintenance = state::time(&store, state::LAST_MAINTENANCE, &host.zone);
        let hidden = host.hidden_until.borrow();
        let is_shown = |point: &RestorePoint, at| hidden.get(&point.sequence).is_none_or(|until| *until <= at);
        let is_clean = |last| last >= now && after.iter().all(|point| is_shown(point, last));
        if last_maintenance.is_some_and(is_clean) && !was_interrupted {
            let limit = Policy::read(&host.values.borrow()).max_restore_points as usize;
            let keeps_all = store.number(state::KEEP_ALL_CHECKS).is_some();
            assert!(after.len() <= limit || keeps_all, "{} at {}", after.len(), host.zone.to_local(now));
            let percent = Policy::read(&host.values.borrow()).max_storage_percent;
            assert!(host.storage_limit() == percent || keeps_all, "{percent}% at {}", host.zone.to_local(now));
            assert_eq!(after.len(), owned.len());
            assert!(after.iter().all(|point| owned.iter().any(|mine| mine.matches(point))));
        }
        assert!(after.len() <= 13, "{}", after.len());
    }
    assert!(interruptions > 10 && returns > 3, "{interruptions} interruptions, {returns} returns");
    let mut days = BTreeMap::<i64, u32>::new();
    created.values().for_each(|day| *days.entry(*day).or_default() += 1);
    // Never more than two on the same day (one late from the day before and the one of the day).
    assert!(days.values().all(|count| *count <= 2), "{days:?}");
    assert!(days.len() > on_days.len() * 6 / 10, "{} of {}", days.len(), on_days.len());
}
