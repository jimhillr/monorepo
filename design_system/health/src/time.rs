//! Reads the RFC 3339 times a health report uses (`2026-12-13T06:00:00Z`).

/// Seconds since 1970-01-01T00:00:00Z for an RFC 3339 time with a `Z` or
/// `+hh:mm`/`-hh:mm` offset and optional fractional seconds (dropped).
pub fn parse_rfc3339(text: &str) -> Option<i64> {
    let b = text.trim().as_bytes();
    let fixed = |i: usize, c: u8| b.get(i).copied() == Some(c);
    let date_time_sep = matches!(b.get(10).copied(), Some(b'T' | b't' | b' '));
    if !(fixed(4, b'-') && fixed(7, b'-') && date_time_sep && fixed(13, b':') && fixed(16, b':')) {
        return None;
    }
    let year = digits(b, 0, 4)?;
    let month = digits(b, 5, 2)?;
    let day = digits(b, 8, 2)?;
    let (hour, minute, second) = (digits(b, 11, 2)?, digits(b, 14, 2)?, digits(b, 17, 2)?);
    let valid = (1..=12).contains(&month)
        && (1..=days_in_month(year, month)).contains(&day)
        && hour < 24
        && minute < 60
        && second < 61;
    if !valid {
        return None;
    }
    let offset = offset_secs(b.get(19..)?)?;
    let days = days_from_civil(year, month, day);
    Some(days * 86_400 + hour * 3_600 + minute * 60 + second - offset)
}

fn digits(b: &[u8], start: usize, len: usize) -> Option<i64> {
    let slice = b.get(start..start + len)?;
    slice.iter().try_fold(0_i64, |acc, &d| {
        d.is_ascii_digit().then(|| acc * 10 + i64::from(d - b'0'))
    })
}

/// The zone part after the seconds: optional `.fraction`, then `Z` or
/// `±hh:mm`. Returns the offset east of UTC in seconds.
fn offset_secs(rest: &[u8]) -> Option<i64> {
    let zone_at = if rest.first() == Some(&b'.') {
        let fraction = rest
            .iter()
            .skip(1)
            .take_while(|d| d.is_ascii_digit())
            .count();
        (fraction > 0).then_some(1 + fraction)?
    } else {
        0
    };
    let zone = rest.get(zone_at..)?;
    match zone {
        b"Z" | b"z" => Some(0),
        [sign @ (b'+' | b'-'), _, _, b':', _, _] => {
            let hours = digits(zone, 1, 2)?;
            let minutes = digits(zone, 4, 2)?;
            let secs = (hours < 24 && minutes < 60).then_some(hours * 3_600 + minutes * 60)?;
            Some(if *sign == b'-' { -secs } else { secs })
        }
        _ => None,
    }
}

const fn days_in_month(year: i64, month: i64) -> i64 {
    match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Days since 1970-01-01 (Howard Hinnant's `days_from_civil`).
const fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

#[cfg(test)]
mod tests {
    use super::parse_rfc3339;

    #[test]
    fn reads_utc_times() {
        assert_eq!(parse_rfc3339("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(parse_rfc3339("2026-12-13T06:00:00Z"), Some(1_797_141_600));
        assert_eq!(parse_rfc3339("2000-02-29T23:59:59Z"), Some(951_868_799));
    }

    #[test]
    fn reads_fractions_and_offsets() {
        let utc = parse_rfc3339("2026-12-13T06:00:00Z");
        assert_eq!(parse_rfc3339("2026-12-13T06:00:00.123Z"), utc);
        assert_eq!(parse_rfc3339("2026-12-13T01:00:00-05:00"), utc);
        assert_eq!(parse_rfc3339("2026-12-13T07:30:00.5+01:30"), utc);
    }

    #[test]
    fn refuses_bad_times() {
        for text in [
            "",
            "2026-12-13",
            "2026-12-13T06:00:00",
            "2026-13-01T00:00:00Z",
            "2026-02-29T00:00:00Z",
            "2026-12-13T24:00:00Z",
            "2026-12-13T06:00:00.Z",
            "2026-12-13T06:00:00+5:00",
            "2026/12/13T06:00:00Z",
        ] {
            assert_eq!(parse_rfc3339(text), None, "{text:?}");
        }
    }
}
