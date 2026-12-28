//! Modes: switches a domain expert sets for one learner, with no git
//! (decision 0018 in `standards/docs/decisions/`). Blue Eel declares seven,
//! all listed in `sparkhill_tracing::modes::DECLARED`: `tracing-check` and
//! `live-feedback` from the tracing accuracy plan
//! (`docs/plans/2026-12-tracing-accuracy.md`, design section 4), `font`,
//! `letters` (the lettering version, `v0`, `v1` or `v2`), `aligned` (the
//! letters stretched onto the guide lines), `look` (`look.rs`) and
//! `practice-screen` (the canvas or the Bevy screen, `bevy_js.rs`).
//!
//! Learners never sign in, so a mode is set on the device: an expert's
//! Practice lab shows every mode under "For domain experts"
//! (`experts/lab.rs`, sparkhill decision 0007 item 3), and a setup link
//! from the experts' pages sets them for a learner (`setup.rs`, sparkhill
//! decision 0004).
//! Either way the choice is kept in this browser's `localStorage` under
//! the learner's name ([`key_for`]). Nothing is sent anywhere (SPRK-006).

pub use sparkhill_tracing::check_mode::{CheckMode, ModeDeclaration, TRACING_CHECK};
pub use sparkhill_tracing::letters::{ALIGNED, LETTER_SET, LetterSet, Letters};
pub use sparkhill_tracing::modes::{DECLARED, LETTERS_FONT, LIVE_FEEDBACK, PRACTICE_SCREEN};

/// Every letters a font is built for: each set as drawn, then each set
/// aligned to the guide lines (the `aligned` mode).
#[cfg(test)]
pub fn every_letters() -> impl Iterator<Item = Letters> {
    LetterSet::ALL
        .into_iter()
        .map(Letters::of)
        .chain(LetterSet::ALL.into_iter().map(Letters::aligned))
}

/// The letters font's family name for `letters`, as the `@font-face`
/// rules in `public/assets/app.css` name them: one per set, and one per
/// set aligned to the guide lines. The fonts are built with it (`font.rs`).
#[cfg(test)]
pub fn letters_font_family(letters: Letters) -> &'static str {
    match (letters.set, letters.aligned) {
        (LetterSet::Traced, false) => "Blue Eel Letters",
        (LetterSet::Rigid, false) => "Blue Eel Letters Rigid",
        (LetterSet::Ideal, false) => "Blue Eel Letters Ideal",
        (LetterSet::Traced, true) => "Blue Eel Letters Aligned",
        (LetterSet::Rigid, true) => "Blue Eel Letters Rigid Aligned",
        (LetterSet::Ideal, true) => "Blue Eel Letters Ideal Aligned",
    }
}

/// The shell's class that puts `letters`' font in use, as
/// `public/assets/app.css` names them.
pub fn letters_font_class(letters: Letters) -> &'static str {
    match (letters.set, letters.aligned) {
        (LetterSet::Traced, false) => "letters-traced",
        (LetterSet::Rigid, false) => "letters-rigid",
        (LetterSet::Ideal, false) => "letters-ideal",
        (LetterSet::Traced, true) => "letters-traced-aligned",
        (LetterSet::Rigid, true) => "letters-rigid-aligned",
        (LetterSet::Ideal, true) => "letters-ideal-aligned",
    }
}

/// The modes an expert can choose from: every declared one, but for the
/// practice screen in the native app, which leaves the Bevy build out
/// (sparkhill decision 0009).
pub fn offered() -> impl Iterator<Item = &'static ModeDeclaration> {
    DECLARED
        .into_iter()
        .filter(|mode| !cfg!(feature = "native") || mode.key != PRACTICE_SCREEN.key)
}

/// The choice in `mode` that `saved` names, or the default for anything
/// else.
pub fn chosen(mode: &ModeDeclaration, saved: &str) -> &'static str {
    let saved = saved.trim();
    mode.choices
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case(saved))
        .map_or(mode.default, |(key, _)| key)
}

/// Whether `choice` (as saved for [`LIVE_FEEDBACK`]) turns live feedback on.
pub fn live_on(choice: &str) -> bool {
    choice.trim().eq_ignore_ascii_case("on")
}

/// What a picker shows for `choice` in `mode`: the choice itself, or for
/// the letters mode its version and name, such as `v0 (traced)` or
/// `v2 (latest)`.
pub fn choice_label(mode: &ModeDeclaration, choice: &str) -> String {
    if mode.key == LETTER_SET.key {
        LetterSet::parse(choice).label()
    } else {
        choice.to_string()
    }
}

/// `choice`'s description in `mode`, or "" for a choice it doesn't have.
pub fn choice_description(mode: &ModeDeclaration, choice: &str) -> &'static str {
    mode.choices
        .iter()
        .find(|(key, _)| *key == choice)
        .map_or("", |(_, what)| what)
}

/// `localStorage` key that holds `learner`'s choice for `mode`.
pub fn key_for(mode: &ModeDeclaration, learner: &str) -> String {
    format!("blueeel.mode.{}.{learner}", mode.key)
}

/// The call that returns `learner`'s saved choice for `mode`, or "" when
/// there is none or storage is blocked.
pub fn load_choice_js(mode: &ModeDeclaration, learner: &str) -> String {
    crate::device::local_get(&key_for(mode, learner))
}

/// The call that returns `learner`'s saved check mode choice.
pub fn load_js(learner: &str) -> String {
    load_choice_js(&TRACING_CHECK, learner)
}

/// The call that saves `choice` in `mode` for `learner`; the default is
/// removed, so a learner left on it keeps nothing.
pub fn save_choice_js(mode: &ModeDeclaration, learner: &str, choice: &str) -> String {
    let key = key_for(mode, learner);
    if choice == mode.default {
        crate::device::local_remove(&key)
    } else {
        crate::device::local_set(&key, choice)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn live_feedback_is_off_unless_chosen_and_kept_apart() {
        assert_eq!(LIVE_FEEDBACK.default, "off");
        assert!(live_on("on") && live_on(" On "));
        assert!(!live_on("") && !live_on("off") && !live_on("<script>"));
        let js = save_choice_js(&LIVE_FEEDBACK, "Ada", "on");
        assert!(js.contains(r#"["blueeel.mode.live-feedback.Ada","on"]"#));
        assert!(save_choice_js(&LIVE_FEEDBACK, "Ada", "off").contains(",null]"));
        assert_ne!(
            key_for(&LIVE_FEEDBACK, "Ada"),
            key_for(&TRACING_CHECK, "Ada")
        );
        for (key, _) in LIVE_FEEDBACK.choices {
            assert_ne!(choice_description(&LIVE_FEEDBACK, key), "");
        }
    }

    #[test]
    fn the_font_is_the_device_s_unless_chosen() {
        assert_eq!(chosen(&LETTERS_FONT, ""), "system");
        assert_eq!(chosen(&LETTERS_FONT, " Letters "), "letters");
        assert_eq!(chosen(&LETTERS_FONT, "<script>"), "system");
        assert!(
            save_choice_js(&LETTERS_FONT, "Ada", "letters")
                .contains(r#"["blueeel.mode.font.Ada","letters"]"#)
        );
        assert!(save_choice_js(&LETTERS_FONT, "Ada", "system").contains(",null]"));
    }

    #[test]
    fn the_letters_are_v0_unless_chosen() {
        assert_eq!(chosen(&LETTER_SET, ""), "v0");
        assert_eq!(chosen(&LETTER_SET, " V1 "), "v1");
        assert_eq!(LetterSet::parse("ideal").as_str(), "v2");
        assert_eq!(choice_label(&LETTER_SET, "v0"), "v0 (traced)");
        assert_eq!(choice_label(&LETTER_SET, "v2"), "v2 (latest)");
        assert_eq!(choice_label(&LIVE_FEEDBACK, "on"), "on");
        assert!(
            save_choice_js(&LETTER_SET, "Ada", "v1")
                .contains(r#"["blueeel.mode.letters.Ada","v1"]"#)
        );
        let families: std::collections::BTreeSet<&str> =
            every_letters().map(letters_font_family).collect();
        assert_eq!(families.len(), 6, "{families:?}");
        // Each set's class puts its own font in use.
        let css = include_str!("../public/assets/app.css");
        for letters in every_letters() {
            let rule = format!(
                ".shell.{} {{ font-family: '{}', var(--device-font); }}",
                letters_font_class(letters),
                letters_font_family(letters)
            );
            assert!(css.contains(&rule), "app.css has no {rule}");
        }
    }

    fn save_js(learner: &str, mode: CheckMode) -> String {
        save_choice_js(&TRACING_CHECK, learner, mode.as_str())
    }

    #[test]
    fn a_choice_stays_on_the_device_under_the_learner() {
        let js = save_js("Ada", CheckMode::Compare);
        assert!(js.contains(r#"["blueeel.mode.tracing-check.Ada","compare"]"#));
        assert!(save_js("Ada", CheckMode::Points).contains(",null]"));
        assert!(load_js("a\"b").contains(r#""blueeel.mode.tracing-check.a\"b""#));
        for js in [load_js("Ada"), save_js("Ada", CheckMode::Curves)] {
            assert!(!js.contains("fetch") && !js.contains("XMLHttpRequest"));
        }
    }
}
