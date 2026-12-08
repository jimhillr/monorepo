//! Just enough date handling for CI timestamps (RFC 3339 in UTC, as both
//! forges give them), so `chores` needs no date crate.

/// Seconds since 1970 for `2026-12-06T21:24:49Z`, with optional fractional
/// seconds and a `Z` or `+00:00` offset. Other offsets are applied.
pub fn epoch(s: &str) -> Option<i64> {
    let (date, rest) = s.split_once('T')?;
    let mut d = date.split('-').map(str::parse::<i64>);
    let (year, month, day) = (d.next()?.ok()?, d.next()?.ok()?, d.next()?.ok()?);
    let (clock, offset) = split_offset(rest)?;
    let mut parts = clock.split(':');
    let hour: i64 = parts.next()?.parse().ok()?;
    let minute: i64 = parts.next()?.parse().ok()?;
    let second: i64 = parts.next()?.split('.').next()?.parse().ok()?;
    Some(days_from_civil(year, month, day) * 86_400 + hour * 3600 + minute * 60 + second - offset)
}

fn split_offset(rest: &str) -> Option<(&str, i64)> {
    if let Some(clock) = rest.strip_suffix('Z') {
        return Some((clock, 0));
    }
    let at = rest.rfind(['+', '-'])?;
    let (clock, off) = rest.split_at(at);
    let sign = if off.starts_with('-') { -1 } else { 1 };
    let mut hm = off[1..].split(':');
    let h: i64 = hm.next()?.parse().ok()?;
    let m: i64 = hm.next().unwrap_or("0").parse().ok()?;
    Some((clock, sign * (h * 3600 + m * 60)))
}

/// Days since 1970-01-01 (Howard Hinnant's algorithm).
pub fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// `YYYY-MM-DD` for days since 1970-01-01.
pub fn civil(days: i64) -> String {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

/// Days since 1970 for `YYYY-MM-DD`.
#[cfg(test)]
pub fn parse_day(s: &str) -> Option<i64> {
    epoch(&format!("{s}T00:00:00Z")).map(|e| e.div_euclid(86_400))
}

/// The Monday that starts the week holding `epoch`, as `YYYY-MM-DD`.
pub fn week_of(epoch: i64) -> String {
    let days = epoch.div_euclid(86_400);
    // 1970-01-01 was a Thursday: Monday is weekday 0.
    civil(days - (days + 3).rem_euclid(7))
}

/// Today, as days since 1970.
pub fn today() -> i64 {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    i64::try_from(secs / 86_400).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_forge_timestamps() {
        assert_eq!(epoch("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(epoch("2026-12-06T21:24:49Z"), Some(1_796_592_289));
        assert_eq!(epoch("2026-12-06T21:24:49.512Z"), Some(1_796_592_289));
        assert_eq!(epoch("2026-12-06T22:24:49.512+01:00"), Some(1_796_592_289));
        assert_eq!(epoch("nonsense"), None);
    }

    #[test]
    fn days_round_trip_and_weeks_start_monday() {
        let d = parse_day("2026-12-06").unwrap();
        assert_eq!(civil(d), "2026-12-06");
        // 2026-12-06 is a Sunday; its week started Monday 2026-11-30.
        assert_eq!(week_of(d * 86_400 + 10), "2026-11-30");
        assert_eq!(
            week_of(parse_day("2026-11-30").unwrap() * 86_400),
            "2026-11-30"
        );
    }
}
