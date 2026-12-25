//! Time without dependencies: UTC instants as FILETIME ticks (100 ns since 1601) and civil (calendar) date-times.

use std::fmt;

pub const TICKS_PER_SECOND: i64 = 10_000_000;
pub const TICKS_PER_MINUTE: i64 = 60 * TICKS_PER_SECOND;
pub const TICKS_PER_DAY: i64 = 24 * 60 * TICKS_PER_MINUTE;

/// Days between 1601-01-01 (FILETIME epoch) and 1970-01-01 (epoch of the calendar algorithms below).
const DAYS_1601_TO_1970: i64 = 134_774;

/// An instant in UTC, in 100 ns ticks since 1601-01-01 (the FILETIME scale).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Utc(pub i64);

impl Utc {
    /// Whether this moment has come. A clock that was wrong leaves times in the future; a few minutes are normal.
    pub fn has_come(self, now: Self) -> bool {
        self <= now.add_minutes(5)
    }

    pub fn add_minutes(self, minutes: i64) -> Self {
        Self(self.0.saturating_add(minutes.saturating_mul(TICKS_PER_MINUTE)))
    }

    /// Whole minutes from `earlier` to `self` (negative when `self` is before `earlier`), rounded down.
    pub fn minutes_since(self, earlier: Self) -> i64 {
        (self.0 - earlier.0).div_euclid(TICKS_PER_MINUTE)
    }
}

/// A calendar date and time with no time zone attached.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Civil {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
    /// 100 ns ticks within the second (0..10_000_000).
    pub fraction: u32,
}

impl Civil {
    pub const fn new(year: i32, month: u32, day: u32, hour: u32, minute: u32, second: u32) -> Self {
        Self { year, month, day, hour, minute, second, fraction: 0 }
    }

    /// Ticks since 1601 as if this date-time were UTC.
    pub fn as_ticks(self) -> i64 {
        let days = days_from_civil(self.year, self.month, self.day) + DAYS_1601_TO_1970;
        let seconds = i64::from(self.hour) * 3600 + i64::from(self.minute) * 60 + i64::from(self.second);
        days * TICKS_PER_DAY + seconds * TICKS_PER_SECOND + i64::from(self.fraction)
    }

    pub fn from_ticks(ticks: i64) -> Self {
        let days = ticks.div_euclid(TICKS_PER_DAY);
        let rest = ticks.rem_euclid(TICKS_PER_DAY);
        let (year, month, day) = civil_from_days(days - DAYS_1601_TO_1970);
        let seconds = rest / TICKS_PER_SECOND;
        Self {
            year,
            month,
            day,
            hour: (seconds / 3600) as u32,
            minute: (seconds / 60 % 60) as u32,
            second: (seconds % 60) as u32,
            fraction: (rest % TICKS_PER_SECOND) as u32,
        }
    }

    /// Day of the week, 0 = Sunday.
    pub fn weekday(self) -> u32 {
        // 1601-01-01 was a Monday.
        (self.as_ticks().div_euclid(TICKS_PER_DAY) + 1).rem_euclid(7) as u32
    }

    pub fn add_days(self, days: i64) -> Self {
        Self::from_ticks(self.as_ticks() + days * TICKS_PER_DAY)
    }

    /// The same date at another time of day, given in seconds since midnight.
    pub fn at_time(self, seconds: u32) -> Self {
        Self { hour: seconds / 3600, minute: seconds / 60 % 60, second: seconds % 60, fraction: 0, ..self }
    }
}

impl fmt::Display for Civil {
    /// `2026-12-24 12:00:03`
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
            self.year, self.month, self.day, self.hour, self.minute, self.second
        )
    }
}

pub fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

pub fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => 31,
    }
}

/// Days since 1970-01-01 (proleptic Gregorian calendar, Howard Hinnant's algorithm).
fn days_from_civil(year: i32, month: u32, day: u32) -> i64 {
    let (y, m, d) = (i64::from(year), i64::from(month), i64::from(day));
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let year_of_era = y - era * 400;
    let day_of_year = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

fn civil_from_days(days: i64) -> (i32, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z - era * 146_097;
    let year_of_era = (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let mp = (5 * day_of_year + 2) / 153;
    let day = (day_of_year - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year as i32, month, day)
}

/// The time zone of the device.
pub trait Zone {
    fn to_local(&self, utc: Utc) -> Civil;
    fn to_utc(&self, local: Civil) -> Utc;

    /// Offset from UTC in minutes at `utc` (Brasilia: -180).
    fn offset_minutes(&self, utc: Utc) -> i64 {
        (self.to_local(utc).as_ticks() - utc.0) / TICKS_PER_MINUTE
    }
}

/// A zone with a constant offset, for tests and for text that carries its own offset.
#[derive(Clone, Copy, Debug)]
pub struct FixedZone(pub i64);

impl Zone for FixedZone {
    fn to_local(&self, utc: Utc) -> Civil {
        Civil::from_ticks(utc.0 + self.0 * TICKS_PER_MINUTE)
    }

    fn to_utc(&self, local: Civil) -> Utc {
        Utc(local.as_ticks() - self.0 * TICKS_PER_MINUTE)
    }
}

/// A zone in which daylight saving time begins or ends.
#[cfg(test)]
pub struct Dst {
    /// UTC instant of the change, and offsets before and after it.
    pub change: Utc,
    pub before: i64,
    pub after: i64,
}

#[cfg(test)]
impl Zone for Dst {
    fn to_local(&self, utc: Utc) -> Civil {
        FixedZone(if utc < self.change { self.before } else { self.after }).to_local(utc)
    }

    fn to_utc(&self, local: Civil) -> Utc {
        let first = FixedZone(self.before).to_utc(local);
        if first < self.change { first } else { FixedZone(self.after).to_utc(local) }
    }
}

/// `+hh:mm` / `-hh:mm`
pub fn format_offset(minutes: i64) -> String {
    let sign = if minutes < 0 { '-' } else { '+' };
    format!("{sign}{:02}:{:02}", minutes.abs() / 60, minutes.abs() % 60)
}

/// ISO 8601 local time with offset, the format used in the state key since version 1.0:
/// `2026-12-12T10:07:31.4521877-03:00`.
pub fn format_iso(utc: Utc, zone: &dyn Zone) -> String {
    let c = zone.to_local(utc);
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}.{:07}{}",
        c.year,
        c.month,
        c.day,
        c.hour,
        c.minute,
        c.second,
        c.fraction,
        format_offset(zone.offset_minutes(utc))
    )
}

/// Parses `yyyy-MM-ddTHH:mm:ss[.fffffff][Z|+hh:mm|-hh:mm]`. Without an offset the text is local time.
pub fn parse_iso(text: &str, zone: &dyn Zone) -> Option<Utc> {
    let text = text.trim();
    let b = text.as_bytes();
    if !text.is_ascii() || b.len() < 19 || b[4] != b'-' || b[7] != b'-' || b[13] != b':' || b[16] != b':' {
        return None;
    }
    if b[10] != b'T' && b[10] != b' ' {
        return None;
    }
    let mut civil = Civil::new(
        digits(&b[0..4])? as i32,
        digits(&b[5..7])?,
        digits(&b[8..10])?,
        digits(&b[11..13])?,
        digits(&b[14..16])?,
        digits(&b[17..19])?,
    );
    let mut rest = &text[19..];
    if let Some(after_dot) = rest.strip_prefix('.') {
        let len = after_dot.bytes().take_while(u8::is_ascii_digit).count();
        if len == 0 || len > 9 {
            return None;
        }
        let kept = &after_dot.as_bytes()[..len.min(7)];
        civil.fraction = digits(kept)? * 10u32.pow(7 - kept.len() as u32);
        rest = &after_dot[len..];
    }
    validate(civil)?;
    match rest {
        "" => Some(zone.to_utc(civil)),
        "Z" | "z" => Some(Utc(civil.as_ticks())),
        _ => {
            let r = rest.as_bytes();
            if r.len() != 6 || r[3] != b':' {
                return None;
            }
            let minutes = i64::from(digits(&r[1..3])? * 60 + digits(&r[4..6])?);
            match r[0] {
                b'+' => Some(FixedZone(minutes).to_utc(civil)),
                b'-' => Some(FixedZone(-minutes).to_utc(civil)),
                _ => None,
            }
        }
    }
}

/// Parses a WMI (DMTF) date-time: `yyyyMMddHHmmss.ffffff+UUU`, where UUU is the offset from UTC in minutes.
pub fn parse_wmi(text: &str) -> Option<Utc> {
    let b = text.as_bytes();
    if !text.is_ascii() || b.len() != 25 || b[14] != b'.' {
        return None;
    }
    let mut civil = Civil::new(
        digits(&b[0..4])? as i32,
        digits(&b[4..6])?,
        digits(&b[6..8])?,
        digits(&b[8..10])?,
        digits(&b[10..12])?,
        digits(&b[12..14])?,
    );
    civil.fraction = digits(&b[15..21])? * 10;
    validate(civil)?;
    let offset = i64::from(digits(&b[22..25])?);
    match b[21] {
        b'+' => Some(FixedZone(offset).to_utc(civil)),
        b'-' => Some(FixedZone(-offset).to_utc(civil)),
        _ => None,
    }
}

fn digits(bytes: &[u8]) -> Option<u32> {
    bytes.iter().try_fold(0u32, |acc, b| {
        if b.is_ascii_digit() { acc.checked_mul(10)?.checked_add(u32::from(b - b'0')) } else { None }
    })
}

fn validate(c: Civil) -> Option<()> {
    let ok = (1601..=9999).contains(&c.year)
        && (1..=12).contains(&c.month)
        && (1..=days_in_month(c.year, c.month)).contains(&c.day)
        && c.hour < 24
        && c.minute < 60
        && c.second < 60;
    ok.then_some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const BRASILIA: FixedZone = FixedZone(-180);

    #[test]
    fn civil_round_trip_every_day_of_eight_centuries() {
        let start = Civil::new(1601, 1, 1, 0, 0, 0).as_ticks();
        assert_eq!(start, 0);
        let mut previous = Civil::from_ticks(-TICKS_PER_DAY);
        for day in 0..300_000 {
            let c = Civil::from_ticks(day * TICKS_PER_DAY);
            assert_eq!(c.as_ticks(), day * TICKS_PER_DAY);
            assert!(c > previous);
            assert!(c.day <= days_in_month(c.year, c.month));
            previous = c;
        }
    }

    #[test]
    fn weekdays() {
        assert_eq!(Civil::new(2026, 12, 24, 0, 0, 0).weekday(), 4); // Thursday
        assert_eq!(Civil::new(2026, 12, 27, 23, 59, 59).weekday(), 0); // Sunday
        assert_eq!(Civil::new(2024, 2, 29, 12, 0, 0).weekday(), 4);
    }

    #[test]
    fn known_filetime() {
        // 1970-01-01 is 116444736000000000 in FILETIME ticks.
        assert_eq!(Civil::new(1970, 1, 1, 0, 0, 0).as_ticks(), 116_444_736_000_000_000);
    }

    #[test]
    fn iso_round_trip_with_offset() {
        let text = "2026-12-12T10:07:31.4521877-03:00";
        let utc = parse_iso(text, &FixedZone(0)).unwrap();
        assert_eq!(format_iso(utc, &BRASILIA), text);
        assert_eq!(format_iso(utc, &FixedZone(0)), "2026-12-12T13:07:31.4521877+00:00");
        assert_eq!(format_iso(utc, &FixedZone(330)), "2026-12-12T18:37:31.4521877+05:30");
    }

    #[test]
    fn iso_variants() {
        let z = parse_iso("2026-12-12T13:07:31Z", &BRASILIA).unwrap();
        assert_eq!(parse_iso("2026-12-12T10:07:31", &BRASILIA), Some(z));
        assert_eq!(parse_iso(" 2026-12-12 10:07:31.0 ", &BRASILIA), Some(z));
        for bad in [
            "",
            "garbage",
            "2026-13-01T00:00:00",
            "2026-02-30T00:00:00",
            "2026-12-12T25:00:00Z",
            "2026-12-12T10:07:31+3",
        ] {
            assert_eq!(parse_iso(bad, &BRASILIA), None, "{bad}");
        }
    }

    #[test]
    fn wmi_dates() {
        let utc = parse_wmi("20261212133035.452187-000").unwrap();
        assert_eq!(format_iso(utc, &FixedZone(0)), "2026-12-12T13:30:35.4521870+00:00");
        assert_eq!(parse_wmi("20261212103035.452187-180"), Some(utc));
        assert_eq!(parse_wmi("20261212"), None);
        assert_eq!(parse_wmi("20261312133035.452187-000"), None);
    }

    #[test]
    fn minutes_since_rounds_down() {
        let a = Utc(0);
        assert_eq!(Utc(TICKS_PER_MINUTE * 5 - 1).minutes_since(a), 4);
        assert_eq!(a.minutes_since(Utc(1)), -1);
    }
}
