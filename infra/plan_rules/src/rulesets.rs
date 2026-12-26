//! Whether a GitHub ruleset was edited after the last apply. GitHub shows a
//! ruleset's bypass list only to a token that can write it, so no plan shows
//! a bypass someone added by hand; GitHub does say when each ruleset last
//! changed. `tofu.sh` compares the same way on GitHub Actions.

use serde_json::Value;

/// A ruleset as GitHub's list gives it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Ruleset {
    pub name: String,
    /// RFC 3339, with GitHub's own zone offset.
    #[serde(default)]
    pub updated_at: String,
}

/// The first ruleset `stack` (the `github` stack's `main.tf.json`) manages
/// that was edited after `applied`, when its state was last written.
///
/// # Errors
///
/// When it can't tell: the stack names no ruleset, GitHub lists none by one
/// of its names, or a time can't be read. Never treat that as "not edited".
pub fn edited_since(
    stack: &Value,
    live: &[Ruleset],
    applied: &str,
) -> Result<Option<String>, String> {
    let since = epoch_secs(applied).ok_or("the state has no time for the last apply")?;
    let names: Vec<&str> = stack
        .pointer("/resource/github_repository_ruleset")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
        .filter_map(|(_, ruleset)| ruleset.get("name").and_then(Value::as_str))
        .collect();
    if names.is_empty() {
        return Err("the stack names no ruleset".into());
    }
    let mut edited = None;
    for name in names {
        let at = live
            .iter()
            .find(|ruleset| ruleset.name == name)
            .and_then(|ruleset| epoch_secs(&ruleset.updated_at))
            .ok_or_else(|| format!("GitHub gave no edit time for {name:?}"))?;
        if at > since && edited.is_none() {
            edited = Some(name.to_string());
        }
    }
    Ok(edited)
}

/// Unix seconds of an RFC 3339 time, with `Z` or an offset; a fraction of a
/// second is dropped.
fn epoch_secs(text: &str) -> Option<i64> {
    if !text.is_ascii() || text.len() < 20 {
        return None;
    }
    let bytes = text.as_bytes();
    let number = |from: usize, to: usize| -> Option<i64> {
        let digits = text.get(from..to)?;
        digits
            .bytes()
            .all(|b| b.is_ascii_digit())
            .then(|| digits.parse().ok())?
    };
    let marks = [(4, b'-'), (7, b'-'), (13, b':'), (16, b':')];
    if marks.iter().any(|(at, mark)| bytes[*at] != *mark) || !matches!(bytes[10], b'T' | b' ') {
        return None;
    }
    let (year, month, day) = (number(0, 4)?, number(5, 7)?, number(8, 10)?);
    let (hour, minute, second) = (number(11, 13)?, number(14, 16)?, number(17, 19)?);
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) || hour > 23 || minute > 59 {
        return None;
    }
    let mut zone = &text[19..];
    if let Some(fraction) = zone.strip_prefix('.') {
        zone = fraction.trim_start_matches(|c: char| c.is_ascii_digit());
    }
    let offset = if zone == "Z" {
        0
    } else {
        let sign = match zone.as_bytes().first()? {
            b'+' => 1,
            b'-' => -1,
            _ => return None,
        };
        let (hours, minutes) = zone[1..].split_once(':')?;
        sign * (hours.parse::<i64>().ok()? * 3600 + minutes.parse::<i64>().ok()? * 60)
    };
    // Howard Hinnant's days_from_civil.
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let days = era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468;
    Some(days * 86_400 + hour * 3600 + minute * 60 + second - offset)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn stack() -> Value {
        json!({ "resource": { "github_repository_ruleset": {
            "ci": { "name": "CI" }, "main": { "name": "Main" }
        } } })
    }

    fn live(ci: &str, main: &str) -> Vec<Ruleset> {
        [("CI", ci), ("Main", main), ("By hand", "")]
            .map(|(name, at)| Ruleset {
                name: name.into(),
                updated_at: at.into(),
            })
            .into()
    }

    #[test]
    fn times_are_read_with_their_offset() {
        assert_eq!(epoch_secs("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(epoch_secs("2000-02-29T00:00:00.123Z"), Some(951_782_400));
        assert_eq!(epoch_secs("2000-02-28T19:00:00.5-05:00"), Some(951_782_400));
        assert_eq!(epoch_secs("2000-02-29T05:30:00+05:30"), Some(951_782_400));
        for bad in [
            "",
            "2000-02-29",
            "2000-02-29T00:00:00",
            "2000-13-01T00:00:00Z",
            "2000-02-29T00:00:00 UTC",
            "20x0-02-29T00:00:00Z",
        ] {
            assert_eq!(epoch_secs(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn an_edit_after_the_last_apply_is_named() {
        let applied = "2026-12-20T10:00:00Z";
        let before = "2026-12-20T01:59:59.000-08:00";
        let after = "2026-12-20T02:00:01.000-08:00";
        assert_eq!(
            edited_since(&stack(), &live(before, before), applied),
            Ok(None)
        );
        assert_eq!(
            edited_since(&stack(), &live(before, after), applied),
            Ok(Some("Main".into()))
        );
    }

    #[test]
    fn not_knowing_is_never_not_edited() {
        let at = "2026-12-20T10:00:00Z";
        assert!(edited_since(&json!({}), &live(at, at), at).is_err());
        assert!(edited_since(&stack(), &[], at).is_err());
        assert!(edited_since(&stack(), &live(at, "soon"), at).is_err());
        assert!(edited_since(&stack(), &live(at, at), "").is_err());
    }
}
