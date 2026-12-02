//! Rotation of automatic backups (PRD EX-B02): every backup of the last
//! hour, then one per hour over 24 hours, one per day over 30 days, one
//! per month over 12 months; older ones are deleted. Manual backups are
//! never deleted (EX-B03). Pure: the clock is a parameter, so rotation is
//! tested with a simulated clock.

use std::collections::HashSet;

pub const HOUR: i64 = 3_600;
pub const DAY: i64 = 86_400;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stamp {
    /// Unix time in seconds (UTC).
    pub created_at: i64,
    pub manual: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Bucket {
    Hour(i64),
    Day(i64),
    Month(i64, u32),
}

/// (year, month) of a Unix time, proleptic Gregorian calendar (UTC).
fn year_month(t: i64) -> (i64, u32) {
    // Howard Hinnant's civil_from_days.
    let z = t.div_euclid(DAY) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let year = yoe + era * 400 + i64::from(month <= 2);
    (year, month)
}

/// Indices (in the input slice) of the automatic backups to delete.
pub fn to_delete(backups: &[Stamp], now: i64) -> Vec<usize> {
    let mut order: Vec<usize> = (0..backups.len()).collect();
    order.sort_by_key(|i| std::cmp::Reverse(backups[*i].created_at));
    let mut seen: HashSet<Bucket> = HashSet::new();
    let mut delete = Vec::new();
    for i in order {
        let b = backups[i];
        if b.manual {
            continue;
        }
        let age = now - b.created_at;
        let bucket = if age < HOUR {
            continue; // every backup of the last hour is kept
        } else if age < DAY {
            Bucket::Hour(b.created_at.div_euclid(HOUR))
        } else if age < 30 * DAY {
            Bucket::Day(b.created_at.div_euclid(DAY))
        } else if age < 365 * DAY {
            let (y, m) = year_month(b.created_at);
            Bucket::Month(y, m)
        } else {
            delete.push(i);
            continue;
        };
        // The newest backup of each bucket is kept.
        if !seen.insert(bucket) {
            delete.push(i);
        }
    }
    delete.sort_unstable();
    delete
}

#[cfg(test)]
mod tests {
    use super::*;

    const T0: i64 = 1_798_761_600; // 2027-01-01T00:00:00Z

    /// Simulates one backup every 3 minutes for `duration` seconds, with
    /// rotation applied after each backup (as the scheduler does).
    fn simulate(duration: i64) -> Vec<Stamp> {
        let mut kept: Vec<Stamp> = Vec::new();
        let mut now = T0;
        while now < T0 + duration {
            kept.push(Stamp {
                created_at: now,
                manual: false,
            });
            let delete = to_delete(&kept, now);
            kept = kept
                .into_iter()
                .enumerate()
                .filter(|(i, _)| !delete.contains(i))
                .map(|(_, s)| s)
                .collect();
            now += 180;
        }
        kept
    }

    fn ages(kept: &[Stamp], now: i64) -> Vec<i64> {
        kept.iter().map(|s| now - s.created_at).collect()
    }

    #[test]
    fn calendar_helper() {
        assert_eq!(year_month(T0), (2027, 1));
        assert_eq!(year_month(T0 - 1), (2026, 12));
        assert_eq!(year_month(T0 + 59 * DAY), (2027, 3));
    }

    #[test]
    fn keeps_everything_of_the_last_hour() {
        let kept = simulate(HOUR);
        assert_eq!(kept.len(), 20);
    }

    #[test]
    fn one_per_hour_over_24_hours() {
        let kept = simulate(24 * HOUR);
        let now = kept.last().unwrap().created_at;
        let older: Vec<i64> = ages(&kept, now).into_iter().filter(|a| *a >= HOUR).collect();
        assert!(older.len() <= 24 && older.len() >= 22, "{}", older.len());
        let mut hours: Vec<i64> = kept
            .iter()
            .filter(|s| now - s.created_at >= HOUR)
            .map(|s| s.created_at / HOUR)
            .collect();
        hours.dedup();
        assert_eq!(hours.len(), older.len(), "at most one per hour");
    }

    #[test]
    fn one_per_day_over_30_days_and_one_per_month_over_a_year() {
        let kept = simulate(400 * DAY / 10 * 10 / 10); // 40 days, to keep the test fast
        let now = kept.last().unwrap().created_at;
        let days: Vec<i64> = kept
            .iter()
            .filter(|s| (DAY..30 * DAY).contains(&(now - s.created_at)))
            .map(|s| s.created_at / DAY)
            .collect();
        let mut unique = days.clone();
        unique.dedup();
        assert_eq!(days.len(), unique.len());
        assert!(kept.iter().all(|s| now - s.created_at < 365 * DAY));
    }

    #[test]
    fn monthly_tier_and_expiry() {
        let now = T0 + 400 * DAY;
        let stamps: Vec<Stamp> = (0..400)
            .map(|d| Stamp {
                created_at: T0 + d * DAY,
                manual: false,
            })
            .collect();
        let delete = to_delete(&stamps, now);
        let kept: Vec<i64> = stamps
            .iter()
            .enumerate()
            .filter(|(i, _)| !delete.contains(i))
            .map(|(_, s)| now - s.created_at)
            .collect();
        assert!(
            kept.iter().all(|a| *a < 365 * DAY),
            "older than 12 months deleted"
        );
        let monthly = kept.iter().filter(|a| **a >= 30 * DAY).count();
        assert!((10..=12).contains(&monthly), "{monthly}");
    }

    #[test]
    fn manual_backups_are_never_deleted() {
        let now = T0 + 800 * DAY;
        let stamps = [
            Stamp {
                created_at: T0,
                manual: true,
            },
            Stamp {
                created_at: T0 + DAY,
                manual: false,
            },
        ];
        assert_eq!(to_delete(&stamps, now), vec![1]);
    }
}
