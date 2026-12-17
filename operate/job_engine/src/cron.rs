//! Zero-dependency 5-field UTC cron parser and next-run calculator
//! (`minute hour day-of-month month day-of-week`) for the `operate/job_engine`
//! Durable Object alarm scheduler.

/// A parsed 5-field cron schedule (UTC).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Schedule {
    minutes: Vec<u8>,
    hours: Vec<u8>,
    days_of_month: Vec<u8>,
    months: Vec<u8>,
    days_of_week: Vec<u8>,
}

impl Schedule {
    /// Parses a standard 5-field cron expression (`min hour dom month dow`).
    /// Supports `*`, `*/step`, `N`, `A-B`, `A-B/step`, and comma-separated
    /// lists. Day-of-week accepts `0` or `7` for Sunday.
    pub fn parse(expr: &str) -> Result<Self, String> {
        let parts: Vec<&str> = expr.split_whitespace().collect();
        if parts.len() != 5 {
            return Err(format!("expected 5 cron fields, got {}", parts.len()));
        }
        let minutes = parse_field(parts[0], 0, 59, false)?;
        let hours = parse_field(parts[1], 0, 23, false)?;
        let days_of_month = parse_field(parts[2], 1, 31, false)?;
        let months = parse_field(parts[3], 1, 12, false)?;
        let days_of_week = parse_field(parts[4], 0, 7, true)?;
        Ok(Self {
            minutes,
            hours,
            days_of_month,
            months,
            days_of_week,
        })
    }

    /// Computes the earliest timestamp (in Unix milliseconds, strictly after
    /// `after_ms`) that matches this cron schedule, searching up to 400 days
    /// ahead.
    #[must_use]
    pub fn next_after_ms(&self, after_ms: i64) -> Option<i64> {
        // Start on the next whole minute strictly after `after_ms`.
        let mut secs = (after_ms.div_euclid(60_000) + 1) * 60;
        let max_secs = secs + 400 * 86_400;

        while secs <= max_secs {
            let dt = UtcDateTime::from_unix_secs(secs);
            if !self.months.contains(&dt.month) {
                secs = advance_to_next_month(dt);
                continue;
            }
            if !self.days_of_month.contains(&dt.day) || !self.days_of_week.contains(&dt.day_of_week)
            {
                secs = advance_to_next_day(dt);
                continue;
            }
            if !self.hours.contains(&dt.hour) {
                secs = advance_to_next_hour(dt);
                continue;
            }
            if !self.minutes.contains(&dt.minute) {
                secs += 60;
                continue;
            }
            return Some(secs * 1000);
        }
        None
    }
}

fn parse_field(field: &str, min: u8, max: u8, wrap_sunday: bool) -> Result<Vec<u8>, String> {
    let mut vals = Vec::new();
    for item in field.split(',') {
        let (range_part, step) = match item.split_once('/') {
            Some((r, s)) => {
                let step: u8 = s.parse().map_err(|_| format!("invalid cron step `{s}`"))?;
                if step == 0 {
                    return Err("cron step must be > 0".to_string());
                }
                (r, step)
            }
            None => (item, 1),
        };
        let (start, end) = if range_part == "*" {
            (min, if wrap_sunday { 6 } else { max })
        } else if let Some((a, b)) = range_part.split_once('-') {
            let a: u8 = a.parse().map_err(|_| format!("invalid cron bound `{a}`"))?;
            let b: u8 = b.parse().map_err(|_| format!("invalid cron bound `{b}`"))?;
            if a < min || b > max || a > b {
                return Err(format!("cron range `{range_part}` out of {min}..={max}"));
            }
            (a, b)
        } else {
            let v: u8 = range_part
                .parse()
                .map_err(|_| format!("invalid cron value `{range_part}`"))?;
            if v < min || v > max {
                return Err(format!("cron value `{v}` out of {min}..={max}"));
            }
            (v, v)
        };
        let mut cur = start;
        while cur <= end {
            let normalized = if wrap_sunday && cur == 7 { 0 } else { cur };
            if !vals.contains(&normalized) {
                vals.push(normalized);
            }
            match cur.checked_add(step) {
                Some(next) => cur = next,
                None => break,
            }
        }
    }
    vals.sort_unstable();
    if vals.is_empty() {
        return Err(format!("empty cron field `{field}`"));
    }
    Ok(vals)
}

#[derive(Debug, Clone, Copy)]
struct UtcDateTime {
    year: i64,
    month: u8,
    day: u8,
    hour: u8,
    minute: u8,
    day_of_week: u8, // 0 = Sunday .. 6 = Saturday
}

impl UtcDateTime {
    /// Converts Unix seconds to UTC date/time using Howard Hinnant's civil
    /// calendar algorithm (no external time crate needed).
    fn from_unix_secs(secs: i64) -> Self {
        let days = secs.div_euclid(86_400);
        let rem = secs.rem_euclid(86_400);
        let hour = (rem / 3600) as u8;
        let minute = ((rem % 3600) / 60) as u8;
        // 1970-01-01 was a Thursday (4).
        let day_of_week = (days + 4).rem_euclid(7) as u8;

        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let day_of_era = z - era * 146_097;
        let year_of_era =
            (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
        let y = year_of_era + era * 400;
        let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let mp = (5 * day_of_year + 2) / 153;
        let d = day_of_year - (153 * mp + 2) / 5 + 1;
        let m = if mp < 10 { mp + 3 } else { mp - 9 };
        let year = y + i64::from(m <= 2);

        Self {
            year,
            month: m as u8,
            day: d as u8,
            hour,
            minute,
            day_of_week,
        }
    }

    fn to_unix_secs(year: i64, month: u8, day: u8, hour: u8, minute: u8) -> i64 {
        let y = year - i64::from(month <= 2);
        let era = y.div_euclid(400);
        let year_of_era = y - era * 400;
        let m = i64::from(month);
        let day_of_year = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + i64::from(day) - 1;
        let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
        let days = era * 146_097 + day_of_era - 719_468;
        days * 86_400 + i64::from(hour) * 3600 + i64::from(minute) * 60
    }
}

fn advance_to_next_hour(dt: UtcDateTime) -> i64 {
    UtcDateTime::to_unix_secs(dt.year, dt.month, dt.day, dt.hour, 0) + 3600
}

fn advance_to_next_day(dt: UtcDateTime) -> i64 {
    UtcDateTime::to_unix_secs(dt.year, dt.month, dt.day, 0, 0) + 86_400
}

fn advance_to_next_month(dt: UtcDateTime) -> i64 {
    let (y, m) = if dt.month == 12 {
        (dt.year + 1, 1)
    } else {
        (dt.year, dt.month + 1)
    };
    UtcDateTime::to_unix_secs(y, m, 1, 0, 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn daily_and_weekly_crons_compute_exact_next_run() {
        // 2026-12-16T08:00:00Z (Wednesday)
        let base_ms = UtcDateTime::to_unix_secs(2026, 12, 16, 8, 0) * 1000;

        let daily = Schedule::parse("0 9 * * *").unwrap();
        let next = daily.next_after_ms(base_ms).unwrap();
        assert_eq!(next, UtcDateTime::to_unix_secs(2026, 12, 16, 9, 0) * 1000);

        // Weekly Sunday at 10:30 UTC -> 2026-12-20T10:30:00Z
        let weekly = Schedule::parse("30 10 * * 0").unwrap();
        let next_sun = weekly.next_after_ms(base_ms).unwrap();
        assert_eq!(
            next_sun,
            UtcDateTime::to_unix_secs(2026, 12, 20, 10, 30) * 1000
        );
    }

    #[test]
    fn step_and_invalid_crons() {
        let base_ms = UtcDateTime::to_unix_secs(2026, 12, 16, 8, 2) * 1000;
        let every_15 = Schedule::parse("*/15 * * * *").unwrap();
        let next = every_15.next_after_ms(base_ms).unwrap();
        assert_eq!(next, UtcDateTime::to_unix_secs(2026, 12, 16, 8, 15) * 1000);

        assert!(Schedule::parse("0 9 * *").is_err());
        assert!(Schedule::parse("60 9 * * *").is_err());
        assert!(Schedule::parse("*/0 * * * *").is_err());
    }
}
