//! Modes: switches a domain expert sets for one learner, with no git
//! (decision 0018 in `standards/docs/decisions/`). Blue Eel declares five:
//! `tracing-check` and `live-feedback` from the tracing accuracy plan
//! (`docs/plans/2026-12-tracing-accuracy.md`, design section 4), `font`,
//! `letters` (the lettering version, `v0`, `v1` or `v2`, in `sparkhill_tracing`)
//! and `aligned` (the letters stretched onto the guide lines).
//!
//! Decision 0018's flags service and Blue Eel's management app don't exist
//! yet, so for now a mode is set on the device: the settings panel shows
//! every mode under "For domain experts", and the choice is kept in this
//! browser's `localStorage` under the learner's name (`MODE_KEY`). Nothing
//! is sent anywhere (SPRK-006). Everything reads a mode through
//! [`load_js`] and [`CheckMode::parse`], so moving modes to the management
//! app later changes only those.

use crate::progress::js_string;

pub use sparkhill_tracing::check_mode::{CheckMode, ModeDeclaration, TRACING_CHECK};
pub use sparkhill_tracing::letters::{ALIGNED, LETTER_SET, LetterSet, Letters};

/// The live feedback mode (phase 9): whether the canvas shows a learner,
/// while they draw, that the ink has left the letter or is going the wrong
/// way along it.
pub const LIVE_FEEDBACK: ModeDeclaration = ModeDeclaration {
    key: "live-feedback",
    name: "While drawing",
    description: "Whether the canvas shows the learner, as they draw, that they have left the letter or are going the wrong way.",
    choices: &[
        ("off", "Nothing while drawing, as today"),
        (
            "on",
            "Ink that leaves the letter turns orange; going the wrong way, purple",
        ),
    ],
    default: "off",
};

/// The letters font's family name for `set`, as `index.html`'s
/// `@font-face` rules name them.
pub fn letters_font_family(set: LetterSet) -> &'static str {
    match set {
        LetterSet::Traced => "Blue Eel Letters",
        LetterSet::Rigid => "Blue Eel Letters Rigid",
        LetterSet::Ideal => "Blue Eel Letters Ideal",
    }
}

/// The font mode: whether Blue Eel's text uses the device's font or Blue
/// Eel's own letters font, built from the letter files (`src/font.rs`).
pub const LETTERS_FONT: ModeDeclaration = ModeDeclaration {
    key: "font",
    name: "Font",
    description: "Which font all of Blue Eel's words are shown in.",
    choices: &[
        ("system", "The device's own font, as today"),
        (
            "letters",
            "Blue Eel's own letters, the shapes the demonstration draws (from the letter set Letters picks)",
        ),
    ],
    default: "system",
};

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

/// JavaScript that returns `learner`'s saved choice for `mode`, or "" when
/// there is none or storage is blocked.
pub fn load_choice_js(mode: &ModeDeclaration, learner: &str) -> String {
    format!(
        "try {{ return localStorage.getItem({}) || ''; }} catch (e) {{ return ''; }}",
        js_string(&key_for(mode, learner))
    )
}

/// JavaScript that returns `learner`'s saved check mode choice.
pub fn load_js(learner: &str) -> String {
    load_choice_js(&TRACING_CHECK, learner)
}

/// JavaScript that saves `choice` in `mode` for `learner`; the default is
/// removed, so a learner left on it keeps nothing.
pub fn save_choice_js(mode: &ModeDeclaration, learner: &str, choice: &str) -> String {
    let key = js_string(&key_for(mode, learner));
    if choice == mode.default {
        format!("try {{ localStorage.removeItem({key}); }} catch (e) {{}}")
    } else {
        format!(
            "try {{ localStorage.setItem({key}, {}); }} catch (e) {{}}",
            js_string(choice)
        )
    }
}

/// JavaScript that saves the check mode `mode` for `learner`.
pub fn save_js(learner: &str, mode: CheckMode) -> String {
    save_choice_js(&TRACING_CHECK, learner, mode.as_str())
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
        assert!(js.contains(r#"localStorage.setItem("blueeel.mode.live-feedback.Ada", "on")"#));
        assert!(save_choice_js(&LIVE_FEEDBACK, "Ada", "off").contains("removeItem"));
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
                .contains(r#"localStorage.setItem("blueeel.mode.font.Ada", "letters")"#)
        );
        assert!(save_choice_js(&LETTERS_FONT, "Ada", "system").contains("removeItem"));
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
                .contains(r#"localStorage.setItem("blueeel.mode.letters.Ada", "v1")"#)
        );
        assert_ne!(
            letters_font_family(LetterSet::Traced),
            letters_font_family(LetterSet::Rigid)
        );
    }

    #[test]
    fn a_choice_stays_on_the_device_under_the_learner() {
        let js = save_js("Ada", CheckMode::Compare);
        assert!(
            js.contains(r#"localStorage.setItem("blueeel.mode.tracing-check.Ada", "compare")"#)
        );
        assert!(save_js("Ada", CheckMode::Points).contains("removeItem"));
        assert!(load_js("a\"b").contains(r#""blueeel.mode.tracing-check.a\"b""#));
        for js in [load_js("Ada"), save_js("Ada", CheckMode::Curves)] {
            assert!(!js.contains("fetch") && !js.contains("XMLHttpRequest"));
        }
    }
}
