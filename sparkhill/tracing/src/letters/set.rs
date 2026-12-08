//! The letter sets and their lettering versions.
//!
//! Blue Eel has three sets of the same 52 letters, with the same strokes
//! starting and ending in the same places and running the same way:
//!
//! - `traced` (`tracing/letters/`): fitted from the hand-recorded
//!   patterns, so it keeps the small wobbles of a person's hand.
//! - `rigid` (`tracing/rigid-letters/`): made from the traced set by
//!   `rigid/`, with straight lines straight and round parts arcs of perfect
//!   circles (Jim, 2026-12-06); called `ideal` until 2026-12-08, when the
//!   domain expert found it too rigid.
//! - `ideal` (`tracing/ideal-letters/`): drawn by `ideal/` from a hand
//!   list on the guide lines to look like a plain computer font's letters,
//!   keeping the traced strokes' starts, ends and directions (Jim,
//!   2026-12-08).
//!
//! The `letters` mode picks the set a learner's demonstration, `curves`
//! check and letters font use.
//!
//! Each set has a lettering version (Jim, 2026-12-06: "Every change to
//! curves or lettering should have a lettering version on it so we can use
//! that version to provide feedback"), kept with a short change log in its
//! folder's `lettering.json`. A test fails when a letter file changes
//! without a new version there (`versions.rs`).

use crate::check_mode::ModeDeclaration;
use serde::Deserialize;
use std::sync::LazyLock;

/// A set of the 52 letters.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LetterSet {
    #[default]
    Traced,
    Rigid,
    Ideal,
}

/// The `letters` mode as decision 0018 declares it.
pub const LETTER_SET: ModeDeclaration = ModeDeclaration {
    key: "letters",
    name: "Letters",
    description: "Which letter shapes Blue Eel draws and, under curves, judges tracings by.",
    choices: &[
        (
            "traced",
            "The shapes as traced by hand, small wobbles and all, as today",
        ),
        (
            "rigid",
            "The same strokes with straight lines straight and round parts perfect circles",
        ),
        (
            "ideal",
            "The same strokes drawn smoothly on the guide lines, like a computer font's letters",
        ),
    ],
    default: "traced",
};

/// The `aligned` mode (Jim, 2026-12-08, from the domain expert's first
/// feedback): whether the letters are stretched onto the guide lines
/// (`aligned.rs`), whichever set they come from.
pub const ALIGNED: ModeDeclaration = ModeDeclaration {
    key: "aligned",
    name: "Aligned letters",
    description: "Whether the letters are stretched to sit on the guide lines: small letters' tops on the dashed line, tall letters and capitals to the top line, tails down to the bottom dotted line.",
    choices: &[
        ("off", "The letters as their set draws them, as today"),
        (
            "on",
            "Each letter stretched up or down onto the guide lines, keeping its strokes",
        ),
    ],
    default: "off",
};

/// The letters a learner is shown and judged by: a set, and whether it is
/// aligned to the guide lines.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Letters {
    pub set: LetterSet,
    pub aligned: bool,
}

impl From<LetterSet> for Letters {
    fn from(set: LetterSet) -> Letters {
        Letters::of(set)
    }
}

impl Letters {
    /// `set` as it is, not aligned.
    #[must_use]
    pub const fn of(set: LetterSet) -> Letters {
        Letters {
            set,
            aligned: false,
        }
    }

    /// `set`, aligned to the guide lines.
    #[must_use]
    pub const fn aligned(set: LetterSet) -> Letters {
        Letters { set, aligned: true }
    }

    /// The letters for the `letters` and `aligned` choices as saved.
    #[must_use]
    pub fn parse(set: &str, aligned: &str) -> Letters {
        Letters {
            set: LetterSet::parse(set),
            aligned: aligned.trim().eq_ignore_ascii_case("on"),
        }
    }

    /// The lettering version, such as `traced 1.0`, with `aligned` after it
    /// when the letters are aligned: what an expert names when giving
    /// feedback on the shapes.
    #[must_use]
    pub fn version(self) -> String {
        if self.aligned {
            format!("{} aligned", self.set.version())
        } else {
            self.set.version()
        }
    }
}

/// One entry of a set's change log.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Change {
    /// The lettering version, `major.minor`.
    pub version: String,
    /// When it was made, `yyyy-mm-dd`.
    pub date: String,
    /// The hash of the set's letter files at this version.
    pub files: String,
    /// What changed, in words an expert reads.
    pub what: String,
}

/// A set's `lettering.json`: which set, and its change log, oldest first.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Lettering {
    pub set: String,
    pub changes: Vec<Change>,
}

static TRACED: LazyLock<Option<Lettering>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../../letters/lettering.json")).ok());
static RIGID: LazyLock<Option<Lettering>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../../rigid-letters/lettering.json")).ok());
static IDEAL: LazyLock<Option<Lettering>> =
    LazyLock::new(|| serde_json::from_str(include_str!("../../ideal-letters/lettering.json")).ok());

impl LetterSet {
    pub const ALL: [LetterSet; 3] = [LetterSet::Traced, LetterSet::Rigid, LetterSet::Ideal];

    /// The choice's key, as declared in [`LETTER_SET`].
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            LetterSet::Traced => "traced",
            LetterSet::Rigid => "rigid",
            LetterSet::Ideal => "ideal",
        }
    }

    /// The set named `name`, or the default for anything else.
    #[must_use]
    pub fn parse(name: &str) -> LetterSet {
        let name = name.trim();
        LetterSet::ALL
            .into_iter()
            .find(|s| s.as_str().eq_ignore_ascii_case(name))
            .unwrap_or_default()
    }

    /// The set's change log.
    #[must_use]
    pub fn lettering(self) -> Option<&'static Lettering> {
        match self {
            LetterSet::Traced => TRACED.as_ref(),
            LetterSet::Rigid => RIGID.as_ref(),
            LetterSet::Ideal => IDEAL.as_ref(),
        }
    }

    /// The set's lettering version, such as `traced 1.0`: what an expert
    /// names when giving feedback on the shapes.
    #[must_use]
    pub fn version(self) -> String {
        let number = self
            .lettering()
            .and_then(|l| l.changes.last())
            .map_or("unknown", |c| c.version.as_str());
        format!("{} {number}", self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_declaration_matches_the_sets() {
        let keys: Vec<&str> = LETTER_SET.choices.iter().map(|(k, _)| *k).collect();
        let sets: Vec<&str> = LetterSet::ALL.iter().map(|s| s.as_str()).collect();
        assert_eq!(keys, sets);
        assert_eq!(LETTER_SET.default, LetterSet::default().as_str());
    }

    #[test]
    fn names_round_trip_and_anything_else_is_traced() {
        for s in LetterSet::ALL {
            assert_eq!(LetterSet::parse(s.as_str()), s);
        }
        assert_eq!(LetterSet::parse(" Rigid "), LetterSet::Rigid);
        assert_eq!(LetterSet::parse("<script>"), LetterSet::Traced);
    }

    #[test]
    fn aligned_letters_say_so_in_their_version() {
        assert_eq!(
            Letters::parse("rigid", " On "),
            Letters::aligned(LetterSet::Rigid)
        );
        assert_eq!(Letters::parse("", "<script>"), Letters::default());
        assert!(
            Letters::aligned(LetterSet::Traced)
                .version()
                .ends_with(" aligned")
        );
        assert_eq!(
            Letters::of(LetterSet::Traced).version(),
            LetterSet::Traced.version()
        );
        assert_eq!(ALIGNED.default, "off");
    }

    #[test]
    fn each_set_has_a_version_named_for_it() {
        for s in LetterSet::ALL {
            let lettering = s
                .lettering()
                .unwrap_or_else(|| panic!("{s:?}: lettering.json"));
            assert_eq!(lettering.set, s.as_str());
            assert!(s.version().starts_with(&format!("{} ", s.as_str())));
            assert!(!s.version().ends_with("unknown"), "{}", s.version());
        }
    }
}
