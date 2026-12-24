//! When a restore point is due.

use crate::clock::{Civil, Utc, Zone, days_in_month};
use crate::policy::{Frequency, Policy};
use std::fmt;

/// The task runs every 15 minutes, a few seconds early or late. Without this margin "every 24 hours" would slip.
const INTERVAL_TOLERANCE_MINUTES: i64 = 5;

/// A last run further in the future than this means that the clock was moved back.
const CLOCK_TOLERANCE_MINUTES: i64 = 5;

/// Why a restore point is due.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reason {
    /// No restore point was ever created by this policy on the device.
    FirstRun,
    Interval,
    Startup,
    Schedule,
    /// The administrator asked for one with this identifier.
    OnDemand(String),
    /// `RestorePointManager create`.
    Manual,
}

impl fmt::Display for Reason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::FirstRun => f.write_str("first run"),
            Self::Interval => f.write_str("interval elapsed"),
            Self::Startup => f.write_str("device started"),
            Self::Schedule => f.write_str("scheduled time"),
            Self::OnDemand(id) => write!(f, "on demand, {id}"),
            Self::Manual => f.write_str("requested on this device"),
        }
    }
}

/// Everything the decision depends on besides the policy.
#[derive(Clone, Copy)]
pub struct Situation<'a> {
    pub now: Utc,
    pub zone: &'a dyn Zone,
    /// Last time the schedule was satisfied: a restore point was created, or one was recent enough.
    pub last_satisfied: Option<Utc>,
    /// When Windows started (a Fast Startup counts too).
    pub session_start: Option<Utc>,
    /// Minutes this device waits after the scheduled time.
    pub delay_minutes: u32,
}

impl Situation<'_> {
    /// The last run, unless it is in the future: a clock moved back must not stop the schedule.
    fn last(&self) -> Option<Utc> {
        self.last_satisfied.filter(|last| *last <= self.now.add_minutes(CLOCK_TOLERANCE_MINUTES))
    }
}

/// The fixed delay of a device, from 0 to `max_minutes`. It is random across devices and constant on each one.
pub fn device_delay(device_id: &str, max_minutes: u32) -> u32 {
    (crate::hash(&device_id.to_ascii_lowercase()) % (u64::from(max_minutes) + 1)) as u32
}

pub fn due(policy: &Policy, at: &Situation<'_>) -> Option<Reason> {
    let Some(last) = at.last() else { return Some(Reason::FirstRun) };
    if policy.watches_startup() && at.session_start.is_some_and(|start| last < start && start <= at.now) {
        return Some(Reason::Startup);
    }
    if policy.frequency == Frequency::Interval {
        let wait = i64::from(policy.interval_hours) * 60 - INTERVAL_TOLERANCE_MINUTES;
        return (at.now >= last.add_minutes(wait)).then_some(Reason::Interval);
    }
    // Compared in local time, so the hour repeated when daylight saving time ends does not count twice.
    let reference = at.zone.to_local(at.now.add_minutes(-i64::from(at.delay_minutes)));
    let slot = last_slot(policy, reference)?;
    (at.zone.to_local(last) < slot).then_some(Reason::Schedule)
}

/// When the next restore point is due. `None` when it depends only on the next startup.
pub fn next_due(policy: &Policy, at: &Situation<'_>) -> Option<Utc> {
    if due(policy, at).is_some() {
        return Some(at.now);
    }
    if policy.frequency == Frequency::Interval {
        return Some(at.last()?.add_minutes(i64::from(policy.interval_hours) * 60));
    }
    let delay = i64::from(at.delay_minutes);
    let slot = next_slot(policy, at.zone.to_local(at.now.add_minutes(-delay)))?;
    Some(at.zone.to_utc(slot).add_minutes(delay))
}

/// The most recent scheduled time at or before `now`.
fn last_slot(policy: &Policy, now: Civil) -> Option<Civil> {
    let today = now.at_time(policy.time_of_day);
    Some(match policy.frequency {
        Frequency::Daily if today > now => today.add_days(-1),
        Frequency::Daily => today,
        Frequency::Weekly => {
            let slot = today.add_days(-i64::from((now.weekday() + 7 - policy.day_of_week) % 7));
            if slot > now { slot.add_days(-7) } else { slot }
        }
        Frequency::Monthly => {
            let slot = month_slot(policy, now.year, now.month);
            if slot > now { previous_month(policy, now) } else { slot }
        }
        Frequency::Interval | Frequency::Startup => return None,
    })
}

/// The first scheduled time after `now`.
fn next_slot(policy: &Policy, now: Civil) -> Option<Civil> {
    let last = last_slot(policy, now)?;
    Some(match policy.frequency {
        Frequency::Daily => last.add_days(1),
        Frequency::Weekly => last.add_days(7),
        _ if last.month == 12 => month_slot(policy, last.year + 1, 1),
        _ => month_slot(policy, last.year, last.month + 1),
    })
}

/// The scheduled day of a month; day 31 means the last day in shorter months.
fn month_slot(policy: &Policy, year: i32, month: u32) -> Civil {
    let day = policy.day_of_month.min(days_in_month(year, month));
    Civil::new(year, month, day, 0, 0, 0).at_time(policy.time_of_day)
}

fn previous_month(policy: &Policy, now: Civil) -> Civil {
    if now.month == 1 { month_slot(policy, now.year - 1, 12) } else { month_slot(policy, now.year, now.month - 1) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clock::FixedZone;

    const ZONE: FixedZone = FixedZone(-180);

    /// Brazil until 2019: summer time ended at 24:00, when 23:00-24:00 happened twice.
    struct Dst {
        /// UTC instant of the change, and offsets before and after it.
        change: Utc,
        before: i64,
        after: i64,
    }

    impl Zone for Dst {
        fn to_local(&self, utc: Utc) -> Civil {
            FixedZone(if utc < self.change { self.before } else { self.after }).to_local(utc)
        }
        fn to_utc(&self, local: Civil) -> Utc {
            let first = FixedZone(self.before).to_utc(local);
            if first < self.change { first } else { FixedZone(self.after).to_utc(local) }
        }
    }

    fn local(text: &str) -> Utc {
        crate::clock::parse_iso(text, &ZONE).unwrap_or_else(|| panic!("{text}"))
    }

    fn situation(now: &str, last: Option<&str>) -> Situation<'static> {
        Situation {
            now: local(now),
            zone: &ZONE,
            last_satisfied: last.map(local),
            session_start: Some(local("2026-01-01T00:00:00")),
            delay_minutes: 0,
        }
    }

    fn policy(frequency: Frequency) -> Policy {
        Policy { frequency, ..Policy::default() }
    }

    #[test]
    fn first_run_is_always_due() {
        for frequency in [Frequency::Interval, Frequency::Daily, Frequency::Startup] {
            assert_eq!(due(&policy(frequency), &situation("2026-12-12T03:00:00", None)), Some(Reason::FirstRun));
        }
    }

    #[test]
    fn interval_with_tolerance() {
        let policy = Policy { interval_hours: 6, ..policy(Frequency::Interval) };
        for (now, expected) in [
            ("2026-12-12T17:54:59", None),
            ("2026-12-12T17:55:00", Some(Reason::Interval)),
            ("2026-12-14T00:00:00", Some(Reason::Interval)),
        ] {
            assert_eq!(due(&policy, &situation(now, Some("2026-12-12T12:00:00"))), expected, "{now}");
        }
        let at = situation("2026-12-12T13:00:00", Some("2026-12-12T12:00:00"));
        assert_eq!(next_due(&policy, &at), Some(local("2026-12-12T18:00:00")));
    }

    #[test]
    fn daily() {
        let policy = policy(Frequency::Daily);
        for (now, last, expected) in [
            ("2026-12-12T11:59:59", "2026-12-11T12:00:03", None),
            ("2026-12-12T12:00:00", "2026-12-11T12:00:03", Some(Reason::Schedule)),
            ("2026-12-12T12:15:00", "2026-12-12T12:00:03", None),
            // Off at noon: created as soon as the device is back, and only once.
            ("2026-12-13T08:00:00", "2026-12-11T12:00:03", Some(Reason::Schedule)),
            ("2026-12-13T08:15:00", "2026-12-13T08:00:03", None),
            ("2026-12-13T12:00:00", "2026-12-13T08:00:03", Some(Reason::Schedule)),
        ] {
            assert_eq!(due(&policy, &situation(now, Some(last))), expected, "{now} after {last}");
        }
        let at = situation("2026-12-31T12:15:00", Some("2026-12-31T12:00:03"));
        assert_eq!(next_due(&policy, &at), Some(local("2027-01-01T12:00:00")));
        let at = situation("2026-12-12T11:00:00", Some("2026-12-11T12:00:03"));
        assert_eq!(next_due(&policy, &at), Some(local("2026-12-12T12:00:00")));
    }

    #[test]
    fn weekly() {
        // 2026-12-14 is a Monday.
        let policy = Policy { day_of_week: 1, ..policy(Frequency::Weekly) };
        for (now, last, expected) in [
            ("2026-12-14T11:59:00", "2026-12-07T12:00:03", None),
            ("2026-12-14T12:00:00", "2026-12-07T12:00:03", Some(Reason::Schedule)),
            ("2026-12-20T23:00:00", "2026-12-14T12:00:03", None),
            ("2026-12-20T23:00:00", "2026-12-07T12:00:03", Some(Reason::Schedule)),
        ] {
            assert_eq!(due(&policy, &situation(now, Some(last))), expected, "{now} after {last}");
        }
        let at = situation("2026-12-14T12:15:00", Some("2026-12-14T12:00:03"));
        assert_eq!(next_due(&policy, &at), Some(local("2026-12-21T12:00:00")));
    }

    #[test]
    fn every_day_of_the_week_is_found() {
        for day_of_week in 0..7 {
            let policy = Policy { day_of_week, ..policy(Frequency::Weekly) };
            for day in 1..=28 {
                let now = Civil::new(2026, 2, day, 11, 0, 0);
                let (last, next) = (last_slot(&policy, now).unwrap(), next_slot(&policy, now).unwrap());
                assert_eq!((last.weekday(), next.weekday()), (day_of_week, day_of_week));
                assert!(last <= now && next > now && next == last.add_days(7));
            }
        }
    }

    #[test]
    fn monthly_uses_the_last_day_of_short_months() {
        let policy = Policy { day_of_month: 31, ..policy(Frequency::Monthly) };
        for (now, last, next) in [
            ("2026-02-28T11:00:00", "2026-01-31T12:00:00", "2026-02-28T12:00:00"),
            ("2026-02-28T12:00:00", "2026-02-28T12:00:00", "2026-03-31T12:00:00"),
            ("2024-02-29T13:00:00", "2024-02-29T12:00:00", "2024-03-31T12:00:00"),
            ("2027-01-10T00:00:00", "2026-12-31T12:00:00", "2027-01-31T12:00:00"),
            ("2026-12-31T12:00:00", "2026-12-31T12:00:00", "2027-01-31T12:00:00"),
        ] {
            let now = ZONE.to_local(local(now));
            assert_eq!(last_slot(&policy, now), Some(ZONE.to_local(local(last))), "{now}");
            assert_eq!(next_slot(&policy, now), Some(ZONE.to_local(local(next))), "{now}");
        }
    }

    #[test]
    fn startup() {
        let startup = policy(Frequency::Startup);
        let daily = Policy { create_at_startup: true, ..policy(Frequency::Daily) };
        for (last, start, expected) in [
            ("2026-12-12T08:00:00", "2026-12-12T09:00:00", Some(Reason::Startup)),
            ("2026-12-12T09:05:00", "2026-12-12T09:00:00", None),
            ("2026-12-11T12:05:00", "2026-12-11T09:00:00", None),
        ] {
            let at = Situation { session_start: Some(local(start)), ..situation("2026-12-12T09:06:00", Some(last)) };
            assert_eq!(due(&startup, &at), expected, "{last} {start}");
            assert_eq!(due(&daily, &at), expected, "{last} {start}");
        }
        let at = situation("2026-12-12T09:06:00", Some("2026-12-12T08:00:00"));
        assert_eq!(due(&startup, &Situation { session_start: None, ..at }), None);
        assert_eq!(next_due(&startup, &at), None);
        // A start time in the future is a wrong clock, not a new start.
        let at = Situation { session_start: Some(local("2026-12-13T00:00:00")), ..at };
        assert_eq!(due(&startup, &at), None);
    }

    #[test]
    fn clock_moved_back_does_not_block() {
        let policy = policy(Frequency::Daily);
        let at = situation("2026-12-12T13:00:00", Some("2027-12-12T12:00:00"));
        assert_eq!(due(&policy, &at), Some(Reason::FirstRun));
        let at = situation("2026-12-12T13:00:00", Some("2026-12-12T13:04:00"));
        assert_eq!(due(&policy, &at), None);
    }

    #[test]
    fn device_delay_moves_the_slot() {
        let policy = policy(Frequency::Daily);
        let at = |now, last| Situation { delay_minutes: 37, ..situation(now, Some(last)) };
        assert_eq!(due(&policy, &at("2026-12-12T12:36:59", "2026-12-11T12:37:02")), None);
        assert_eq!(due(&policy, &at("2026-12-12T12:37:00", "2026-12-11T12:37:02")), Some(Reason::Schedule));
        assert_eq!(due(&policy, &at("2026-12-12T12:52:00", "2026-12-12T12:37:02")), None);
        assert_eq!(
            next_due(&policy, &at("2026-12-12T12:10:00", "2026-12-11T12:37:02")),
            Some(local("2026-12-12T12:37:00"))
        );
        // Past midnight: scheduled 20:00 plus 12 hours.
        let evening = Policy { time_of_day: 20 * 3600, ..policy.clone() };
        let at = |now, last| Situation { delay_minutes: 720, ..situation(now, Some(last)) };
        assert_eq!(due(&evening, &at("2026-12-12T07:59:00", "2026-12-11T08:00:03")), None);
        assert_eq!(due(&evening, &at("2026-12-12T08:00:00", "2026-12-11T08:00:03")), Some(Reason::Schedule));
        assert_eq!(due(&evening, &at("2026-12-12T21:00:00", "2026-12-12T08:00:03")), None);
    }

    #[test]
    fn device_delay_is_constant_and_spread() {
        assert_eq!(device_delay("ABC", 0), 0);
        assert_eq!(device_delay("9f0c-ABC", 720), device_delay("9F0C-abc", 720));
        let mut buckets = [0u32; 12];
        for i in 0..12_000 {
            let id = format!("4c4c4544-0042-3510-8051-{i:012x}");
            let delay = device_delay(&id, 119);
            assert!(delay <= 119);
            buckets[delay as usize / 10] += 1;
        }
        assert!(buckets.iter().all(|n| (850..1150).contains(n)), "{buckets:?}");
    }

    #[test]
    fn repeated_hour_counts_once() {
        // 2019-02-17 00:00 (UTC-2) became 2019-02-16 23:00 (UTC-3).
        let zone = Dst { change: Utc(Civil::new(2019, 2, 17, 2, 0, 0).as_ticks()), before: -120, after: -180 };
        let policy = Policy { time_of_day: 23 * 3600 + 1800, ..policy(Frequency::Daily) };
        let utc = |h, m| Utc(Civil::new(2019, 2, 17, h, m, 0).as_ticks());
        let at = |now, last| Situation {
            now,
            zone: &zone,
            last_satisfied: Some(last),
            session_start: None,
            delay_minutes: 0,
        };
        let yesterday = Utc(Civil::new(2019, 2, 16, 1, 30, 3).as_ticks());
        assert_eq!(due(&policy, &at(utc(1, 29), yesterday)), None);
        assert_eq!(due(&policy, &at(utc(1, 30), yesterday)), Some(Reason::Schedule)); // first 23:30
        assert_eq!(due(&policy, &at(utc(2, 30), utc(1, 30))), None); // second 23:30
        assert_eq!(due(&policy, &at(utc(2, 45), utc(1, 30))), None);
    }

    #[test]
    fn skipped_hour_is_not_lost() {
        // 2018-11-04 00:00 (UTC-3) became 01:00 (UTC-2): 00:30 did not exist.
        let zone = Dst { change: Utc(Civil::new(2018, 11, 4, 3, 0, 0).as_ticks()), before: -180, after: -120 };
        let policy = Policy { time_of_day: 1800, ..policy(Frequency::Daily) };
        let at = |now| Situation {
            now,
            zone: &zone,
            last_satisfied: Some(Utc(Civil::new(2018, 11, 3, 3, 30, 3).as_ticks())),
            session_start: None,
            delay_minutes: 0,
        };
        assert_eq!(due(&policy, &at(Utc(Civil::new(2018, 11, 4, 2, 59, 0).as_ticks()))), None);
        assert_eq!(due(&policy, &at(Utc(Civil::new(2018, 11, 4, 3, 0, 0).as_ticks()))), Some(Reason::Schedule));
    }

    /// Runs the engine's decision every 15 minutes for a year, like the scheduled task does.
    #[test]
    fn a_year_of_checks_creates_exactly_what_is_scheduled() {
        for (policy, expected) in [
            (policy(Frequency::Daily), 366),
            (policy(Frequency::Weekly), 53),
            (policy(Frequency::Monthly), 13),
            (Policy { interval_hours: 1, ..policy(Frequency::Interval) }, 365 * 24),
            (Policy { interval_hours: 24, ..policy(Frequency::Interval) }, 365),
            (Policy { interval_hours: 7, ..policy(Frequency::Interval) }, 365 * 24 / 7 + 1),
        ] {
            for delay_minutes in [0, 37] {
                let start = local("2026-01-01T00:00:00");
                let (mut last, mut created) = (None, 0);
                for check in 0..365 * 96 {
                    // Each check starts up to four seconds late.
                    let now = Utc(start.0 + check * 15 * crate::clock::TICKS_PER_MINUTE + (check % 5) * 10_000_000);
                    let at = Situation { now, zone: &ZONE, last_satisfied: last, session_start: None, delay_minutes };
                    if due(&policy, &at).is_some() {
                        created += 1;
                        last = Some(now);
                    }
                }
                assert_eq!(created, expected, "{:?} +{delay_minutes}", policy.describe_schedule());
            }
        }
    }
}
