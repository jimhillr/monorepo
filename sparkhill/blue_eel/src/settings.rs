//! The settings panel, behind the top-right button as on the live app:
//! Student (the learner's name), Sequence (the letters or words to
//! practice) and Technique.
//!
//! Each is kept in this browser's `localStorage`: the name under
//! `progress::LEARNER_KEY`, the technique under `technique::TECHNIQUE_KEY`
//! and the sequence under `SEQUENCE_KEY`. Nothing leaves the device, so the
//! live app's Upload Practice switch, which sends tracings to S3, is left
//! out (SPRK-006).
//!
//! While a learner session runs (`learner_session.rs`), its sequence and
//! technique are kept with the session instead, and read in place of the
//! device's own, so however the session ends the next person practices
//! what was saved here before it.

use crate::progress::{DEFAULT_LEARNER, LEARNER_KEY};
use crate::state::known_expressions;
use crate::technique::{TECHNIQUE_KEY, Technique};

/// `localStorage` key that holds the sequence as typed.
pub const SEQUENCE_KEY: &str = "blueeel.sequence";

/// The longest sequence kept, in characters.
const MAX_SEQUENCE: usize = 200;

/// What the settings panel holds.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Settings {
    /// The learner's name as typed ("" for the default learner).
    pub student: String,
    /// The letters and words to practice, as typed ("" for the whole course).
    pub sequence: String,
    pub technique: Technique,
    /// The learner a guardian's timed session names (their ID), while one
    /// runs on this device (`learner_session.rs`). Their practice is kept
    /// under it, whatever Student names.
    pub session: Option<String>,
}

impl Settings {
    /// The settings `load_js` returned, with defaults for anything missing.
    pub fn parse(loaded: &str) -> Settings {
        #[derive(serde::Deserialize)]
        struct Loaded {
            student: Option<String>,
            sequence: Option<String>,
            technique: Option<String>,
            session: Option<String>,
        }
        let Ok(loaded) = serde_json::from_str::<Loaded>(loaded) else {
            return Settings::default();
        };
        Settings {
            student: loaded.student.unwrap_or_default(),
            sequence: loaded.sequence.unwrap_or_default(),
            technique: Technique::parse(loaded.technique.as_deref().unwrap_or(""))
                .unwrap_or_default(),
            session: loaded.session.filter(|id| !id.trim().is_empty()),
        }
    }

    /// The call that saves these settings. A blank name or sequence is
    /// removed, so the default learner and the whole course come back.
    /// During a session the sequence and technique are saved for the
    /// session only.
    pub fn save_js(&self) -> String {
        let student = self.student.trim();
        let sequence: String = self.sequence.trim().chars().take(MAX_SEQUENCE).collect();
        let name = crate::progress::learner_name(student);
        let student = (LEARNER_KEY, (!student.is_empty()).then_some(name.as_str()));
        if self.session.is_some() {
            return crate::device::then(&[
                crate::device::local_write(&[student]),
                crate::device::call(
                    "settings.saveForSession",
                    (
                        crate::learner_session::STORAGE_KEY,
                        &sequence,
                        self.technique.as_str(),
                    ),
                ),
            ]);
        }
        crate::device::local_write(&[
            student,
            (
                SEQUENCE_KEY,
                (!sequence.is_empty()).then_some(sequence.as_str()),
            ),
            (TECHNIQUE_KEY, Some(self.technique.as_str())),
        ])
    }
}

/// The call that returns the saved settings as JSON
/// (`{"student": ..., "sequence": ..., "technique": ..., "session": ...}`),
/// with empty values when storage is blocked (private windows). `session`
/// is the learner of a guardian's session on this device that hasn't
/// ended, or `null`; while there is one, `sequence` and `technique` are the
/// session's.
pub fn load_js() -> String {
    crate::device::call(
        "settings.load",
        (
            LEARNER_KEY,
            SEQUENCE_KEY,
            TECHNIQUE_KEY,
            crate::learner_session::STORAGE_KEY,
        ),
    )
}

/// The learner the settings name: a running session's learner (so two
/// learners sharing a tablet never mix), the name typed, or the default
/// learner.
pub fn learner(settings: &Settings) -> String {
    if let Some(id) = &settings.session {
        crate::progress::session_learner(id)
    } else if settings.student.trim().is_empty() {
        DEFAULT_LEARNER.to_string()
    } else {
        crate::progress::learner_name(&settings.student)
    }
}

/// The part of `sequence` that `level` practices, or `None` when it has
/// none, so the level's own groups are used. Entries are split on commas
/// and spaces; single lowercase letters go to the letter level, single
/// capitals to the capital level, and longer entries to the word level.
/// Anything without a pattern is ignored, which `left_out.rs` says.
pub fn sequence_for_level(sequence: &str, level: &str) -> Option<Vec<String>> {
    let mut chosen = known_expressions(entries(sequence));
    chosen.retain(|expr| level_of(expr) == level);
    (!chosen.is_empty()).then_some(chosen)
}

/// What was typed as a sequence, entry by entry.
pub fn entries(sequence: &str) -> impl Iterator<Item = &str> {
    let split = sequence.split(|c: char| c == ',' || c.is_whitespace());
    split.filter(|entry| !entry.is_empty())
}

/// The level that practices `expr`, a letter or word with a pattern.
#[must_use]
pub fn level_of(expr: &str) -> &'static str {
    if expr.chars().count() > 1 {
        "word"
    } else if expr.chars().all(|c| c.is_ascii_uppercase()) {
        "capital"
    } else {
        "letter"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn a_sequence_is_split_between_the_levels() {
        let typed = "b, d hi,T fun ,B";
        assert_eq!(
            sequence_for_level(typed, "letter"),
            Some(strings(&["b", "d"]))
        );
        assert_eq!(
            sequence_for_level(typed, "word"),
            Some(strings(&["hi", "fun"]))
        );
        assert_eq!(
            sequence_for_level(typed, "capital"),
            Some(strings(&["T", "B"]))
        );
    }

    #[test]
    fn a_level_the_sequence_leaves_out_practices_its_own_groups() {
        assert_eq!(sequence_for_level("", "letter"), None);
        assert_eq!(sequence_for_level("b, c", "word"), None);
        assert_eq!(sequence_for_level("hi", "capital"), None);
    }

    #[test]
    fn a_sequence_ignores_repeats_and_anything_without_a_pattern() {
        assert_eq!(
            sequence_for_level("b,b, 3, é, <x>, c", "letter"),
            Some(strings(&["b", "c"]))
        );
        assert_eq!(sequence_for_level("1, !, ??", "letter"), None);
    }

    #[test]
    fn missing_or_bad_settings_are_the_defaults() {
        assert_eq!(Settings::parse("garbage"), Settings::default());
        assert_eq!(Settings::parse("{}"), Settings::default());
        let settings =
            Settings::parse(r#"{"student":"Ada","sequence":"b, c","technique":"Pattern"}"#);
        assert_eq!(settings.student, "Ada");
        assert_eq!(settings.sequence, "b, c");
        assert_eq!(settings.technique, Technique::Pattern);
        assert_eq!(
            Settings::parse(r#"{"technique":"<script>"}"#).technique,
            Technique::Tracing
        );
    }

    #[test]
    fn a_blank_name_is_the_default_learner() {
        assert_eq!(learner(&Settings::default()), DEFAULT_LEARNER);
        let ada = Settings {
            student: " Ada ".to_string(),
            ..Settings::default()
        };
        assert_eq!(learner(&ada), "Ada");
    }

    #[test]
    fn a_running_session_keeps_practice_under_its_learner() {
        let loaded = Settings::parse(r#"{"student":"Ada","session":"l1"}"#);
        assert_eq!(loaded.student, "Ada");
        assert_eq!(learner(&loaded), "@l1");
        let other = Settings::parse(r#"{"student":"Ada","session":"l2"}"#);
        assert_ne!(learner(&loaded), learner(&other));
        // No session, or an empty one: the name typed, as before.
        assert_eq!(
            learner(&Settings::parse(r#"{"student":"Ada","session":null}"#)),
            "Ada"
        );
        assert_eq!(
            learner(&Settings::parse(r#"{"student":"Ada","session":" "}"#)),
            "Ada"
        );
        let js = load_js();
        assert!(js.contains(r#""settings.load""#));
        assert!(js.contains(r#""blueeel.learner_session""#));
    }

    #[test]
    fn saving_stays_on_the_device_and_quotes_safely() {
        let settings = Settings {
            student: "a'); alert(1); ('".to_string(),
            sequence: "b, c".to_string(),
            technique: Technique::Freeform,
            session: None,
        };
        let js = settings.save_js();
        // A name is an argument of the call, never code.
        assert_eq!(
            js,
            r#"[["store.write","local",[["blueeel.learner","a'); alert(1); ('"],["blueeel.sequence","b, c"],["blueeel.technique","Freeform"]]]]"#
        );
    }

    #[test]
    fn a_session_s_letters_are_kept_with_it_not_as_the_device_s() {
        let settings = Settings {
            student: "Ada".to_string(),
            sequence: " b, d ".to_string(),
            technique: Technique::Pattern,
            session: Some("l1".to_string()),
        };
        assert_eq!(
            settings.save_js(),
            r#"[["store.write","local",[["blueeel.learner","Ada"]]],["settings.saveForSession","blueeel.learner_session","b, d","Pattern"]]"#
        );
    }

    #[test]
    fn a_blank_name_or_sequence_is_removed() {
        let js = Settings::default().save_js();
        assert!(js.contains(r#"["blueeel.learner",null]"#));
        assert!(js.contains(r#"["blueeel.sequence",null]"#));
    }

    #[test]
    fn a_long_sequence_is_cut_short() {
        let settings = Settings {
            sequence: "b,".repeat(500),
            ..Settings::default()
        };
        let js = settings.save_js();
        let saved = js
            .split(r#"["blueeel.sequence",""#)
            .nth(1)
            .and_then(|rest| rest.split('"').next())
            .expect("the sequence is saved");
        assert_eq!(saved.chars().count(), MAX_SEQUENCE);
    }
}
