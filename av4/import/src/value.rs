//! One value read from the original's database, and the kinds a column
//! can be.

/// What a column holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A whole number: Visual Basic's Byte, Integer, Long or Yes/No.
    Int,
    /// Visual Basic's `Currency`: whole ten-thousandths.
    Money,
    /// A Single or a Double.
    Real,
    /// A date and time.
    Date,
    /// Text of up to 255 characters.
    Text,
    /// Text of any length (a Memo).
    Memo,
    /// Anything the import does not carry over (pictures, binary).
    Other,
}

/// One value of one row.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// Nothing was stored.
    Null,
    /// A whole number. Yes is -1 and No is 0, as Visual Basic kept them.
    Int(i64),
    /// Money or a percent, in ten-thousandths: 12.34 is 123400.
    Money(i64),
    /// A number with a fraction.
    Real(f64),
    /// A date and time, as days since 1899-12-30.
    Date(f64),
    /// Text.
    Text(String),
    /// A value of a kind the import does not carry over.
    Other,
}

impl Value {
    /// The whole number in this value, if it holds one exactly.
    #[must_use]
    pub fn as_int(&self) -> Option<i64> {
        match self {
            Self::Int(number) => Some(*number),
            Self::Money(raw) if raw % 10_000 == 0 => Some(raw / 10_000),
            Self::Real(number) => whole(*number),
            Self::Text(text) => text.trim().parse().ok(),
            _ => None,
        }
    }

    /// This value as ten-thousandths, if it is a number.
    #[must_use]
    pub fn as_money(&self) -> Option<i64> {
        match self {
            Self::Money(raw) => Some(*raw),
            Self::Int(number) => number.checked_mul(10_000),
            Self::Real(number) => whole((number * 10_000.0).round()),
            _ => None,
        }
    }

    /// The text in this value, or `""` when it holds none.
    #[must_use]
    pub fn text(&self) -> &str {
        match self {
            Self::Text(text) => text,
            _ => "",
        }
    }

    /// Whether nothing was stored.
    #[must_use]
    pub fn is_null(&self) -> bool {
        matches!(self, Self::Null)
    }
}

/// A float as a whole number, when it is one that fits.
fn whole(number: f64) -> Option<i64> {
    const LIMIT: f64 = 9.0e15;
    if number.fract() == 0.0 && number.abs() < LIMIT {
        #[allow(clippy::cast_possible_truncation)]
        Some(number as i64)
    } else {
        None
    }
}

/// A Visual Basic date (days since 1899-12-30, the time as a fraction of
/// a day) as ISO 8601 text to the second: `2007-01-28T13:05:00`.
///
/// Returns `None` for a value outside the years 100 to 9999, which is
/// the range Visual Basic allowed.
#[must_use]
pub fn iso_date(days: f64) -> Option<String> {
    const FIRST_DAY: f64 = -657_434.0; // 0100-01-01
    const LAST_DAY: f64 = 2_958_466.0; // one past 9999-12-31
    if !(FIRST_DAY..LAST_DAY).contains(&days) {
        return None;
    }
    // The time is always a positive part of the day, whatever the sign.
    let mut day = whole(days.trunc())?;
    let mut seconds = whole((days.fract().abs() * 86_400.0).round())?;
    if seconds >= 86_400 {
        seconds -= 86_400;
        day += 1;
    }
    // Days since 1899-12-30 to days since 1970-01-01.
    let (year, month, date) = civil(day - 25_569);
    Some(format!(
        "{year:04}-{month:02}-{date:02}T{:02}:{:02}:{:02}",
        seconds / 3600,
        seconds % 3600 / 60,
        seconds % 60
    ))
}

/// Year, month and day of a count of days since 1970-01-01, in the
/// Gregorian calendar (Howard Hinnant's `civil_from_days`).
fn civil(days: i64) -> (i64, i64, i64) {
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let date = day_of_year - (153 * month_index + 2) / 5 + 1;
    let month = if month_index < 10 {
        month_index + 3
    } else {
        month_index - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, month, date)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_date_becomes_iso_text() {
        // 2007-01-28 is 39110 days after 1899-12-30.
        assert_eq!(iso_date(39_110.0).as_deref(), Some("2007-01-28T00:00:00"));
        assert_eq!(iso_date(39_110.5).as_deref(), Some("2007-01-28T12:00:00"));
        assert_eq!(iso_date(0.0).as_deref(), Some("1899-12-30T00:00:00"));
    }

    #[test]
    fn a_time_before_1900_is_still_later_in_its_day() {
        assert_eq!(iso_date(-1.25).as_deref(), Some("1899-12-29T06:00:00"));
    }

    #[test]
    fn a_time_that_rounds_to_midnight_moves_to_the_next_day() {
        assert_eq!(
            iso_date(39_110.999_999_99).as_deref(),
            Some("2007-01-29T00:00:00")
        );
    }

    #[test]
    fn a_date_outside_visual_basics_range_is_none() {
        assert_eq!(iso_date(3.0e6), None);
        assert_eq!(iso_date(f64::NAN), None);
    }

    #[test]
    fn numbers_convert_only_when_exact() {
        assert_eq!(Value::Money(120_000).as_int(), Some(12));
        assert_eq!(Value::Money(120_001).as_int(), None);
        assert_eq!(Value::Int(3).as_money(), Some(30_000));
        assert_eq!(Value::Real(1.5).as_money(), Some(15_000));
        assert_eq!(Value::Text(" 7 ".to_owned()).as_int(), Some(7));
    }
}
