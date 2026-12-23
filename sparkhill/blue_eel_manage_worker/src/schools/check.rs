//! What a school's and a class's name and a class's end day must be
//! before the Worker keeps them. Each check answers the sentence Blue Eel
//! shows when it fails.

use crate::retention::DAY;

/// A school's or a class's name as typed, trimmed: 1 to 60 letters,
/// digits, spaces and `-'.&,()`.
///
/// # Errors
///
/// The sentence Blue Eel shows.
pub fn name(typed: &str) -> Result<String, &'static str> {
    let name = typed.trim();
    let count = name.chars().count();
    if (1..=60).contains(&count)
        && name
            .chars()
            .all(|c| c.is_alphanumeric() || " -'.&,()".contains(c))
    {
        Ok(name.to_owned())
    } else {
        Err("a name is 1 to 60 letters, digits or spaces, such as \"Room 4, 2026-27\"")
    }
}

/// Days since 1970-01-01 for a civil date (Howard Hinnant's
/// days-from-civil), `None` for a day that doesn't exist.
fn days(y: i64, m: i64, d: i64) -> Option<i64> {
    let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let last = match m {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => return None,
    };
    if !(1..=last).contains(&d) {
        return None;
    }
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = if m > 2 { m - 3 } else { m + 9 };
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146_097 + doe - 719_468)
}

fn seconds(days: i64) -> u64 {
    u64::try_from(days).unwrap_or(0) * DAY
}

/// A `YYYY-MM-DD` day, as seconds since the Unix epoch at its start (UTC).
#[must_use]
pub fn day(text: &str) -> Option<u64> {
    let mut parts = text.trim().splitn(3, '-');
    let mut next = |len: usize| {
        let part = parts.next()?;
        (part.len() == len && part.bytes().all(|b| b.is_ascii_digit()))
            .then(|| part.parse::<i64>().ok())
            .flatten()
    };
    let (y, m, d) = (next(4)?, next(2)?, next(2)?);
    days(y, m, d).filter(|&n| n >= 0).map(seconds)
}

/// The first 31 August (00:00 UTC) after `at`: the day a class that ends
/// at `at` lets go of its learners no guardian claimed (decision 0006
/// item 10).
#[must_use]
pub fn august_31_after(at: u64) -> u64 {
    let year = crate::retention::date(at)
        .get(..4)
        .and_then(|y| y.parse::<i64>().ok())
        .unwrap_or(1970);
    let this = days(year, 8, 31).map_or(0, seconds);
    if this > at {
        this
    } else {
        days(year + 1, 8, 31).map_or(0, seconds)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_read_as_their_start_in_utc() {
        assert_eq!(day("1970-01-01"), Some(0));
        assert_eq!(day("2027-06-15"), Some(1_813_017_600));
        assert_eq!(
            crate::retention::date(day("2028-02-29").unwrap()),
            "2028-02-29"
        );
        for wrong in [
            "2027-02-29",
            "2027-13-01",
            "2027-6-15",
            "15/06/2027",
            "",
            "2027-06-15x",
        ] {
            assert_eq!(day(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn a_class_lets_go_on_the_next_31_august() {
        let june = day("2027-06-15").unwrap();
        assert_eq!(crate::retention::date(august_31_after(june)), "2027-08-31");
        let sept = day("2027-09-01").unwrap();
        assert_eq!(crate::retention::date(august_31_after(sept)), "2028-08-31");
        let on = day("2027-08-31").unwrap();
        assert_eq!(crate::retention::date(august_31_after(on)), "2028-08-31");
    }

    #[test]
    fn names_are_short_and_plain() {
        assert_eq!(name("  Room 4, 2026-27 ").unwrap(), "Room 4, 2026-27");
        assert_eq!(name("St. Mary's (K & 1)").unwrap(), "St. Mary's (K & 1)");
        for wrong in ["", "   ", "<script>", &"a".repeat(61), "a\nb"] {
            assert!(name(wrong).is_err(), "{wrong}");
        }
    }
}
