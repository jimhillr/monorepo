//! A calendar day, with no time or time zone.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

/// A day in the Gregorian calendar. Later days compare greater. Written
/// `yyyy-mm-dd`, in JSON too.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Day {
    year: u16,
    month: u8,
    of_month: u8,
}

/// The text or numbers name no day in the calendar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("not a day written yyyy-mm-dd")]
pub struct NotADay;

impl Day {
    /// The day these numbers name.
    ///
    /// # Errors
    ///
    /// When there is no such day, such as February 30.
    pub fn new(year: u16, month: u8, day: u8) -> Result<Self, NotADay> {
        if year > 9999 || day == 0 || day > days_in_month(year, month) {
            return Err(NotADay);
        }
        Ok(Self {
            year,
            month,
            of_month: day,
        })
    }

    #[must_use]
    pub fn year(self) -> u16 {
        self.year
    }

    #[must_use]
    pub fn end_of_month(self) -> Self {
        Self {
            of_month: days_in_month(self.year, self.month),
            ..self
        }
    }
}

/// 0 for a month that doesn't exist, so no day fits in it.
fn days_in_month(year: u16, month: u8) -> u8 {
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => 0,
    }
}

impl FromStr for Day {
    type Err = NotADay;

    fn from_str(text: &str) -> Result<Self, NotADay> {
        let digits_and_dashes = text.bytes().enumerate().all(|(at, byte)| match at {
            4 | 7 => byte == b'-',
            _ => byte.is_ascii_digit(),
        });
        if text.len() != 10 || !digits_and_dashes {
            return Err(NotADay);
        }
        Self::new(
            text[0..4].parse().map_err(|_| NotADay)?,
            text[5..7].parse().map_err(|_| NotADay)?,
            text[8..10].parse().map_err(|_| NotADay)?,
        )
    }
}

impl TryFrom<String> for Day {
    type Error = NotADay;

    fn try_from(text: String) -> Result<Self, NotADay> {
        text.parse()
    }
}

impl From<Day> for String {
    fn from(day: Day) -> Self {
        day.to_string()
    }
}

impl fmt::Display for Day {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.of_month)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_reads_back_as_it_was_written() -> Result<(), NotADay> {
        for text in ["1962-10-05", "2024-02-29", "2000-02-29", "0001-01-01"] {
            assert_eq!(text.parse::<Day>()?.to_string(), text);
        }
        Ok(())
    }

    #[test]
    fn what_is_not_a_day_is_refused() {
        for text in [
            "",
            "2026",
            "2026-1-1",
            "2026-13-01",
            "2026-00-10",
            "2026-04-31",
            "2026-04-00",
            "2023-02-29",
            "1900-02-29",
            "2026/04/01",
            "+026-04-01",
            "2026-04-011",
            "２026-04-1",
        ] {
            assert_eq!(text.parse::<Day>(), Err(NotADay), "{text}");
        }
    }

    #[test]
    fn later_days_are_greater() -> Result<(), NotADay> {
        let day = |text: &str| text.parse::<Day>();
        assert!(day("2025-12-31")? < day("2026-01-01")?);
        assert!(day("2026-01-31")? < day("2026-02-01")?);
        assert!(day("2026-02-01")? < day("2026-02-02")?);
        Ok(())
    }

    #[test]
    fn json_holds_the_written_day() -> Result<(), Box<dyn std::error::Error>> {
        let day: Day = serde_json::from_str("\"2026-12-31\"")?;
        assert_eq!(serde_json::to_string(&day)?, "\"2026-12-31\"");
        assert!(serde_json::from_str::<Day>("\"2026-02-30\"").is_err());
        Ok(())
    }
}
