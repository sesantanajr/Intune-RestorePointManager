//! The policy: which registry values exist, their limits and defaults, and how invalid values are handled.
//!
//! `policies/RestorePointManager.admx` writes these values. The test `tests/admx.rs` checks that the ADMX and this file
//! agree on every name, limit and default.

use crate::clock::Civil;
use crate::{dotnet, name};
use std::collections::BTreeMap;

pub const POLICY_KEY: &str = r"SOFTWARE\Policies\Jornada365\RestorePointManager";

/// A number written by the policy.
#[derive(Clone, Copy, Debug)]
pub struct Number {
    pub name: &'static str,
    pub min: u32,
    pub max: u32,
    pub default: u32,
}

const fn number(name: &'static str, min: u32, max: u32, default: u32) -> Number {
    Number { name, min, max, default }
}

pub const ENABLED: Number = number("Enabled", 0, 1, 0);
pub const RESTORE_POINT_TYPE: Number = number("RestorePointType", 0, 12, 12);
pub const FREQUENCY: Number = number("Frequency", 1, 5, 2);
pub const INTERVAL_HOURS: Number = number("IntervalHours", 1, 720, 24);
pub const DAY_OF_WEEK: Number = number("DayOfWeek", 0, 6, 1);
pub const DAY_OF_MONTH: Number = number("DayOfMonth", 1, 31, 1);
pub const CREATE_AT_STARTUP: Number = number("CreateAtStartup", 0, 1, 0);
pub const RANDOM_DELAY_MINUTES: Number = number("RandomDelayMinutes", 0, 720, 0);
pub const ENSURE_SYSTEM_PROTECTION: Number = number("EnsureSystemProtection", 0, 1, 0);
pub const MAX_STORAGE_PERCENT: Number = number("MaxStoragePercent", 0, 100, 0);
pub const MIN_FREE_SPACE_GB: Number = number("MinFreeSpaceGB", 0, 500, 0);
pub const MAX_RESTORE_POINTS: Number = number("MaxRestorePoints", 0, 64, 0);
pub const MAX_AGE_DAYS: Number = number("MaxAgeDays", 0, 365, 0);
pub const SKIP_ON_BATTERY: Number = number("SkipOnBattery", 0, 1, 0);
pub const SKIP_IF_RECENT_MINUTES: Number = number("SkipIfRecentMinutes", 0, 10_080, 0);
pub const VERBOSE_LOG: Number = number("VerboseLog", 0, 1, 0);

pub const NUMBERS: [Number; 16] = [
    ENABLED,
    RESTORE_POINT_TYPE,
    FREQUENCY,
    INTERVAL_HOURS,
    DAY_OF_WEEK,
    DAY_OF_MONTH,
    CREATE_AT_STARTUP,
    RANDOM_DELAY_MINUTES,
    ENSURE_SYSTEM_PROTECTION,
    MAX_STORAGE_PERCENT,
    MIN_FREE_SPACE_GB,
    MAX_RESTORE_POINTS,
    MAX_AGE_DAYS,
    SKIP_ON_BATTERY,
    SKIP_IF_RECENT_MINUTES,
    VERBOSE_LOG,
];

/// A text written by the policy.
#[derive(Clone, Copy, Debug)]
pub struct Text {
    pub name: &'static str,
    pub default: &'static str,
    /// Longest text the policy editor accepts.
    pub max_length: usize,
}

pub const NAME_TEMPLATE: Text = Text { name: "NameTemplate", default: name::DEFAULT_TEMPLATE, max_length: 200 };
pub const DATE_FORMAT: Text = Text { name: "DateFormat", default: "yyyy-MM-dd", max_length: 40 };
pub const TIME_FORMAT: Text = Text { name: "TimeFormat", default: "HH:mm", max_length: 40 };
pub const TIME_OF_DAY: Text = Text { name: "TimeOfDay", default: "12:00", max_length: 5 };
pub const ON_DEMAND_ID: Text = Text { name: "OnDemandId", default: "", max_length: 64 };

pub const TEXTS: [Text; 5] = [NAME_TEMPLATE, DATE_FORMAT, TIME_FORMAT, TIME_OF_DAY, ON_DEMAND_ID];

/// A policy value as found in the registry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Raw {
    Number(u64),
    Text(String),
    /// A type the policy never writes (REG_BINARY, for example).
    Other,
}

/// All values found in the policy key, by name (registry names ignore case, so the key is in lower case).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Values(BTreeMap<String, (String, Raw)>);

impl Values {
    pub fn set(&mut self, name: &str, value: Raw) {
        self.0.insert(name.to_ascii_lowercase(), (name.to_owned(), value));
    }

    pub fn get(&self, name: &str) -> Option<&Raw> {
        self.0.get(&name.to_ascii_lowercase()).map(|(_, value)| value)
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Name and value of everything found, in alphabetical order.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &Raw)> {
        self.0.values().map(|(name, value)| (name.as_str(), value))
    }

    /// Changes whenever any value changes. Kept in the state key, so it must not depend on the compiler version.
    pub fn fingerprint(&self) -> String {
        let mut text = String::new();
        for (name, value) in &self.0 {
            text.push_str(&format!("{name}={:?};", value.1));
        }
        format!("{:016x}", crate::hash(&text))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Frequency {
    /// Every `IntervalHours` hours.
    Interval,
    Daily,
    Weekly,
    Monthly,
    /// Only when the device starts.
    Startup,
}

/// The policy after validation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Policy {
    pub enabled: bool,
    pub name_template: String,
    pub date_format: String,
    pub time_format: String,
    /// 12 (MODIFY_SETTINGS) or 0 (APPLICATION_INSTALL).
    pub restore_point_type: u32,
    pub frequency: Frequency,
    pub interval_hours: u32,
    /// Seconds since midnight, local time.
    pub time_of_day: u32,
    /// 0 = Sunday.
    pub day_of_week: u32,
    pub day_of_month: u32,
    pub create_at_startup: bool,
    pub random_delay_minutes: u32,
    pub ensure_system_protection: bool,
    pub max_storage_percent: u32,
    pub min_free_space_gb: u32,
    pub max_restore_points: u32,
    pub max_age_days: u32,
    pub skip_on_battery: bool,
    pub skip_if_recent_minutes: u32,
    pub on_demand_id: Option<String>,
    pub verbose_log: bool,
    /// Invalid values that were replaced with the default.
    pub warnings: Vec<String>,
}

impl Default for Policy {
    fn default() -> Self {
        Self::read(&Values::default())
    }
}

impl Policy {
    /// Validates the values. An invalid one never stops the engine: it uses the default and adds a warning.
    pub fn read(values: &Values) -> Self {
        let mut reader = Reader { values, warnings: Vec::new() };

        let date_format = reader.format(DATE_FORMAT);
        let time_format = reader.format(TIME_FORMAT);
        let time_text = reader.text(TIME_OF_DAY);
        let time_of_day = parse_time_of_day(&time_text).unwrap_or_else(|| {
            reader.warn(format!("TimeOfDay=\"{time_text}\" is not HH:mm; using {}.", TIME_OF_DAY.default));
            12 * 3600
        });
        let mut restore_point_type = reader.number(RESTORE_POINT_TYPE);
        if !matches!(restore_point_type, 0 | 12) {
            reader.warn(format!("RestorePointType={restore_point_type} is not supported; using 12."));
            restore_point_type = 12;
        }
        let mut on_demand_id = Some(reader.text(ON_DEMAND_ID)).filter(|id| !id.is_empty());
        if on_demand_id.as_ref().is_some_and(|id| id.encode_utf16().count() > ON_DEMAND_ID.max_length) {
            reader.warn(format!("OnDemandId is longer than {} characters; ignored.", ON_DEMAND_ID.max_length));
            on_demand_id = None;
        }

        Self {
            enabled: reader.switch(ENABLED),
            name_template: reader.text(NAME_TEMPLATE),
            date_format,
            time_format,
            restore_point_type,
            frequency: match reader.number(FREQUENCY) {
                1 => Frequency::Interval,
                3 => Frequency::Weekly,
                4 => Frequency::Monthly,
                5 => Frequency::Startup,
                _ => Frequency::Daily,
            },
            interval_hours: reader.number(INTERVAL_HOURS),
            time_of_day,
            day_of_week: reader.number(DAY_OF_WEEK),
            day_of_month: reader.number(DAY_OF_MONTH),
            create_at_startup: reader.switch(CREATE_AT_STARTUP),
            random_delay_minutes: reader.number(RANDOM_DELAY_MINUTES),
            ensure_system_protection: reader.switch(ENSURE_SYSTEM_PROTECTION),
            max_storage_percent: reader.number(MAX_STORAGE_PERCENT),
            min_free_space_gb: reader.number(MIN_FREE_SPACE_GB),
            max_restore_points: reader.number(MAX_RESTORE_POINTS),
            max_age_days: reader.number(MAX_AGE_DAYS),
            skip_on_battery: reader.switch(SKIP_ON_BATTERY),
            skip_if_recent_minutes: reader.number(SKIP_IF_RECENT_MINUTES),
            on_demand_id,
            verbose_log: reader.switch(VERBOSE_LOG),
            warnings: reader.warnings,
        }
    }

    /// The schedule in words, for the log and the `status` command.
    pub fn describe_schedule(&self) -> String {
        let time = format!("{:02}:{:02}", self.time_of_day / 3600, self.time_of_day / 60 % 60);
        let mut text = match self.frequency {
            Frequency::Interval if self.interval_hours == 1 => "every hour".to_owned(),
            Frequency::Interval => format!("every {} hours", self.interval_hours),
            Frequency::Daily => format!("every day at {time}"),
            Frequency::Weekly => format!("every {} at {time}", crate::dotnet::DAYS[self.day_of_week as usize]),
            Frequency::Monthly => format!("on day {} of every month at {time}", self.day_of_month),
            Frequency::Startup => "at every startup".to_owned(),
        };
        if self.random_delay_minutes > 0 && self.has_time_of_day() {
            text.push_str(&format!(", spread over {} minutes", self.random_delay_minutes));
        }
        if self.create_at_startup && self.frequency != Frequency::Startup {
            text.push_str(", and at every startup");
        }
        text
    }

    /// Whether starting the device can make a restore point due.
    pub fn watches_startup(&self) -> bool {
        self.create_at_startup || self.frequency == Frequency::Startup
    }

    /// Daily, weekly and monthly schedules happen at `TimeOfDay`.
    pub fn has_time_of_day(&self) -> bool {
        matches!(self.frequency, Frequency::Daily | Frequency::Weekly | Frequency::Monthly)
    }
}

struct Reader<'a> {
    values: &'a Values,
    warnings: Vec<String>,
}

impl Reader<'_> {
    fn warn(&mut self, text: String) {
        self.warnings.push(text);
    }

    fn number(&mut self, setting: Number) -> u32 {
        let Number { name, min, max, default } = setting;
        let (shown, number) = match self.values.get(name) {
            None => return default,
            Some(Raw::Number(n)) => (n.to_string(), u32::try_from(*n).ok()),
            // A Settings Catalog or script deployment may write numbers as text.
            Some(Raw::Text(text)) => (text.clone(), text.trim().parse().ok()),
            Some(Raw::Other) => ("?".to_owned(), None),
        };
        match number {
            Some(n) if (min..=max).contains(&n) => n,
            _ => {
                self.warn(format!("{name}=\"{shown}\" is outside {min}-{max}; using {default}."));
                default
            }
        }
    }

    fn switch(&mut self, setting: Number) -> bool {
        self.number(setting) == 1
    }

    fn text(&mut self, setting: Text) -> String {
        let text = match self.values.get(setting.name) {
            None => return setting.default.to_owned(),
            Some(Raw::Text(text)) => text.trim().to_owned(),
            Some(Raw::Number(n)) => n.to_string(),
            Some(Raw::Other) => {
                self.warn(format!("{} is not text; using the default.", setting.name));
                String::new()
            }
        };
        if text.is_empty() { setting.default.to_owned() } else { text }
    }

    fn format(&mut self, setting: Text) -> String {
        let text = self.text(setting);
        let sample = dotnet::format(&text, Civil::new(2026, 12, 24, 14, 30, 0), 0);
        if sample.is_ok_and(|s| !s.trim().is_empty()) {
            text
        } else {
            self.warn(format!("{}=\"{text}\" is not a valid format; using {}.", setting.name, setting.default));
            setting.default.to_owned()
        }
    }
}

/// `H:mm`, `HH:mm`, `H:mm:ss`, `HH:mm:ss` or `HHmm`, as seconds since midnight.
pub fn parse_time_of_day(text: &str) -> Option<u32> {
    fn field(text: &str, min_length: usize, below: u32) -> Option<u32> {
        let ok = (min_length..=2).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_digit());
        text.parse().ok().filter(|n| ok && *n < below)
    }
    let text = text.trim();
    let parts: Vec<&str> = text.split(':').collect();
    let (hour, minute, second) = match parts[..] {
        [hour, minute] => (field(hour, 1, 24)?, field(minute, 2, 60)?, 0),
        [hour, minute, second] => (field(hour, 1, 24)?, field(minute, 2, 60)?, field(second, 2, 60)?),
        [all] if all.len() == 4 && all.is_ascii() => (field(&all[..2], 2, 24)?, field(&all[2..], 2, 60)?, 0),
        _ => return None,
    };
    Some(hour * 3600 + minute * 60 + second)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn values(items: &[(&str, Raw)]) -> Values {
        let mut values = Values::default();
        for (name, value) in items {
            values.set(name, value.clone());
        }
        values
    }

    fn text(value: &str) -> Raw {
        Raw::Text(value.to_owned())
    }

    #[test]
    fn defaults() {
        let policy = Policy::default();
        assert!(!policy.enabled);
        assert_eq!(policy.name_template, "Intune - {DATE} {TIME}");
        assert_eq!((policy.date_format.as_str(), policy.time_format.as_str()), ("yyyy-MM-dd", "HH:mm"));
        assert_eq!((policy.restore_point_type, policy.frequency, policy.interval_hours), (12, Frequency::Daily, 24));
        assert_eq!((policy.time_of_day, policy.day_of_week, policy.day_of_month), (43_200, 1, 1));
        assert_eq!((policy.random_delay_minutes, policy.min_free_space_gb, policy.max_age_days), (0, 0, 0));
        assert_eq!((policy.max_storage_percent, policy.max_restore_points, policy.skip_if_recent_minutes), (0, 0, 0));
        assert!(!policy.create_at_startup && !policy.ensure_system_protection && !policy.skip_on_battery);
        assert!(policy.on_demand_id.is_none() && !policy.verbose_log && policy.warnings.is_empty());
    }

    #[test]
    fn valid_values_are_used() {
        let policy = Policy::read(&values(&[
            ("enabled", Raw::Number(1)), // registry names ignore case
            ("NameTemplate", text("  Backup {DATE}  ")),
            ("DateFormat", text("dd/MM/yyyy")),
            ("TimeFormat", text("HH'h'mm")),
            ("RestorePointType", Raw::Number(0)),
            ("Frequency", Raw::Number(3)),
            ("TimeOfDay", text("7:05")),
            ("DayOfWeek", Raw::Number(5)),
            ("RandomDelayMinutes", Raw::Number(120)),
            ("MaxAgeDays", text(" 30 ")),
            ("OnDemandId", text("CHG-1042")),
        ]));
        assert!(policy.enabled);
        assert_eq!(policy.name_template, "Backup {DATE}");
        assert_eq!((policy.date_format.as_str(), policy.time_format.as_str()), ("dd/MM/yyyy", "HH'h'mm"));
        assert_eq!((policy.restore_point_type, policy.frequency), (0, Frequency::Weekly));
        assert_eq!((policy.time_of_day, policy.day_of_week), (7 * 3600 + 300, 5));
        assert_eq!((policy.random_delay_minutes, policy.max_age_days), (120, 30));
        assert_eq!(policy.on_demand_id.as_deref(), Some("CHG-1042"));
        assert_eq!(policy.warnings, Vec::<String>::new());
        assert_eq!(policy.describe_schedule(), "every Friday at 07:05, spread over 120 minutes");
    }

    #[test]
    fn invalid_values_fall_back_with_a_warning() {
        let policy = Policy::read(&values(&[
            ("Frequency", Raw::Number(9)),
            ("IntervalHours", Raw::Number(0)),
            ("DayOfMonth", text("abc")),
            ("MaxRestorePoints", Raw::Number(0xFFFF_FFFF)),
            ("SkipIfRecentMinutes", Raw::Number(u64::MAX)),
            ("RestorePointType", Raw::Number(7)),
            ("TimeOfDay", text("25:00")),
            ("DateFormat", text("'open")),
            ("TimeFormat", text("''")),
            ("NameTemplate", Raw::Other),
            ("MinFreeSpaceGB", Raw::Other),
            ("OnDemandId", text(&"x".repeat(65))),
        ]));
        let clean = Policy { warnings: policy.warnings.clone(), ..Policy::default() };
        assert_eq!(policy, clean);
        assert_eq!(policy.warnings.len(), 12, "{:#?}", policy.warnings);
        assert!(policy.warnings.contains(&"Frequency=\"9\" is outside 1-5; using 2.".to_owned()));
        assert!(policy.warnings.contains(&"TimeOfDay=\"25:00\" is not HH:mm; using 12:00.".to_owned()));
    }

    #[test]
    fn blank_text_means_default() {
        let policy =
            Policy::read(&values(&[("NameTemplate", text("  ")), ("TimeOfDay", text("")), ("OnDemandId", text(" "))]));
        assert_eq!(policy, Policy::default());
    }

    #[test]
    fn time_of_day_formats() {
        for (input, expected) in [
            ("12:00", Some(43_200)),
            ("7:05", Some(25_500)),
            ("07:05:30", Some(25_530)),
            ("0705", Some(25_500)),
            ("23:59:59", Some(86_399)),
            ("24:00", None),
            ("7:5", None),
            ("705", None),
            ("12", None),
            ("12:00 PM", None),
            ("-1:00", None),
            ("+1:00", None),
            ("12:00:00:00", None),
            ("\u{ff11}\u{ff12}:00", None),
        ] {
            assert_eq!(parse_time_of_day(input), expected, "{input}");
        }
    }

    #[test]
    fn fingerprint_follows_the_values() {
        let a = values(&[("Enabled", Raw::Number(1)), ("Frequency", Raw::Number(2))]);
        let same = values(&[("frequency", Raw::Number(2)), ("ENABLED", Raw::Number(1))]);
        let other = values(&[("Enabled", Raw::Number(1)), ("Frequency", Raw::Number(3))]);
        assert_eq!(a.fingerprint(), same.fingerprint());
        assert_ne!(a.fingerprint(), other.fingerprint());
        assert_ne!(a.fingerprint(), Values::default().fingerprint());
    }
}
