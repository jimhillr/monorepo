//! When a game kicks off, in words a fan reads at a glance ("Sun, Dec 6 ·
//! 1:00 PM ET"), and whether it has started. nflverse gives the day and the
//! kickoff in US Eastern time (`gameday`, `gametime` in `rooting.json`).
//! How fresh a page is reads the same way ([`moment_label`]).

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
pub fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let month = i64::from(month);
    let day_of_year =
        (153 * (if month > 2 { month - 3 } else { month + 9 }) + 2) / 5 + i64::from(day) - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

/// The Gregorian date `days` after 1970-01-01: [`days_from_civil`] undone
/// (Hinnant's `civil_from_days`).
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let days = days + 719_468;
    let era = days.div_euclid(146_097);
    let day_of_era = days.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted + 2) / 5 + 1;
    let month = if shifted < 10 {
        shifted + 3
    } else {
        shifted - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    // In 1..=12 and 1..=31 by construction.
    (
        year,
        u32::try_from(month).unwrap_or(1),
        u32::try_from(day).unwrap_or(1),
    )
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

/// Milliseconds since 1970 for an RFC 3339 UTC time
/// (`2026-12-13T19:42:10Z`, fractions allowed); `None` for anything else.
pub fn rfc3339_ms(text: &str) -> Option<f64> {
    let text = text
        .strip_suffix('Z')
        .or_else(|| text.strip_suffix("+00:00"))?;
    let (date, time) = text.split_once('T')?;
    let (year, month, day) = parse_date(date)?;
    let (clock, second) = time.rsplit_once(':')?;
    let (hour, minute) = parse_time(clock)?;
    let second: f64 = second.parse().ok()?;
    if !(0.0..61.0).contains(&second) {
        return None;
    }
    // Days since 1970 fit an f64 exactly.
    #[allow(clippy::cast_precision_loss)]
    let days = days_from_civil(year, month, day) as f64;
    Some((days * 86_400.0 + f64::from(hour) * 3600.0 + f64::from(minute) * 60.0 + second) * 1000.0)
}

/// A moment (RFC 3339 UTC, as our JSON files keep it) said the way a
/// kickoff is: "2026-12-23T18:34:05Z" as "Wed, Dec 23 · 1:34 PM ET", so a
/// fan can tell whether a final is in without converting. Anything else is
/// given back as it came.
pub fn moment_label(rfc3339: &str) -> String {
    rfc3339_ms(rfc3339).map_or_else(|| rfc3339.to_string(), ms_label)
}

/// [`moment_label`] for milliseconds since 1970.
pub fn ms_label(ms: f64) -> String {
    // Whole minutes since 1970 fit an i64 with room to spare.
    #[allow(clippy::cast_possible_truncation)]
    let utc_minutes = (ms / 60_000.0).floor() as i64;
    // Daylight time turns on at 2 AM EST and off at 2 AM EDT; at both the
    // UTC date is the Sunday's own, so its year and Sundays are the ones.
    let (year, _, _) = civil_from_days(utc_minutes.div_euclid(24 * 60));
    let sunday_at = |month, nth, utc_hour: i64| {
        (days_from_civil(year, month, nth_sunday(year, month, nth)) * 24 + utc_hour) * 60
    };
    let daylight = (sunday_at(3, 2, 7)..sunday_at(11, 1, 6)).contains(&utc_minutes);
    let local = utc_minutes - if daylight { 4 } else { 5 } * 60;
    let (year, month, day) = civil_from_days(local.div_euclid(24 * 60));
    let minutes = local.rem_euclid(24 * 60);
    label(
        &format!("{year:04}-{month:02}-{day:02}"),
        Some(&format!("{:02}:{:02}", minutes / 60, minutes % 60)),
    )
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

/// What a game says when the league hasn't set its time.
const NOT_SET: &str = "time not set";

/// Whether the league hasn't set even the day of game `id` yet: a game of
/// the last week without a time, which it puts on Saturday or Sunday once
/// the week before is played.
pub fn day_not_set(id: &str, gametime: Option<&str>) -> bool {
    let week = id.split('_').nth(1).and_then(|week| week.parse().ok());
    gametime.and_then(parse_time).is_none() && week == Some(crate::watch::LAST_WEEK)
}

/// The day of game `id`: "Sun, Dec 6", or "Jan 9 or 10" while the league
/// hasn't set it ([`day_not_set`]; `gameday` is then the Sunday).
pub fn day_label(id: &str, gameday: &str, gametime: Option<&str>) -> String {
    let sunday = label(gameday, None);
    let Some((year, month, day)) = parse_date(gameday).filter(|_| day_not_set(id, gametime)) else {
        return sunday;
    };
    let (year, month, before) = civil_from_days(days_from_civil(year, month, day) - 1);
    let saturday = label(&format!("{year:04}-{month:02}-{before:02}"), None);
    match (saturday.split_once(", "), sunday.split_once(", ")) {
        (Some((_, saturday)), Some((_, sunday))) if before < day => {
            format!(
                "{saturday} or {}",
                sunday.rsplit(' ').next().unwrap_or(sunday)
            )
        }
        (Some((_, saturday)), Some((_, sunday))) => format!("{saturday} or {sunday}"),
        _ => sunday,
    }
}

/// When game `id` kicks off: "Sun, Dec 6 · 1:00 PM ET", or "Sun, Dec 6,
/// time not set" and "Jan 9 or 10, time not set" before the league sets it.
pub fn game_label(id: &str, gameday: &str, gametime: Option<&str>) -> String {
    if gametime.and_then(parse_time).is_some() || parse_date(gameday).is_none() {
        return label(gameday, gametime);
    }
    format!("{}, {NOT_SET}", day_label(id, gameday, gametime))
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
    fn a_game_without_a_time_says_so() {
        let week_18 = "2026_18_CHI_MIN";
        assert_eq!(
            game_label(week_18, "2027-01-10", None),
            "Jan 9 or 10, time not set"
        );
        assert_eq!(day_label(week_18, "2027-01-10", None), "Jan 9 or 10");
        assert_eq!(
            day_label("2022_18_CHI_MIN", "2023-01-01", None),
            "Dec 31 or Jan 1"
        );
        // Set, or another week's: the day is known.
        assert_eq!(
            game_label(week_18, "2027-01-09", Some("20:00")),
            "Sat, Jan 9 · 8:00 PM ET"
        );
        assert_eq!(
            day_label(week_18, "2027-01-09", Some("20:00")),
            "Sat, Jan 9"
        );
        assert_eq!(
            game_label("2026_19_CHI_GB", "2027-01-17", None),
            "Sun, Jan 17, time not set"
        );
        assert_eq!(game_label(week_18, "soon", None), "soon");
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

    #[test]
    fn a_moment_reads_like_a_kickoff_in_eastern_time() {
        for (utc, eastern) in [
            ("2026-12-23T18:34:05Z", "Wed, Dec 23 · 1:34 PM ET"),
            ("2026-12-23T18:34:05.25+00:00", "Wed, Dec 23 · 1:34 PM ET"),
            // Before 5 AM UTC it is still the evening before, and the year.
            ("2026-12-14T00:31:00Z", "Sun, Dec 13 · 7:31 PM ET"),
            ("2027-01-01T04:59:59Z", "Thu, Dec 31 · 11:59 PM ET"),
            ("2027-01-01T05:00:00Z", "Fri, Jan 1 · 12:00 AM ET"),
            ("2028-03-01T04:00:00Z", "Tue, Feb 29 · 11:00 PM ET"),
            // Daylight time, its first minute and the minute after its last.
            ("2026-10-04T17:00:00Z", "Sun, Oct 4 · 1:00 PM ET"),
            ("2026-03-08T06:59:00Z", "Sun, Mar 8 · 1:59 AM ET"),
            ("2026-03-08T07:00:00Z", "Sun, Mar 8 · 3:00 AM ET"),
            ("2026-11-01T05:59:00Z", "Sun, Nov 1 · 1:59 AM ET"),
            ("2026-11-01T06:00:00Z", "Sun, Nov 1 · 1:00 AM ET"),
        ] {
            assert_eq!(moment_label(utc), eastern, "{utc}");
        }
        for other in ["soon", "", "2026-12-23", "2026-12-23T08:05:00-05:00"] {
            assert_eq!(moment_label(other), other);
        }
    }

    #[test]
    fn a_kickoff_and_its_moment_have_the_same_label() {
        for (gameday, gametime) in [
            ("2026-09-10", "20:20"),
            ("2026-10-04", "09:30"),
            ("2026-11-01", "13:00"),
            ("2026-12-20", "23:59"),
        ] {
            let ms = kickoff_ms(gameday, Some(gametime)).unwrap_or_default();
            assert_eq!(ms_label(ms), label(gameday, Some(gametime)));
        }
    }

    #[test]
    fn dates_and_day_counts_undo_each_other() {
        for days in (-200_000..200_000).step_by(97) {
            let (year, month, day) = civil_from_days(days);
            assert_eq!(days_from_civil(year, month, day), days);
        }
    }

    #[test]
    fn reads_utc_times_only() {
        assert_eq!(rfc3339_ms("1970-01-01T00:00:00Z"), Some(0.0));
        assert_eq!(rfc3339_ms("1970-01-02T00:00:01.5Z"), Some(86_401_500.0));
        assert_eq!(rfc3339_ms("2026-12-13T19:42:10"), None);
        assert_eq!(rfc3339_ms("2026-12-13T24:42:10Z"), None);
        assert_eq!(rfc3339_ms("2026-12-13T19:42:61Z"), None);
        assert_eq!(rfc3339_ms(""), None);
    }
}
