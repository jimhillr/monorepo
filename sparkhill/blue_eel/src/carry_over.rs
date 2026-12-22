//! Bringing a guest's practice over to a guardian's new learner
//! (sparkhill decision 0008 item 5). A family that tried Blue Eel before
//! making an account has practice on the device under a typed name (or
//! [`DEFAULT_LEARNER`] when none was typed). **Set up your family** offers
//! to copy it to the learner the guardian adds, whose practice is kept
//! under `@<their ID>` (`progress::session_learner`). It is a copy on this
//! device: nothing is sent, and the guest's own keys stay until someone
//! forgets them (`forget.rs`).
//!
//! What is copied is what `forget.rs` lists for a learner, less sharing:
//!
//! - `blueeel.progress.<level>.<name>` and `...#<sequence>` (`progress.rs`)
//! - `blueeel.place.<name>` (`place.rs`)
//! - `blueeel.mode.<mode>.<name>` (`modes.rs`)
//!
//! `blueeel.share.<name>` is never copied: sharing is approved per learner
//! by a guardian (decision 0006), so a guest's sharing key stays theirs.
//! A key the new learner already has is never overwritten.

#[cfg(test)]
use crate::progress::DEFAULT_LEARNER;
use crate::progress::{SESSION_LEARNER, session_learner};

/// The guest name a `key` keeps practice for, if it is a guest's progress
/// or place. Session learners (`@<id>`) aren't guests. [`names_js`] runs
/// the same test in the browser.
#[cfg(test)]
#[must_use]
pub fn guest_of(key: &str) -> Option<String> {
    let name = if let Some(name) = key.strip_prefix("blueeel.place.") {
        name.to_owned()
    } else {
        let rest = key.strip_prefix("blueeel.progress.")?;
        let (_, who) = rest.split_once('.')?;
        who.split('#').next().unwrap_or_default().to_owned()
    };
    (!name.is_empty() && !name.starts_with(SESSION_LEARNER)).then_some(name)
}

/// The call that returns, as a JSON array, every guest name with
/// practice on this device, sorted, each once (`carry.names` in
/// `device.js`).
#[must_use]
pub fn names_js() -> String {
    crate::device::call("carry.names", SESSION_LEARNER.to_string())
}

/// The names [`names_js`] returned; none when it returned nothing usable.
#[must_use]
pub fn parse_names(returned: &str) -> Vec<String> {
    serde_json::from_str::<Vec<String>>(returned)
        .unwrap_or_default()
        .into_iter()
        .filter(|n| !n.is_empty() && !n.starts_with(SESSION_LEARNER))
        .collect()
}

/// How the page names a guest: the name typed in Practice settings, or a
/// plain phrase for practice done with no name typed.
#[must_use]
pub fn label(name: &str) -> String {
    if name == crate::progress::DEFAULT_LEARNER {
        "Practice with no name typed".to_owned()
    } else {
        format!("{name}'s practice")
    }
}

/// The key `key` becomes when `from`'s practice is copied to the learner
/// with ID `to`, if `key` is one of `from`'s that is copied.
/// [`copy_js`] runs the same test in the browser.
#[cfg(test)]
#[must_use]
pub fn copied_key(key: &str, from: &str, to: &str) -> Option<String> {
    let learner = session_learner(to);
    if key == format!("blueeel.place.{from}") {
        return Some(format!("blueeel.place.{learner}"));
    }
    for prefix in ["blueeel.progress.", "blueeel.mode."] {
        let Some(rest) = key.strip_prefix(prefix) else {
            continue;
        };
        let Some((what, who)) = rest.split_once('.') else {
            continue;
        };
        if who == from {
            return Some(format!("{prefix}{what}.{learner}"));
        }
        if prefix == "blueeel.progress."
            && let Some(sequence) = who.strip_prefix(from).and_then(|s| s.strip_prefix('#'))
        {
            return Some(format!("{prefix}{what}.{learner}#{sequence}"));
        }
    }
    None
}

/// The call that copies `from`'s practice to the learner with ID `to`,
/// never over a key they already have, and returns how many keys it
/// copied (`carry.copy` in `device.js`, which [`copied_key`] mirrors).
#[must_use]
pub fn copy_js(from: &str, to: &str) -> String {
    crate::device::call("carry.copy", (from, session_learner(to)))
}

/// Which guest's practice the third step brings over before the guardian
/// picks: the only one there is, or none when there are several, so a
/// shared tablet never hands one child's practice to another by default.
#[must_use]
pub fn preselected(names: &[String]) -> Option<String> {
    match names {
        [only] => Some(only.clone()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::forget;

    #[test]
    fn guest_practice_is_found_by_name_and_sessions_are_not_guests() {
        assert_eq!(
            guest_of("blueeel.progress.letter.Ada").as_deref(),
            Some("Ada")
        );
        assert_eq!(
            guest_of("blueeel.progress.word.Ada#hi,fun").as_deref(),
            Some("Ada")
        );
        assert_eq!(
            guest_of("blueeel.place.A. O'Brien").as_deref(),
            Some("A. O'Brien")
        );
        assert_eq!(
            guest_of("blueeel.progress.letter.Standard").as_deref(),
            Some(DEFAULT_LEARNER)
        );
        for key in [
            "blueeel.progress.letter.@l1",
            "blueeel.place.@l1",
            "blueeel.mode.font.Ada",
            "blueeel.share.Ada",
            "blueeel.learner",
            "blueeel.learner_session",
        ] {
            assert_eq!(guest_of(key), None, "{key}");
        }
    }

    #[test]
    fn every_kept_key_but_sharing_is_copied_under_the_new_learner() {
        for (key, copied) in [
            ("blueeel.progress.letter.Ada", "blueeel.progress.letter.@l1"),
            (
                "blueeel.progress.word.Ada#hi,fun",
                "blueeel.progress.word.@l1#hi,fun",
            ),
            ("blueeel.place.Ada", "blueeel.place.@l1"),
            (
                "blueeel.mode.tracing-check.Ada",
                "blueeel.mode.tracing-check.@l1",
            ),
        ] {
            assert!(forget::belongs(key, "Ada"), "{key} is Ada's");
            assert_eq!(copied_key(key, "Ada", "l1").as_deref(), Some(copied));
        }
        assert!(forget::belongs("blueeel.share.Ada", "Ada"));
        assert_eq!(copied_key("blueeel.share.Ada", "Ada", "l1"), None);
    }

    #[test]
    fn other_guests_keys_stay_where_they_are() {
        for key in [
            "blueeel.progress.letter.Adam",
            "blueeel.place.Ad",
            "blueeel.mode.font.Bo",
            "blueeel.learner",
            "blueeel.technique",
        ] {
            assert_eq!(copied_key(key, "Ada", "l1"), None, "{key}");
        }
    }

    #[test]
    fn the_scripts_quote_names_and_never_overwrite() {
        let js = copy_js("O'Brien \"Bo\"", "l1");
        assert_eq!(js, r#"[["carry.copy","O'Brien \"Bo\"","@l1"]]"#);
        assert_eq!(names_js(), r#"[["carry.names","@"]]"#);
        let device = include_str!("device.js");
        let copy = &device[device.find("'carry.copy'").unwrap_or(0)..];
        assert!(copy.contains("if (localStorage.getItem(next) !== null) continue;"));
        assert!(!copy[..copy.find("'forget.learner'").unwrap_or(copy.len())].contains("fetch"));
    }

    #[test]
    fn only_a_single_guest_is_picked_before_the_guardian_chooses() {
        assert_eq!(preselected(&[]), None);
        assert_eq!(preselected(&["Ada".into()]).as_deref(), Some("Ada"));
        assert_eq!(preselected(&["Ada".into(), "Bo".into()]), None);
        assert_eq!(parse_names(r#"["Ada","@l1",""]"#), vec!["Ada".to_owned()]);
        assert!(parse_names("nope").is_empty());
        assert_eq!(label(DEFAULT_LEARNER), "Practice with no name typed");
        assert_eq!(label("Ada"), "Ada's practice");
    }
}
