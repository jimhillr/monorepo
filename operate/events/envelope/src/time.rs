//! A UTC time to the second, written as RFC 3339 (`2026-12-23T09:54:04Z`).

use serde::{Deserialize, Serialize};

const DAY: u64 = 86_400;
/// The last second of year 9999, so the year always has four digits.
const MAX: u64 = 253_402_300_799;

/// Seconds since the Unix epoch, read and written as RFC 3339 in UTC.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Time(u64);

impl Time {
    /// The time at `secs` since the Unix epoch, or the end of year 9999.
    #[must_use]
    pub fn from_unix(secs: u64) -> Self {
        Self(secs.min(MAX))
    }

    /// Seconds since the Unix epoch.
    #[must_use]
    pub fn unix(self) -> u64 {
        self.0
    }

    /// Reads `YYYY-MM-DDTHH:MM:SSZ`, with nothing else allowed: one way to
    /// write a time, so nothing can hide in it.
    ///
    /// # Errors
    ///
    /// Text of any other shape, or a day or hour that doesn't exist.
    pub fn parse(text: &str) -> Result<Self, String> {
        let bad = || "a time is written like 2026-12-23T09:54:04Z".to_string();
        let b = text.as_bytes();
        let shape = b"dddd-dd-ddTdd:dd:ddZ";
        let fits = b.len() == shape.len()
            && b.iter().zip(shape).all(|(c, s)| match s {
                b'd' => c.is_ascii_digit(),
                _ => c == s,
            });
        if !fits {
            return Err(bad());
        }
        let n = |from: usize, to: usize| -> u64 {
            b[from..to]
                .iter()
                .fold(0, |n, c| n * 10 + u64::from(c - b'0'))
        };
        let (year, month, day) = (n(0, 4), n(5, 7), n(8, 10));
        let (hour, minute, second) = (n(11, 13), n(14, 16), n(17, 19));
        if year < 1970
            || !(1..=12).contains(&month)
            || day == 0
            || day > days_in(year, month)
            || hour > 23
            || minute > 59
            || second > 59
        {
            return Err(bad());
        }
        let years: u64 = (1970..year).map(|y| if leap(y) { 366 } else { 365 }).sum();
        let months: u64 = (1..month).map(|m| days_in(year, m)).sum();
        let days = years + months + day - 1;
        Ok(Self(days * DAY + hour * 3600 + minute * 60 + second))
    }
}

fn leap(year: u64) -> bool {
    year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400))
}

fn days_in(year: u64, month: u64) -> u64 {
    match month {
        2 if leap(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

impl std::fmt::Display for Time {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (mut days, rest) = (self.0 / DAY, self.0 % DAY);
        let mut year = 1970;
        loop {
            let len = if leap(year) { 366 } else { 365 };
            if days < len {
                break;
            }
            days -= len;
            year += 1;
        }
        let mut month = 1;
        while days >= days_in(year, month) {
            days -= days_in(year, month);
            month += 1;
        }
        write!(
            f,
            "{year:04}-{month:02}-{:02}T{:02}:{:02}:{:02}Z",
            days + 1,
            rest / 3600,
            rest % 3600 / 60,
            rest % 60
        )
    }
}

impl TryFrom<String> for Time {
    type Error = String;
    fn try_from(text: String) -> Result<Self, String> {
        Self::parse(&text)
    }
}

impl From<Time> for String {
    fn from(time: Time) -> Self {
        time.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_read_back_as_written() {
        for (secs, text) in [
            (0, "1970-01-01T00:00:00Z"),
            (951_782_400, "2000-02-29T00:00:00Z"),
            (1_798_019_644, "2026-12-23T09:54:04Z"),
            (4_107_542_399, "2100-02-28T23:59:59Z"),
            (MAX, "9999-12-31T23:59:59Z"),
        ] {
            assert_eq!(Time::from_unix(secs).to_string(), text);
            assert_eq!(Time::parse(text).unwrap().unix(), secs);
        }
        for secs in (0..MAX).step_by(86_399 * 1013) {
            let t = Time::from_unix(secs);
            assert_eq!(Time::parse(&t.to_string()), Ok(t));
        }
    }

    #[test]
    fn anything_else_is_refused() {
        for text in [
            "",
            "2026-12-23",
            "2026-12-23 09:54:04Z",
            "2026-12-23T09:54:04+00:00",
            "2026-12-23T09:54:04.123Z",
            "2026-02-29T00:00:00Z",
            "2026-13-01T00:00:00Z",
            "2026-00-10T00:00:00Z",
            "2026-01-00T00:00:00Z",
            "2026-01-01T24:00:00Z",
            "1969-12-31T23:59:59Z",
            "2026-12-23T09:54:04Z ",
        ] {
            assert!(Time::parse(text).is_err(), "{text}");
        }
    }
}
