//! Wait longer after each failure, so a device with a problem does not try (and log an error) 96 times a day.

use crate::clock::Utc;

const FIRST_WAIT_MINUTES: i64 = 15;
const LONGEST_WAIT_MINUTES: i64 = 6 * 60;

/// The task may start a little early or late; this keeps a 15-minute wait from becoming 30.
const TOLERANCE_MINUTES: i64 = 2;

/// 15 minutes after the first failure, then 30, 60, 120, 240 and at most 360.
fn wait_minutes(failures: u32) -> i64 {
    match failures {
        0 => 0,
        n => (FIRST_WAIT_MINUTES << (n - 1).min(10)).min(LONGEST_WAIT_MINUTES),
    }
}

/// When the next attempt is allowed, or `None` if it is allowed now. Restarting the device clears the wait, because a
/// restart is often what fixes the problem.
pub fn blocked_until(failures: u32, last_failure: Option<Utc>, session_start: Option<Utc>, now: Utc) -> Option<Utc> {
    let last = last_failure.filter(|last| failures > 0 && *last <= now.add_minutes(TOLERANCE_MINUTES))?;
    if session_start.is_some_and(|start| last < start && start <= now) {
        return None;
    }
    let next = last.add_minutes(wait_minutes(failures));
    (now < next.add_minutes(-TOLERANCE_MINUTES)).then_some(next)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(minutes: i64) -> Utc {
        Utc(0).add_minutes(1_000_000 + minutes)
    }

    #[test]
    fn waits_grow_up_to_six_hours() {
        let waits: Vec<i64> = (0..9).map(wait_minutes).collect();
        assert_eq!(waits, [0, 15, 30, 60, 120, 240, 360, 360, 360]);
        assert_eq!(wait_minutes(u32::MAX), 360);
    }

    #[test]
    fn blocks_until_the_wait_is_over() {
        assert_eq!(blocked_until(0, Some(at(0)), None, at(1)), None);
        assert_eq!(blocked_until(1, None, None, at(1)), None);
        assert_eq!(blocked_until(1, Some(at(0)), None, at(12)), Some(at(15)));
        assert_eq!(blocked_until(1, Some(at(0)), None, at(13)), None);
        assert_eq!(blocked_until(6, Some(at(0)), None, at(300)), Some(at(360)));
        assert_eq!(blocked_until(6, Some(at(0)), None, at(360)), None);
    }

    #[test]
    fn a_restart_or_a_wrong_clock_clears_the_wait() {
        assert_eq!(blocked_until(6, Some(at(0)), Some(at(10)), at(16)), None);
        assert_eq!(blocked_until(6, Some(at(0)), Some(at(-10)), at(16)), Some(at(360)));
        assert_eq!(blocked_until(6, Some(at(500)), None, at(16)), None);
    }

    #[test]
    fn a_broken_device_tries_a_few_times_a_day() {
        let (mut failures, mut last, mut attempts) = (0, None, 0);
        for check in 0..96 {
            let now = at(check * 15);
            if blocked_until(failures, last, None, now).is_none() {
                attempts += 1;
                failures += 1;
                last = Some(now);
            }
        }
        assert_eq!(attempts, 8);
    }
}
