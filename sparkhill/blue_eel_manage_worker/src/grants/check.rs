//! The plain checks grants make: an email as typed, which scopes a kind
//! may hold, how long a grant lasts, and how scopes are kept.

use super::wire::{EXPERT_SECONDS, Kind, LONGEST_SECONDS, Scope};

/// An email as typed, trimmed and lower case, if it looks like one.
///
/// # Errors
///
/// The sentence Blue Eel shows when it doesn't.
pub fn email(typed: &str) -> Result<String, &'static str> {
    let email = typed.trim().to_lowercase();
    let mut parts = email.split('@');
    let ok = matches!(
        (parts.next(), parts.next(), parts.next()),
        (Some(user), Some(host), None)
            if !user.is_empty() && host.contains('.') && !host.starts_with('.') && !host.ends_with('.')
    ) && email.len() <= 254
        && !email.chars().any(|c| c.is_whitespace() || c.is_control());
    if ok {
        Ok(email)
    } else {
        Err("that doesn't look like an email address")
    }
}

/// `scopes`, sorted and without repeats, if someone may ask for them for
/// `kind`: at least one, `programs` and `sessions` for educators
/// only.
///
/// # Errors
///
/// What to fix, in plain words.
pub fn scopes(kind: Kind, scopes: &[Scope]) -> Result<Vec<Scope>, &'static str> {
    let mut sorted = scopes.to_vec();
    sorted.sort_unstable();
    sorted.dedup();
    if sorted.is_empty() {
        return Err("pick what to share: progress, drawings or both");
    }
    if kind == Kind::Expert && sorted.contains(&Scope::Programs) {
        return Err("only an educator can set a learner's programs");
    }
    if kind == Kind::Expert && sorted.contains(&Scope::Sessions) {
        return Err("only an educator can start a learner's practice");
    }
    Ok(sorted)
}

/// How scopes are kept: their names, comma separated.
#[must_use]
pub fn kept(scopes: &[Scope]) -> String {
    scopes
        .iter()
        .map(|s| name(*s))
        .collect::<Vec<_>>()
        .join(",")
}

/// Scopes as [`kept`] wrote them. A name it doesn't know is dropped.
#[must_use]
pub fn read(kept: &str) -> Vec<Scope> {
    kept.split(',')
        .filter_map(|s| match s {
            "progress" => Some(Scope::Progress),
            "drawings" => Some(Scope::Drawings),
            "programs" => Some(Scope::Programs),
            "sessions" => Some(Scope::Sessions),
            _ => None,
        })
        .collect()
}

fn name(scope: Scope) -> &'static str {
    match scope {
        Scope::Progress => "progress",
        Scope::Drawings => "drawings",
        Scope::Programs => "programs",
        Scope::Sessions => "sessions",
    }
}

/// A kind as it is kept.
#[must_use]
pub fn kind_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Expert => "expert",
        Kind::Educator => "educator",
    }
}

/// A kind as [`kind_name`] wrote it.
#[must_use]
pub fn kind(kept: &str) -> Option<Kind> {
    match kept {
        "expert" => Some(Kind::Expert),
        "educator" => Some(Kind::Educator),
        _ => None,
    }
}

/// When a grant of `kind` approved or renewed at `now` ends (decision 0006
/// item 5): an expert's 90 days on, an educator's at the start of the
/// next 1 August (UTC), the end of a US school year; never more than 12
/// months on.
#[must_use]
pub fn term(kind: Kind, now: u64) -> u64 {
    let end = match kind {
        Kind::Expert => now + EXPERT_SECONDS,
        Kind::Educator => {
            let (year, _, _) = civil(now);
            let this_year = august_first(year);
            if this_year > now {
                this_year
            } else {
                august_first(year + 1)
            }
        }
    };
    end.min(now + LONGEST_SECONDS)
}

/// Seconds since the Unix epoch at 1 August of `year`, 00:00 UTC.
fn august_first(year: i64) -> u64 {
    // Howard Hinnant's days_from_civil, for a month after February.
    let era = year.div_euclid(400);
    let yoe = year.rem_euclid(400);
    let doy = (153 * (8 - 3) + 2) / 5;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    u64::try_from(days * 86_400).unwrap_or(0)
}

/// The year, month and day of `seconds` since the Unix epoch.
fn civil(seconds: u64) -> (i64, i64, i64) {
    let days = i64::try_from(seconds / 86_400).unwrap_or(0) + 719_468;
    let era = days.div_euclid(146_097);
    let doe = days.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(month <= 2), month, day)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::guardians::zip::date;

    const DAY: u64 = 86_400;
    /// 2026-12-12, as every Worker test's `NOW`.
    const NOW: u64 = 1_797_033_600;

    #[test]
    fn an_expert_grant_lasts_90_days() {
        assert_eq!(term(Kind::Expert, NOW), NOW + 90 * DAY);
    }

    #[test]
    fn an_educator_grant_ends_at_the_next_school_year_end() {
        assert_eq!(date(term(Kind::Educator, NOW)), "2027-08-01");
        // Approved on 31 July, it runs to the next day; on 1 August, a
        // whole year, which is the longest any grant lasts.
        let july_31 = august_first(2027) - DAY;
        assert_eq!(term(Kind::Educator, july_31), august_first(2027));
        let august = august_first(2027);
        assert_eq!(term(Kind::Educator, august), august + LONGEST_SECONDS);
        assert_eq!(date(august), "2027-08-01");
    }

    #[test]
    fn scopes_are_sorted_and_programs_are_for_educators() {
        let mixed = [Scope::Drawings, Scope::Progress, Scope::Drawings];
        assert_eq!(
            scopes(Kind::Expert, &mixed),
            Ok(vec![Scope::Progress, Scope::Drawings])
        );
        assert!(scopes(Kind::Expert, &[]).is_err());
        assert!(scopes(Kind::Expert, &[Scope::Programs]).is_err());
        assert!(scopes(Kind::Educator, &[Scope::Programs]).is_ok());
        let all = [Scope::Programs, Scope::Progress, Scope::Drawings];
        let sorted = scopes(Kind::Educator, &all).unwrap();
        assert_eq!(read(&kept(&sorted)), sorted);
        assert_eq!(kept(&sorted), "progress,drawings,programs");
        assert_eq!(read("progress,unknown"), [Scope::Progress]);
    }

    #[test]
    fn emails_are_trimmed_lower_case_and_plausible() {
        assert_eq!(email(" Ana@Example.COM "), Ok("ana@example.com".into()));
        for bad in [
            "",
            "ana",
            "ana@",
            "@example.com",
            "a@b",
            "a b@c.d",
            "a@b@c.d",
            "a@.com",
        ] {
            assert!(email(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn kinds_read_back() {
        for k in [Kind::Expert, Kind::Educator] {
            assert_eq!(kind(kind_name(k)), Some(k));
        }
        assert_eq!(kind("admin"), None);
    }
}
