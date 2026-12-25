//! Which restore points are ours, and which of them are no longer needed.

use crate::clock::{FixedZone, TICKS_PER_DAY, TICKS_PER_SECOND, Utc, format_iso, parse_iso};

/// `dwRestorePtType` of the restore point that Windows creates before it goes back to another one.
pub const SYSTEM_RESTORE: u32 = 6;

/// A restore point found in Windows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RestorePoint {
    pub sequence: u32,
    pub description: String,
    pub created: Option<Utc>,
    /// RESTOREPOINTINFO dwRestorePtType.
    pub kind: u32,
}

/// A restore point created by this solution. Windows can reuse sequence numbers (after a system restore, for example),
/// so all three fields must match before anything is deleted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Owned {
    pub sequence: u32,
    pub created: Utc,
    pub description: String,
}

impl Owned {
    /// `None` when Windows did not report a creation time.
    pub fn new(point: &RestorePoint) -> Option<Self> {
        Some(Self { sequence: point.sequence, created: point.created?, description: point.description.clone() })
    }

    pub fn matches(&self, point: &RestorePoint) -> bool {
        self.sequence == point.sequence
            && self.description == point.description
            && point.created.is_some_and(|created| (created.0 - self.created.0).abs() <= TICKS_PER_SECOND)
    }

    /// `42|2026-12-12T13:30:35.4521870+00:00|Intune - 2026-12-12 10:30`
    pub fn encode(&self) -> String {
        format!("{}|{}|{}", self.sequence, format_iso(self.created, &FixedZone(0)), self.description)
    }

    pub fn decode(text: &str) -> Option<Self> {
        let mut parts = text.splitn(3, '|');
        Some(Self {
            sequence: parts.next()?.parse().ok()?,
            created: parse_iso(parts.next()?, &FixedZone(0))?,
            description: parts.next()?.to_owned(),
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    /// More restore points than MaxRestorePoints.
    Count,
    /// Older than MaxAgeDays.
    Age,
}

/// The owned restore points to delete, oldest first. The newest one is never deleted, whatever its age. A date in the
/// future comes from a clock that was wrong, so that restore point counts as the oldest.
pub fn to_remove(owned: &[Owned], max_points: u32, max_age_days: u32, now: Utc) -> Vec<(Owned, Cause)> {
    let mut points = owned.to_vec();
    points.sort_by_key(|point| (point.created.has_come(now), point.created, point.sequence));
    let excess = if max_points == 0 { 0 } else { points.len().saturating_sub(max_points as usize) };
    let newest = points.len().saturating_sub(1);
    let too_old = |point: &Owned| max_age_days > 0 && now.0 - point.created.0 > i64::from(max_age_days) * TICKS_PER_DAY;
    points
        .into_iter()
        .enumerate()
        .filter_map(|(index, point)| {
            if index < excess {
                Some((point, Cause::Count))
            } else if index < newest && too_old(&point) {
                Some((point, Cause::Age))
            } else {
                None
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(n: i64) -> Utc {
        Utc(150_000 * TICKS_PER_DAY + n * TICKS_PER_DAY)
    }

    fn owned(sequence: u32, created: i64) -> Owned {
        Owned { sequence, created: day(created), description: format!("Point {sequence}") }
    }

    fn sequences(items: &[(Owned, Cause)]) -> Vec<(u32, Cause)> {
        items.iter().map(|(point, cause)| (point.sequence, *cause)).collect()
    }

    #[test]
    fn keeps_the_newest() {
        let points = [owned(12, 3), owned(10, 1), owned(13, 4), owned(11, 2)];
        assert_eq!(sequences(&to_remove(&points, 2, 0, day(5))), [(10, Cause::Count), (11, Cause::Count)]);
        assert!(to_remove(&points, 4, 0, day(5)).is_empty());
        assert!(to_remove(&points, 0, 0, day(5)).is_empty());
        assert!(to_remove(&[], 1, 1, day(5)).is_empty());
    }

    #[test]
    fn age_never_removes_the_last_one() {
        let points = [owned(10, 0), owned(11, 10), owned(12, 20)];
        assert_eq!(sequences(&to_remove(&points, 0, 15, day(30))), [(10, Cause::Age), (11, Cause::Age)]);
        assert_eq!(sequences(&to_remove(&points, 0, 15, day(400))), [(10, Cause::Age), (11, Cause::Age)]);
        assert_eq!(sequences(&to_remove(&points, 2, 25, day(30))), [(10, Cause::Count)]);
        assert!(to_remove(&points[..1], 0, 1, day(400)).is_empty());
        // A clock set back never deletes anything by age.
        assert!(to_remove(&points, 0, 1, day(-100)).is_empty());
    }

    #[test]
    fn text_round_trip() {
        let point = Owned { sequence: 42, created: day(3), description: "A | B - 2026-12-12".into() };
        assert_eq!(Owned::decode(&point.encode()), Some(point));
        for bad in ["", "42", "42|x|y", "x|2026-12-12T13:30:35Z|y", "42|2026-12-12T13:30:35Z"] {
            assert_eq!(Owned::decode(bad), None, "{bad}");
        }
    }

    #[test]
    fn all_three_fields_must_match() {
        let mine = owned(42, 1);
        let point =
            RestorePoint { sequence: 42, description: mine.description.clone(), created: Some(mine.created), kind: 12 };
        assert!(mine.matches(&point));
        assert!(!mine.matches(&RestorePoint { sequence: 43, ..point.clone() }));
        assert!(!mine.matches(&RestorePoint { description: "Windows Update".into(), ..point.clone() }));
        assert!(!mine.matches(&RestorePoint { created: Some(day(2)), ..point.clone() }));
        assert!(!mine.matches(&RestorePoint { created: None, ..point }));
    }
}
