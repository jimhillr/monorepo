//! Calendar dates from Unix seconds, UTC, for the answer's `Date` header
//! and the due date it names. No time zone data: everything is UTC.

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

const WEEKDAYS: [&str; 7] = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"];

/// The (year, month 1-12, day 1-31) of a day count since 1970-01-01
/// (Howard Hinnant's `civil_from_days`).
#[must_use]
pub fn civil(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    (
        year,
        u32::try_from(month).unwrap_or(1),
        u32::try_from(day).unwrap_or(1),
    )
}

fn split(secs: u64) -> (i64, u64) {
    let days = i64::try_from(secs / crate::DAY).unwrap_or(i64::MAX / 2);
    (days, secs % crate::DAY)
}

/// "22 January 2027", for people.
#[must_use]
pub fn long_date(secs: u64) -> String {
    let (days, _) = split(secs);
    let (y, m, d) = civil(days);
    let month = MONTHS[usize::try_from(m - 1).unwrap_or(0) % 12];
    format!("{d} {month} {y}")
}

/// "2027-01-22", for lists.
#[must_use]
pub fn iso_date(secs: u64) -> String {
    let (days, _) = split(secs);
    let (y, m, d) = civil(days);
    format!("{y:04}-{m:02}-{d:02}")
}

/// An RFC 5322 `Date` value: "Wed, 23 Dec 2026 05:34:19 +0000".
#[must_use]
pub fn rfc5322(secs: u64) -> String {
    let (days, rest) = split(secs);
    let (y, m, d) = civil(days);
    let weekday = WEEKDAYS[usize::try_from(days.rem_euclid(7)).unwrap_or(0)];
    let month = &MONTHS[usize::try_from(m - 1).unwrap_or(0) % 12][..3];
    format!(
        "{weekday}, {d:02} {month} {y} {:02}:{:02}:{:02} +0000",
        rest / 3600,
        rest % 3600 / 60,
        rest % 60
    )
}
