//! Dates for notes, in en-US, from seconds since the Unix epoch, in UTC
//! (the app has no clock or time zone of its own to trust).

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// `Dec 13, 2026`.
#[must_use]
pub fn day(at: u64) -> String {
    let (year, month, day) = civil(at / 86_400);
    let month = usize::try_from(month.saturating_sub(1))
        .ok()
        .and_then(|i| MONTHS.get(i))
        .copied()
        .unwrap_or("Jan");
    format!("{month} {day}, {year}")
}

/// The year, month (1 to 12) and day of the month `days` after 1970-01-01
/// (Howard Hinnant's `civil_from_days`).
fn civil(days: u64) -> (u64, u64, u64) {
    let z = days + 719_468;
    let era = z / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + u64::from(month <= 2);
    (year, month, day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn days_read_in_en_us() {
        assert_eq!(day(0), "Jan 1, 1970");
        assert_eq!(day(1_797_033_600), "Dec 12, 2026");
        assert_eq!(day(951_782_400), "Feb 29, 2000");
        assert_eq!(day(1_798_761_599), "Dec 31, 2026");
    }
}
