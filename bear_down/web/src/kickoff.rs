//! When a game kicks off, in words a fan reads at a glance ("Sun, Dec 6 ·
//! 1:00 PM ET"), and whether it has started. nflverse gives the day and the
//! kickoff in US Eastern time (`gameday`, `gametime` in `rooting.json`).

/// How long after kickoff a game is taken as over: regulation runs about
/// three and a quarter hours, overtime a little longer.
const GAME_LENGTH_MS: f64 = 4.0 * 60.0 * 60.0 * 1000.0;

/// Where a game stands at a moment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// Not kicked off yet, or no kickoff time is known.
    Upcoming,
    /// Kicked off within the last four hours.
    InProgress,
    /// Kicked off more than four hours ago: the guide updates at the next
    /// rebuild (hourly on game days, decision 0015).
    Played,
}

fn parse_date(gameday: &str) -> Option<(i64, u32, u32)> {
    let mut parts = gameday.split('-');
    let year = parts.next()?.parse().ok()?;
    let month = parts.next()?.parse().ok()?;
    let day = parts.next()?.parse().ok()?;
    ((1..=12).contains(&month) && (1..=31).contains(&day) && parts.next().is_none())
        .then_some((year, month, day))
}

fn parse_time(gametime: &str) -> Option<(u32, u32)> {
    let (hour, minute) = gametime.split_once(':')?;
    let (hour, minute) = (hour.parse().ok()?, minute.parse().ok()?);
    (hour < 24 && minute < 60).then_some((hour, minute))
}

/// Days since 1970-01-01 for a proleptic Gregorian date (Howard Hinnant's
/// `days_from_civil`).
pub(crate) fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let month = i64::from(month);
    let day_of_year =
        (153 * (if month > 2 { month - 3 } else { month + 9 }) + 2) / 5 + i64::from(day) - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

/// 0 for Sunday through 6 for Saturday.
fn weekday(days: i64) -> usize {
    // 1970-01-01 was a Thursday.
    usize::try_from((days + 4).rem_euclid(7)).unwrap_or(0)
}

/// The day of the month of the `nth` Sunday (1-based) of `month`.
fn nth_sunday(year: i64, month: u32, nth: u32) -> u32 {
    let first = days_from_civil(year, month, 1);
    let to_sunday = u32::try_from((7 - weekday(first)) % 7).unwrap_or(0);
    1 + to_sunday + 7 * (nth - 1)
}

/// Whether US Eastern time is on daylight time at this local date and hour:
/// from 2 AM on the second Sunday of March to 2 AM on the first Sunday of
/// November.
fn eastern_daylight(year: i64, month: u32, day: u32, hour: u32) -> bool {
    let start = (3, nth_sunday(year, 3, 2));
    let end = (11, nth_sunday(year, 11, 1));
    let after_start = (month, day) > start || ((month, day) == start && hour >= 2);
    let before_end = (month, day) < end || ((month, day) == end && hour < 2);
    after_start && before_end
}

/// Kickoff as milliseconds since the Unix epoch, or `None` without a time.
pub fn kickoff_ms(gameday: &str, gametime: Option<&str>) -> Option<f64> {
    let (year, month, day) = parse_date(gameday)?;
    let (hour, minute) = parse_time(gametime?)?;
    let offset = if eastern_daylight(year, month, day, hour) {
        4
    } else {
        5
    };
    let seconds = days_from_civil(year, month, day) * 86_400
        + i64::from(hour + offset) * 3_600
        + i64::from(minute) * 60;
    // Exact: a few billion seconds fits an f64 with room to spare.
    #[allow(clippy::cast_precision_loss)]
    Some(seconds as f64 * 1000.0)
}

/// Where a game stands at `now_ms`.
pub fn status(gameday: &str, gametime: Option<&str>, now_ms: f64) -> Status {
    match kickoff_ms(gameday, gametime) {
        Some(start) if now_ms >= start + GAME_LENGTH_MS => Status::Played,
        Some(start) if now_ms >= start => Status::InProgress,
        _ => Status::Upcoming,
    }
}

/// "Sun, Dec 6 · 1:00 PM ET", "Sun, Dec 6" without a time, or the raw
/// `gameday` if it isn't a date.
pub fn label(gameday: &str, gametime: Option<&str>) -> String {
    const DAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let Some((year, month, day)) = parse_date(gameday) else {
        return gameday.to_string();
    };
    let weekday = DAYS[weekday(days_from_civil(year, month, day))];
    let month_name = MONTHS[(month - 1) as usize];
    let date = format!("{weekday}, {month_name} {day}");
    match gametime.and_then(parse_time) {
        Some((hour, minute)) => {
            let (twelve, half) = match hour {
                0 => (12, "AM"),
                1..=11 => (hour, "AM"),
                12 => (12, "PM"),
                _ => (hour - 12, "PM"),
            };
            format!("{date} · {twelve}:{minute:02} {half} ET")
        }
        None => date,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOUR: f64 = 3_600_000.0;

    #[test]
    fn labels_read_like_a_tv_listing() {
        assert_eq!(
            label("2026-12-06", Some("13:00")),
            "Sun, Dec 6 · 1:00 PM ET"
        );
        assert_eq!(
            label("2026-12-03", Some("20:15")),
            "Thu, Dec 3 · 8:15 PM ET"
        );
        assert_eq!(
            label("2022-10-02", Some("09:30")),
            "Sun, Oct 2 · 9:30 AM ET"
        );
        assert_eq!(
            label("2026-11-26", Some("12:30")),
            "Thu, Nov 26 · 12:30 PM ET"
        );
        assert_eq!(label("2026-12-06", None), "Sun, Dec 6");
        assert_eq!(label("2026-12-06", Some("late")), "Sun, Dec 6");
        assert_eq!(label("soon", Some("13:00")), "soon");
    }

    #[test]
    fn kickoff_follows_eastern_daylight_time() {
        // 2026-12-06 13:00 EST is 18:00 UTC.
        assert_eq!(
            kickoff_ms("2026-12-06", Some("13:00")),
            Some(1_796_580_000_000.0)
        );
        // 2026-10-04 13:00 EDT is 17:00 UTC.
        assert_eq!(
            kickoff_ms("2026-10-04", Some("13:00")),
            Some(1_791_133_200_000.0)
        );
        // Daylight time ends on 2026-11-01, the first Sunday of November.
        assert!(eastern_daylight(2026, 10, 31, 20));
        assert!(!eastern_daylight(2026, 11, 1, 13));
        assert!(eastern_daylight(2026, 3, 8, 13));
        assert!(!eastern_daylight(2026, 3, 7, 13));
        assert_eq!(kickoff_ms("2026-12-06", None), None);
    }

    #[test]
    fn a_game_is_in_progress_for_four_hours_then_played() {
        let start = kickoff_ms("2026-12-06", Some("13:00")).unwrap_or_default();
        let at = |offset: f64| status("2026-12-06", Some("13:00"), start + offset);
        assert_eq!(at(-1.0), Status::Upcoming);
        assert_eq!(at(0.0), Status::InProgress);
        assert_eq!(at(3.9 * HOUR), Status::InProgress);
        assert_eq!(at(4.0 * HOUR), Status::Played);
        assert_eq!(status("2026-12-06", None, f64::MAX), Status::Upcoming);
    }
}
