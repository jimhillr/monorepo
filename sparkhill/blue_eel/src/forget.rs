//! Forgetting a learner on this device: **Forget this learner** on the
//! Practice settings page (`components/settings_form.rs`) removes the
//! learner's name and everything Blue Eel keeps under it in this browser's
//! `localStorage`, so a shared classroom or family tablet doesn't keep a
//! child's name and practice for good.
//!
//! A guardian's learner is kept under `@<their ID>` instead of a name
//! (`progress::session_learner`). Deleting them on Data or with the account
//! removes the same keys from the tablet in use ([`deleted_js`]), and
//! **Clear from this tablet** on Data does it without deleting them
//! ([`clear_js`]). A class's learner is kept the same way: taking one out
//! or ending the school on My class removes those it deletes
//! (`schools::deletes`), and **Clear from this tablet** is beside each. So
//! does deleting the account of a school's only teacher
//! (`schools::deleted_with_account`).
//! Blue Eel can't reach any other tablet.
//!
//! What is kept per learner, and so removed:
//!
//! - `blueeel.progress.<level>.<learner>` and `...#<sequence>` (`progress.rs`)
//! - `blueeel.place.<learner>` (`place.rs`)
//! - `blueeel.mode.<mode>.<learner>` (`modes.rs`)
//! - `blueeel.share.<learner>`, a key decision 0005's retired device
//!   sharing kept
//! - `blueeel.session_choices.@<id>`, a guardian's last choices for the
//!   learner's session (`pages/start_session.rs`)
//! - `blueeel.learner`, when it names this learner (`progress::LEARNER_KEY`)
//!
//! A signed-in learner's data on Blue Eel's server, and anything a
//! guardian shared with an expert, is separate: the guardian sees and
//! deletes it on the learner's Data page and under Sharing (sparkhill
//! rights phases 2 and 3).

use crate::guardian_mode::wire::LearnerProfile;
use crate::learner_session::{Phase, STORAGE_KEY};
use crate::progress::{LEARNER_KEY, session_learner};

/// Whether `key` holds something of `learner`'s. [`forget_js`] runs the
/// same test in the browser.
#[cfg(test)]
#[must_use]
pub fn belongs(key: &str, learner: &str) -> bool {
    for prefix in [
        "blueeel.place.",
        "blueeel.share.",
        "blueeel.session_choices.",
    ] {
        if key.strip_prefix(prefix) == Some(learner) {
            return true;
        }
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

/// The call that removes everything this tablet keeps for the guardian's
/// learner with ID `id`, and returns how many keys it removed.
#[must_use]
pub fn clear_js(id: &str) -> String {
    forget_js(&session_learner(id))
}

/// The call for the learners with `ids`, just deleted: everything this
/// tablet keeps for each of them, and the session in `phase` when it is
/// one of theirs, so nothing goes on practicing as them. `None` when there
/// is nothing to clear.
#[must_use]
pub fn deleted_js(ids: &[String], phase: &Phase) -> Option<String> {
    let mut calls: Vec<String> = ids.iter().map(|id| clear_js(id)).collect();
    if runs_for(ids, phase) {
        calls.push(crate::device::local_remove(STORAGE_KEY));
    }
    (!calls.is_empty()).then(|| crate::device::then(&calls))
}

/// Whether the session in `phase` is for one of the learners with `ids`.
#[must_use]
pub fn runs_for(ids: &[String], phase: &Phase) -> bool {
    phase.session().is_some_and(|s| ids.contains(&s.learner))
}

/// The IDs of the `learners` that deleting their guardian's account
/// deletes: those nobody else looks after.
#[must_use]
pub fn deleted_with_account(learners: &[LearnerProfile]) -> Vec<String> {
    learners
        .iter()
        .filter(|l| l.guardians <= 1)
        .map(|l| l.id.clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::learner_session::Session;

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
            "blueeel.session_choices.@Ada",
            "blueeel.progress.letter.@ada-id",
        ] {
            assert!(!belongs(key, "Ada"), "{key}");
        }
    }

    #[test]
    fn a_guardians_learner_is_kept_under_their_id() {
        let ada = session_learner("ada-id");
        for key in [
            "blueeel.progress.letter.@ada-id",
            "blueeel.progress.word.@ada-id#hi,fun",
            "blueeel.place.@ada-id",
            "blueeel.mode.tracing-check.@ada-id",
            &crate::pages::start_session::choices_key("ada-id"),
        ] {
            assert!(belongs(key, &ada), "{key}");
            assert!(!belongs(key, "ada-id"), "{key}");
            assert!(!belongs(key, "@ada"), "{key}");
        }
        assert_eq!(
            clear_js("ada-id"),
            r#"[["forget.learner","@ada-id","blueeel.learner"]]"#
        );
        // device.js tests the same keys.
        let device = include_str!("device.js");
        assert!(
            device.contains("['blueeel.place.', 'blueeel.share.', 'blueeel.session_choices.']")
        );
    }

    #[test]
    fn a_deleted_learners_session_goes_too_and_nobody_elses() {
        let phase = Phase::Unlocked {
            session: Session {
                learner: "l1".into(),
                nickname: "Robin".into(),
                avatar: "otter".into(),
                ends_at: 1,
                shares: false,
                drawings: false,
                school: false,
            },
            token: "t".into(),
        };
        let gone = |ids: &[&str]| {
            let ids: Vec<String> = ids.iter().map(ToString::to_string).collect();
            deleted_js(&ids, &phase)
        };
        assert_eq!(gone(&[]), None);
        let theirs = gone(&["l2", "l1"]).unwrap_or_default();
        assert!(theirs.contains(r#""@l1""#) && theirs.contains(r#""@l2""#));
        assert!(theirs.contains(STORAGE_KEY), "{theirs}");
        let others = gone(&["l2"]).unwrap_or_default();
        assert!(!others.contains(STORAGE_KEY), "{others}");
    }

    #[test]
    fn a_learner_with_another_guardian_outlives_the_account() {
        let learner = |id: &str, guardians| LearnerProfile {
            id: id.into(),
            nickname: id.into(),
            avatar: "otter".into(),
            consent_level: 0,
            guardians,
            paused: false,
        };
        let family = [learner("mine", 1), learner("ours", 2)];
        assert_eq!(deleted_with_account(&family), ["mine"]);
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
