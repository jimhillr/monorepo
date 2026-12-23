//! Prep and cook times: the words a recipe file uses, and how readers see them.
//!
//! A time is a whole number of minutes everywhere in the code. A recipe file writes it as
//! `45 minutes`, `2 hours` or `3 hours 30 minutes`; the site and the book show it as
//! `45 min`, `2 h` or `3 h 30 min`.

const MINUTES_PER_HOUR: u32 = 60;

/// The minutes in a recipe file's time, or `None` when any part of it can't be read, so a
/// time is never cut short to its first number.
///
/// Reads `<n> minutes`, `<n> hours` and `<n> hours <n> minutes`, where the last form's
/// minutes are under 60. `hour` and `minute` work too.
///
/// ```
/// use cookbook_core::duration::parse;
///
/// assert_eq!(parse("3 hours 30 minutes"), Some(210));
/// assert_eq!(parse("3 hours or so"), None);
/// ```
#[must_use]
pub fn parse(text: &str) -> Option<u32> {
    let words: Vec<&str> = text.split_whitespace().collect();
    match words.as_slice() {
        [minutes, "minute" | "minutes"] => minutes.parse().ok(),
        [hours, "hour" | "hours"] => in_minutes(hours),
        [hours, "hour" | "hours", minutes, "minute" | "minutes"] => {
            let minutes = minutes.parse().ok().filter(|n| *n < MINUTES_PER_HOUR)?;
            in_minutes(hours)?.checked_add(minutes)
        }
        _ => None,
    }
}

fn in_minutes(hours: &str) -> Option<u32> {
    hours.parse::<u32>().ok()?.checked_mul(MINUTES_PER_HOUR)
}

/// A time as readers see it: `45 min`, `2 h` or `3 h 30 min`.
#[must_use]
pub fn short(minutes: u32) -> String {
    match (minutes / MINUTES_PER_HOUR, minutes % MINUTES_PER_HOUR) {
        (0, minutes) => format!("{minutes} min"),
        (hours, 0) => format!("{hours} h"),
        (hours, minutes) => format!("{hours} h {minutes} min"),
    }
}

/// A time as a recipe file writes it, which [`parse`] reads back: `45 minutes`, `2 hours`
/// or `3 hours 30 minutes`.
#[must_use]
pub fn long(minutes: u32) -> String {
    match (minutes / MINUTES_PER_HOUR, minutes % MINUTES_PER_HOUR) {
        (0, minutes) => count(minutes, "minute"),
        (hours, 0) => count(hours, "hour"),
        (hours, minutes) => format!("{} {}", count(hours, "hour"), count(minutes, "minute")),
    }
}

fn count(number: u32, unit: &str) -> String {
    let plural = if number == 1 { "" } else { "s" };
    format!("{number} {unit}{plural}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_reads_minutes_and_hours() {
        assert_eq!(parse("20 minutes"), Some(20));
        assert_eq!(parse("1 minute"), Some(1));
        assert_eq!(parse("240 minutes"), Some(240));
        assert_eq!(parse("2 hours"), Some(120));
        assert_eq!(parse("  1 hour  5 minutes "), Some(65));
        assert_eq!(parse("3 hours 30 minutes"), Some(210));
    }

    #[test]
    fn parse_rejects_what_it_cannot_read_in_full() {
        for text in [
            "",
            "15",
            "minutes",
            "3 hours 30",
            "3 hours and 30 minutes",
            "3 hours 90 minutes",
            "30 minutes 3 hours",
            "1.5 hours",
            "2-3 hours",
            "-5 minutes",
            "20 minutes plus resting",
            "4294967295 hours",
            "71582788 hours 59 minutes",
        ] {
            assert_eq!(parse(text), None, "{text:?}");
        }
    }

    #[test]
    fn short_shows_long_times_in_hours() {
        assert_eq!(short(0), "0 min");
        assert_eq!(short(59), "59 min");
        assert_eq!(short(60), "1 h");
        assert_eq!(short(210), "3 h 30 min");
        assert_eq!(short(240), "4 h");
    }

    #[test]
    fn long_reads_back_as_the_same_time() {
        assert_eq!(long(1), "1 minute");
        assert_eq!(long(45), "45 minutes");
        assert_eq!(long(61), "1 hour 1 minute");
        assert_eq!(long(120), "2 hours");
        assert_eq!(long(210), "3 hours 30 minutes");
        for minutes in (0..=1500).chain([u32::MAX]) {
            assert_eq!(parse(&long(minutes)), Some(minutes));
        }
    }
}
