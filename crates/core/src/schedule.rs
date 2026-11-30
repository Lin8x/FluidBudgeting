//! Timers for update checks and scheduled backups. Pure functions of "now", so every
//! platform scheduler (desktop on launch, WorkManager, BGTaskScheduler, the server's
//! timer) asks the same question: is it due, and when next?

use serde::{Deserialize, Serialize};

pub const HOUR: u64 = 3_600_000;
pub const DAY: u64 = 24 * HOUR;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum CheckInterval {
    #[default]
    Daily,
    Weekly,
    Manual,
}

/// Update-check settings (defaults: daily, notify only, stable channel).
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct UpdatePrefs {
    pub interval: CheckInterval,
    /// "notify" or "download" (download automatically, ask before installing).
    pub mode: String,
    /// "stable" or "beta" (beta = GitHub pre-releases).
    pub channel: String,
    pub last_check_ms: u64,
}

impl Default for UpdatePrefs {
    fn default() -> Self {
        UpdatePrefs { interval: CheckInterval::Daily, mode: "notify".into(), channel: "stable".into(), last_check_ms: 0 }
    }
}

/// Deterministic per-install jitter up to `max`, so not every install checks at once.
pub fn jitter(install_id: u64, max: u64) -> u64 {
    let mut x = install_id ^ 0xA076_1D64_78BD_642F;
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    (x ^ (x >> 31)) % max.max(1)
}

pub fn next_update_check(p: &UpdatePrefs, install_id: u64) -> Option<u64> {
    let period = match p.interval {
        CheckInterval::Daily => DAY,
        CheckInterval::Weekly => 7 * DAY,
        CheckInterval::Manual => return None,
    };
    Some(p.last_check_ms + period + jitter(install_id, 2 * HOUR))
}

pub fn update_due(p: &UpdatePrefs, install_id: u64, now_ms: u64) -> bool {
    next_update_check(p, install_id).is_some_and(|t| now_ms >= t)
}

/// Compare dotted versions (`1.2.10` > `1.2.9`; `1.3.0-beta.1` < `1.3.0`).
pub fn newer(candidate: &str, current: &str) -> bool {
    fn parse(v: &str) -> (Vec<u64>, Option<String>) {
        let v = v.trim_start_matches('v');
        let (core, pre) = match v.split_once('-') {
            Some((c, p)) => (c, Some(p.to_string())),
            None => (v, None),
        };
        (core.split('.').map(|x| x.parse().unwrap_or(0)).collect(), pre)
    }
    let (a, ap) = parse(candidate);
    let (b, bp) = parse(current);
    match a.cmp(&b) {
        std::cmp::Ordering::Greater => true,
        std::cmp::Ordering::Less => false,
        std::cmp::Ordering::Equal => match (ap, bp) {
            (None, Some(_)) => true,
            (Some(x), Some(y)) => x > y,
            _ => false,
        },
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(tag = "every", rename_all = "lowercase")]
pub enum BackupSchedule {
    Minutes {
        n: u64,
    },
    Hours {
        n: u64,
    },
    /// Every N days at `hour:minute` (UTC offset applied by the caller).
    Days {
        n: u64,
        hour: u32,
        minute: u32,
    },
    /// Weekly on `weekday` (0 = Monday).
    Weeks {
        n: u64,
        weekday: u32,
        hour: u32,
        minute: u32,
    },
    Months {
        n: u32,
        day: u32,
        hour: u32,
        minute: u32,
    },
    /// Five-field cron: minute hour day-of-month month day-of-week (0 = Sunday).
    Cron {
        expr: String,
    },
}

fn at(day: i64, h: u32, m: u32) -> u64 {
    (day as u64) * DAY + h as u64 * HOUR + m as u64 * 60_000
}

/// Next run strictly after `after_ms`, given the last successful run.
pub fn next_backup(s: &BackupSchedule, last_ms: u64, after_ms: u64) -> u64 {
    use crate::date::*;
    match s {
        BackupSchedule::Minutes { n } => last_ms + n.max(&1) * 60_000,
        BackupSchedule::Hours { n } => last_ms + n.max(&1) * HOUR,
        BackupSchedule::Days { n, hour, minute } => {
            let mut d = (last_ms / DAY) as i64 + *n.max(&1) as i64;
            if last_ms == 0 {
                d = (after_ms / DAY) as i64;
            }
            while at(d, *hour, *minute) <= last_ms {
                d += 1;
            }
            at(d, *hour, *minute)
        }
        BackupSchedule::Weeks { n, weekday: wd, hour, minute } => {
            let mut d = if last_ms == 0 { (after_ms / DAY) as i64 } else { (last_ms / DAY) as i64 + 7 * (*n.max(&1) as i64 - 1) + 1 };
            while weekday(d) != *wd || at(d, *hour, *minute) <= last_ms {
                d += 1;
            }
            at(d, *hour, *minute)
        }
        BackupSchedule::Months { n, day, hour, minute } => {
            let base = if last_ms == 0 { after_ms } else { last_ms };
            let (y, m, _) = civil_from_days((base / DAY) as i64);
            let mut k = if last_ms == 0 { 0 } else { *n.max(&1) as i64 };
            loop {
                let tot = y * 12 + (m as i64 - 1) + k;
                let (ny, nm) = (tot / 12, (tot % 12 + 1) as u32);
                let t = at(days_from_civil(ny, nm, (*day).clamp(1, days_in_month(ny, nm))), *hour, *minute);
                if t > last_ms {
                    return t;
                }
                k += 1;
            }
        }
        BackupSchedule::Cron { expr } => cron_next(expr, last_ms.max(after_ms.saturating_sub(DAY * 400))).unwrap_or(u64::MAX),
    }
}

/// A backup is due if its next run time has passed. Desktop apps call this on launch,
/// which catches up a run missed while the app was closed (once, not once per miss).
pub fn backup_due(s: &BackupSchedule, last_ms: u64, now_ms: u64) -> bool {
    next_backup(s, last_ms, now_ms) <= now_ms
}

/// Retry with exponential backoff: 1, 2, 4 ... minutes, capped at 6 hours.
pub fn retry_delay(failures: u32) -> u64 {
    (60_000u64 << failures.min(9)).min(6 * HOUR)
}

/// After this many consecutive failures the user is notified.
pub const NOTIFY_AFTER_FAILURES: u32 = 3;

fn cron_field(f: &str, lo: u32, hi: u32) -> Option<Vec<bool>> {
    let mut v = vec![false; (hi + 1) as usize];
    for part in f.split(',') {
        let (range, step) = match part.split_once('/') {
            Some((r, s)) => (r, s.parse::<u32>().ok()?),
            None => (part, 1),
        };
        let (a, b) = if range == "*" {
            (lo, hi)
        } else if let Some((a, b)) = range.split_once('-') {
            (a.parse().ok()?, b.parse().ok()?)
        } else {
            let x = range.parse().ok()?;
            (x, if step > 1 { hi } else { x })
        };
        if a < lo || b > hi || step == 0 {
            return None;
        }
        let mut i = a;
        while i <= b {
            v[i as usize] = true;
            i += step;
        }
    }
    Some(v)
}

pub fn cron_valid(expr: &str) -> bool {
    cron_next(expr, 0).is_some()
}

/// Next minute matching a five-field cron expression, after `after_ms` (UTC).
pub fn cron_next(expr: &str, after_ms: u64) -> Option<u64> {
    let f: Vec<&str> = expr.split_whitespace().collect();
    if f.len() != 5 {
        return None;
    }
    let (mi, ho, dm, mo, dw) =
        (cron_field(f[0], 0, 59)?, cron_field(f[1], 0, 23)?, cron_field(f[2], 1, 31)?, cron_field(f[3], 1, 12)?, cron_field(f[4], 0, 7)?);
    let dom_any = f[2] == "*";
    let dow_any = f[4] == "*";
    let mut day = (after_ms / DAY) as i64;
    for _ in 0..(366 * 5) {
        let (_, m, d) = crate::date::civil_from_days(day);
        let wd = (crate::date::weekday(day) + 1) % 7; // 0 = Sunday
        let dom_ok = dm[d as usize];
        let dow_ok = dw[wd as usize] || (wd == 0 && dw[7]);
        let day_ok = match (dom_any, dow_any) {
            (true, true) => true,
            (false, true) => dom_ok,
            (true, false) => dow_ok,
            (false, false) => dom_ok || dow_ok,
        };
        if mo[m as usize] && day_ok {
            for h in 0..24 {
                if !ho[h] {
                    continue;
                }
                for mn in 0..60 {
                    if mi[mn] {
                        let t = at(day, h as u32, mn as u32);
                        if t > after_ms {
                            return Some(t);
                        }
                    }
                }
            }
        }
        day += 1;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::date::parse;

    fn t(d: &str, h: u32, m: u32) -> u64 {
        at(parse(d).unwrap(), h, m)
    }

    #[test]
    fn daily_update_check_with_jitter() {
        let mut p = UpdatePrefs::default();
        p.last_check_ms = t("2026-11-29", 9, 0);
        let next = next_update_check(&p, 42).unwrap();
        assert!(next >= p.last_check_ms + DAY && next < p.last_check_ms + DAY + 2 * HOUR);
        assert!(!update_due(&p, 42, p.last_check_ms + HOUR));
        assert!(update_due(&p, 42, p.last_check_ms + DAY + 2 * HOUR));
        p.interval = CheckInterval::Manual;
        assert!(!update_due(&p, 42, u64::MAX / 2));
        assert_ne!(jitter(1, 7200_000), jitter(2, 7200_000));
    }

    #[test]
    fn versions() {
        assert!(newer("1.2.10", "1.2.9"));
        assert!(newer("v1.3.0", "1.3.0-beta.2"));
        assert!(!newer("1.3.0-beta.2", "1.3.0"));
        assert!(!newer("1.0.0", "1.0.0"));
    }

    #[test]
    fn backup_schedules_and_catch_up() {
        let s = BackupSchedule::Days { n: 1, hour: 3, minute: 0 };
        let last = t("2026-11-28", 3, 0);
        assert_eq!(next_backup(&s, last, last), t("2026-11-29", 3, 0));
        // App was closed for three days: one catch-up run is due on launch.
        assert!(backup_due(&s, last, t("2026-12-01", 12, 0)));
        let w = BackupSchedule::Weeks { n: 1, weekday: 6, hour: 2, minute: 30 }; // Sundays
        assert_eq!(next_backup(&w, t("2026-11-29", 2, 30), 0), t("2026-12-06", 2, 30));
        let m = BackupSchedule::Months { n: 1, day: 31, hour: 1, minute: 0 };
        assert_eq!(next_backup(&m, t("2026-01-31", 1, 0), 0), t("2026-02-28", 1, 0));
        let c = BackupSchedule::Cron { expr: "15 4 * * 1-5".into() };
        assert_eq!(next_backup(&c, t("2026-11-27", 4, 15), 0), t("2026-11-30", 4, 15)); // Fri -> Mon
        assert!(!cron_valid("61 * * * *"));
        assert_eq!(retry_delay(0), 60_000);
        assert_eq!(retry_delay(20), 6 * HOUR);
    }
}
