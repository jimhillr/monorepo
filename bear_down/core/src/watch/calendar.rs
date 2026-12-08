//! Day arithmetic for passes: a monthly offer runs 30 days from the day a
//! fan subscribes.

use crate::games::Date;

/// Days from 1970-01-01 to `date` (negative before it), in the Gregorian
/// calendar.
#[must_use]
pub fn day_number(date: Date) -> i64 {
    // Howard Hinnant's days_from_civil, with March as the first month so
    // the leap day falls at the end of the year.
    let month = i64::from(date.month);
    let year = i64::from(date.year) - i64::from(month <= 2);
    let era = year.div_euclid(400);
    let year_of_era = year - era * 400;
    let day_of_year = (153 * ((month + 9) % 12) + 2) / 5 + i64::from(date.day) - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

/// The date `days` after 1970-01-01. Years outside `u16` are clamped,
/// which no schedule reaches.
#[must_use]
pub fn from_day_number(days: i64) -> Date {
    let days = days + 719_468;
    let era = days.div_euclid(146_097);
    let day_of_era = days - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    Date {
        year: u16::try_from(year.clamp(0, i64::from(u16::MAX))).unwrap_or(u16::MAX),
        month: u8::try_from(month).unwrap_or(1),
        day: u8::try_from(day).unwrap_or(1),
    }
}

/// `days` days after `date`.
#[must_use]
pub fn add_days(date: Date, days: i64) -> Date {
    from_day_number(day_number(date) + days)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(year: u16, month: u8, day: u8) -> Date {
        Date { year, month, day }
    }

    #[test]
    fn known_day_numbers() {
        assert_eq!(day_number(date(1970, 1, 1)), 0);
        assert_eq!(day_number(date(2000, 3, 1)), 11_017);
        assert_eq!(day_number(date(2026, 12, 6)), 20_793);
    }

    #[test]
    fn adds_across_months_and_leap_days() {
        assert_eq!(add_days(date(2026, 9, 10), 29), date(2026, 10, 9));
        assert_eq!(add_days(date(2026, 12, 20), 29), date(2027, 1, 18));
        assert_eq!(add_days(date(2028, 2, 28), 1), date(2028, 2, 29));
        assert_eq!(add_days(date(2100, 2, 28), 1), date(2100, 3, 1));
    }

    #[test]
    fn round_trips_every_day_of_a_few_seasons() {
        let start = day_number(date(2023, 1, 1));
        for days in start..start + 6 * 366 {
            assert_eq!(day_number(from_day_number(days)), days);
        }
    }
}
