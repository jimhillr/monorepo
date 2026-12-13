//! Every mode Blue Eel declares (decision 0018), in one list, so the
//! management app's Learner setup page offers exactly the modes Blue Eel
//! reads (sparkhill decision 0004). The tracing ones live beside what they
//! switch (`check_mode.rs`, `letters/set.rs`); the ones about how Blue Eel
//! shows things are here, since both apps need their declarations but
//! neither needs more than that.

pub use crate::check_mode::{ModeDeclaration, TRACING_CHECK};
pub use crate::letters::{ALIGNED, LETTER_SET};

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

/// The font mode: whether Blue Eel's text uses the device's font or Blue
/// Eel's own letters font, built from the letter files.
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

/// The look mode's declaration: Blue Eel's own look or the jimhillr design
/// system (`../blue_eel/src/look.rs` applies it).
pub const LOOK: ModeDeclaration = ModeDeclaration {
    key: "look",
    name: "Look",
    description: "How Blue Eel's pages look; a new choice shows at once.",
    choices: &[
        ("classic", "Blue Eel's own colors and shapes, as today"),
        (
            "design-system",
            "The jimhillr design system in Blue Eel's teal: its type, spacing, buttons and accessible mode, for experts to try before it becomes the default",
        ),
    ],
    default: "classic",
};

/// The practice screen mode: the web app's canvas, or the same screen
/// drawn with Bevy for the experts to compare (step 3 of
/// `../issues/bevy-practice-screen-experiment.md`). The Bevy build is
/// fetched from Blue Eel's own site only when this mode asks for it, and
/// the canvas stands in when the device has no WebGL2 or Bevy fails to
/// start.
pub const PRACTICE_SCREEN: ModeDeclaration = ModeDeclaration {
    key: "practice-screen",
    name: "Practice screen",
    description: "What draws the letters and the learner's ink.",
    choices: &[
        ("canvas", "The web page's own canvas, as today"),
        (
            "bevy",
            "The same screen drawn with the Bevy game engine, to compare how it feels: a larger download the first time, and the canvas if the device can't run it",
        ),
    ],
    default: "canvas",
};

/// Every mode Blue Eel declares, in the order its settings panel shows
/// them. A new mode goes here, or no setup link can set it.
pub const DECLARED: [&ModeDeclaration; 7] = [
    &TRACING_CHECK,
    &LIVE_FEEDBACK,
    &LETTERS_FONT,
    &LETTER_SET,
    &ALIGNED,
    &LOOK,
    &PRACTICE_SCREEN,
];

/// The mode Blue Eel declares under `key`, if it declares one.
#[must_use]
pub fn declared(key: &str) -> Option<&'static ModeDeclaration> {
    let key = key.trim();
    DECLARED
        .into_iter()
        .find(|mode| mode.key.eq_ignore_ascii_case(key))
}

/// `choice` as `mode` declares it, if it is one of its choices. The
/// letters mode also takes a version's name (`ideal` for `v2`), as a
/// choice saved before versions were numbered is read.
#[must_use]
pub fn declared_choice(mode: &ModeDeclaration, choice: &str) -> Option<&'static str> {
    let choice = choice.trim();
    let named = mode
        .choices
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case(choice))
        .map(|(key, _)| *key);
    if named.is_none() && mode.key == LETTER_SET.key {
        return crate::letters::LetterSet::ALL
            .into_iter()
            .find(|set| set.name().eq_ignore_ascii_case(choice))
            .map(crate::letters::LetterSet::as_str);
    }
    named
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_mode_is_declared_once_with_its_default_among_its_choices() {
        for (i, mode) in DECLARED.iter().enumerate() {
            assert!(
                mode.choices.iter().any(|(key, _)| *key == mode.default),
                "{}",
                mode.key
            );
            assert!(
                DECLARED[i + 1..].iter().all(|other| other.key != mode.key),
                "{} twice",
                mode.key
            );
            // Keys and choices go into a setup link as they are.
            let plain = |s: &str| s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
            assert!(plain(mode.key), "{}", mode.key);
            assert!(
                mode.choices.iter().all(|(key, _)| plain(key)),
                "{}",
                mode.key
            );
        }
    }

    #[test]
    fn only_declared_modes_and_choices_are_found() {
        assert_eq!(declared(" Live-Feedback "), Some(&LIVE_FEEDBACK));
        assert_eq!(declared("admin"), None);
        assert_eq!(declared_choice(&TRACING_CHECK, "CURVES"), Some("curves"));
        assert_eq!(declared_choice(&TRACING_CHECK, "<script>"), None);
        assert_eq!(declared_choice(&LETTER_SET, "ideal"), Some("v2"));
        assert_eq!(declared_choice(&LETTER_SET, "v1"), Some("v1"));
        assert_eq!(declared_choice(&LETTER_SET, "v9"), None);
        assert_eq!(declared_choice(&LOOK, "ideal"), None);
        assert_eq!(declared(" practice-screen"), Some(&PRACTICE_SCREEN));
        assert_eq!(declared_choice(&PRACTICE_SCREEN, "Bevy"), Some("bevy"));
        assert_eq!(declared_choice(&PRACTICE_SCREEN, "unity"), None);
    }
}
