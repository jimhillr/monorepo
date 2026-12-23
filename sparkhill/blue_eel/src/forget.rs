//! Forgetting a learner on this device: **Forget this learner** on the
//! Practice settings page (`components/settings_form.rs`) removes the
//! learner's name and everything Blue Eel keeps under it in this browser's
//! `localStorage`, so a shared classroom or family tablet doesn't keep a
//! child's name and practice for good.
//!
//! What is kept per learner, and so removed:
//!
//! - `blueeel.progress.<level>.<learner>` and `...#<sequence>` (`progress.rs`)
//! - `blueeel.place.<learner>` (`place.rs`)
//! - `blueeel.mode.<mode>.<learner>` (`modes.rs`)
//! - `blueeel.share.<learner>`, a key decision 0005's retired device
//!   sharing kept
//! - `blueeel.learner`, when it names this learner (`progress::LEARNER_KEY`)
//!
//! A signed-in learner's data on Blue Eel's server, and anything a
//! guardian shared with an expert, is separate: the guardian sees and
//! deletes it on the learner's Data page and under Sharing (sparkhill
//! rights phases 2 and 3).

use crate::progress::LEARNER_KEY;

/// Whether `key` holds something of `learner`'s. [`forget_js`] runs the
/// same test in the browser.
#[cfg(test)]
#[must_use]
pub fn belongs(key: &str, learner: &str) -> bool {
    if key == format!("blueeel.place.{learner}") || key == format!("blueeel.share.{learner}") {
        return true;
    }
    for prefix in ["blueeel.progress.", "blueeel.mode."] {
        let Some(rest) = key.strip_prefix(prefix) else {
            continue;
        };
        let Some((_, who)) = rest.split_once('.') else {
            continue;
        };
        // A sequence's progress is kept as `<learner>#<sequence>`.
        if who == learner
            || (prefix == "blueeel.progress."
                && who
                    .strip_prefix(learner)
                    .is_some_and(|s| s.starts_with('#')))
        {
            return true;
        }
    }
    false
}

/// The call that removes every key [`belongs`] to `learner`, and the
/// saved name when it is theirs, and returns how many keys it removed
/// (`forget.learner` in `device.js`).
#[must_use]
pub fn forget_js(learner: &str) -> String {
    crate::device::call("forget.learner", (learner, LEARNER_KEY))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_kept_for_a_learner_belongs_to_them() {
        for key in [
            "blueeel.progress.letter.Ada",
            "blueeel.progress.word.Ada#hi,fun",
            "blueeel.place.Ada",
            "blueeel.mode.tracing-check.Ada",
            "blueeel.mode.live-feedback.Ada",
            "blueeel.share.Ada",
        ] {
            assert!(belongs(key, "Ada"), "{key}");
        }
    }

    #[test]
    fn other_learners_and_device_settings_are_kept() {
        for key in [
            "blueeel.progress.letter.Adam",
            "blueeel.progress.letter.Bo",
            "blueeel.place.Ad",
            "blueeel.place.Adam",
            "blueeel.mode.tracing-check.Adam",
            "blueeel.share.Ada Lovelace",
            "blueeel.learner",
            "blueeel.technique",
            "blueeel.sequence",
            "blueeel.role",
            "blueeel.start-here",
            "blueeel.learner_session",
            "blueeel.progress.letter.@ada-id",
        ] {
            assert!(!belongs(key, "Ada"), "{key}");
        }
    }

    #[test]
    fn a_name_with_dots_or_quotes_is_matched_whole() {
        assert!(belongs("blueeel.progress.letter.A. O'Brien", "A. O'Brien"));
        assert!(belongs("blueeel.mode.font.A. O'Brien", "A. O'Brien"));
        assert!(!belongs("blueeel.progress.letter.A. O'Brien", "O'Brien"));
        let js = forget_js("O'Brien \"Bo\"");
        assert_eq!(
            js,
            r#"[["forget.learner","O'Brien \"Bo\"","blueeel.learner"]]"#
        );
    }

    #[test]
    fn the_saved_name_goes_only_when_it_is_theirs() {
        // device.js removes the saved name only when it is the learner's.
        let device = include_str!("device.js");
        let forget = &device[device.find("'forget.learner'").unwrap_or(0)..];
        assert!(
            forget.contains(
                "if (localStorage.getItem(currentKey) === learner) keys.push(currentKey);"
            )
        );
        assert!(forget_js("Ada").contains(r#""blueeel.learner""#));
    }
}
