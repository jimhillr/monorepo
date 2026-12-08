//! The lettering versions: each a set of the same 52 letters, with the same
//! strokes starting and ending in about the same places and running the
//! same way (Jim, 2026-12-08: "I think we are going to have to iterate on
//! the lettering many times ... include ... a version so we can just keep
//! iteration forever"). Each has a number and a name:
//!
//! - `v0`, traced (`tracing/letters/`): fitted from the hand-recorded
//!   patterns, so it keeps the small wobbles of a person's hand.
//! - `v1`, rigid (`tracing/rigid-letters/`): made from v0 by `rigid/`,
//!   with straight lines straight and round parts arcs of perfect circles
//!   (Jim, 2026-12-06); called `ideal` until 2026-12-08, when the domain
//!   expert found it too rigid.
//! - `v2`, ideal (`tracing/ideal-letters/`): drawn by `ideal/` from a hand
//!   list on the guide lines to look like a plain computer font's letters,
//!   keeping v0's strokes' starts, ends and directions (Jim, 2026-12-08).
//!
//! The `letters` mode picks the version a learner's demonstration, `curves`
//! check and letters font use; the picker lists them as "v0 (traced)",
//! "v1 (rigid)" and the newest as "v2 (latest)". A version an expert has
//! seen never changes, so feedback that names one always means the same
//! shapes: a test fails when a version's files differ from the hash in its
//! folder's `lettering.json` (`versions.rs`). To change the letters, add
//! the next version ("Adding a lettering version" in `tracing/README.md`).

use crate::check_mode::ModeDeclaration;
use serde::Deserialize;
use std::sync::LazyLock;

/// A lettering version: one set of the 52 letters.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LetterSet {
    /// v0, traced.
    #[default]
    Traced,
    /// v1, rigid.
    Rigid,
    /// v2, ideal.
    Ideal,
}

/// The `letters` mode as decision 0018 declares it. A saved name (`traced`,
/// `rigid`, `ideal`) is read as its version too.
pub const LETTER_SET: ModeDeclaration = ModeDeclaration {
    key: "letters",
    name: "Letters",
    description: "Which lettering version Blue Eel draws and, under curves, judges tracings by.",
    choices: &[
        (
            "v0",
            "The shapes as traced by hand, small wobbles and all, as today",
        ),
        (
            "v1",
            "The same strokes with straight lines straight and round parts perfect circles",
        ),
        (
            "v2",
            "The same strokes drawn smoothly on the guide lines, like a computer font's letters",
        ),
    ],
    default: "v0",
};

/// A version's `lettering.json`: its number, name, when it was made, the
/// hash of its letter files and what it is, in words an expert reads.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Lettering {
    pub version: String,
    pub name: String,
    pub date: String,
    pub files: String,
    pub what: String,
}

/// Each version's `lettering.json`, in [`LetterSet::ALL`]'s order.
static LETTERINGS: LazyLock<Vec<Option<Lettering>>> = LazyLock::new(|| {
    [
        include_str!("../../letters/lettering.json"),
        include_str!("../../rigid-letters/lettering.json"),
        include_str!("../../ideal-letters/lettering.json"),
    ]
    .iter()
    .map(|text| serde_json::from_str(text).ok())
    .collect()
});

impl LetterSet {
    /// Every version, oldest first; the last is the latest.
    pub const ALL: [LetterSet; 3] = [LetterSet::Traced, LetterSet::Rigid, LetterSet::Ideal];

    /// The newest version.
    pub const LATEST: LetterSet = LetterSet::ALL[LetterSet::ALL.len() - 1];

    /// The version's number: 0 for v0.
    #[must_use]
    pub fn number(self) -> usize {
        LetterSet::ALL.iter().position(|s| *s == self).unwrap_or(0)
    }

    /// The choice's key, as declared in [`LETTER_SET`]: `v0`, `v1`, ...
    #[must_use]
    pub fn as_str(self) -> &'static str {
        LETTER_SET
            .choices
            .get(self.number())
            .map_or("v0", |(k, _)| k)
    }

    /// The version's name: `traced`, `rigid`, `ideal`.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            LetterSet::Traced => "traced",
            LetterSet::Rigid => "rigid",
            LetterSet::Ideal => "ideal",
        }
    }

    /// What the picker shows: `v0 (traced)`, or `v2 (latest)` for the
    /// newest.
    #[must_use]
    pub fn label(self) -> String {
        if self == LetterSet::LATEST {
            format!("{} (latest)", self.as_str())
        } else {
            format!("{} ({})", self.as_str(), self.name())
        }
    }

    /// The version a saved choice names, by key (`v2`) or name (`ideal`),
    /// or the default for anything else.
    #[must_use]
    pub fn parse(name: &str) -> LetterSet {
        let name = name.trim();
        LetterSet::ALL
            .into_iter()
            .find(|s| s.as_str().eq_ignore_ascii_case(name) || s.name().eq_ignore_ascii_case(name))
            .unwrap_or_default()
    }

    /// The version's `lettering.json`.
    #[must_use]
    pub fn lettering(self) -> Option<&'static Lettering> {
        LETTERINGS.get(self.number()).and_then(Option::as_ref)
    }

    /// The lettering version with its name, such as `v2 (ideal)`: what an
    /// expert names when giving feedback on the shapes, and what saved
    /// tracings, the contact sheets and the fonts carry.
    #[must_use]
    pub fn version(self) -> String {
        format!("{} ({})", self.as_str(), self.name())
    }
}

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

    /// The lettering version, such as `v2 (ideal)`, with `aligned` after it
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_declaration_matches_the_versions() {
        let keys: Vec<&str> = LETTER_SET.choices.iter().map(|(k, _)| *k).collect();
        let versions: Vec<String> = (0..LetterSet::ALL.len()).map(|n| format!("v{n}")).collect();
        assert_eq!(keys, versions);
        let sets: Vec<&str> = LetterSet::ALL.iter().map(|s| s.as_str()).collect();
        assert_eq!(keys, sets);
        assert_eq!(LETTER_SET.default, LetterSet::default().as_str());
    }

    #[test]
    fn keys_and_names_round_trip_and_anything_else_is_v0() {
        for s in LetterSet::ALL {
            assert_eq!(LetterSet::parse(s.as_str()), s);
            assert_eq!(LetterSet::parse(s.name()), s);
        }
        assert_eq!(LetterSet::parse(" V2 "), LetterSet::Ideal);
        assert_eq!(LetterSet::parse(" Rigid "), LetterSet::Rigid);
        assert_eq!(LetterSet::parse("<script>"), LetterSet::Traced);
    }

    #[test]
    fn the_picker_says_which_is_latest() {
        let labels: Vec<String> = LetterSet::ALL.iter().map(|s| s.label()).collect();
        assert_eq!(labels, ["v0 (traced)", "v1 (rigid)", "v2 (latest)"]);
        assert_eq!(LetterSet::Ideal.version(), "v2 (ideal)");
    }

    #[test]
    fn aligned_letters_say_so_in_their_version() {
        assert_eq!(
            Letters::parse("v2", " On "),
            Letters::aligned(LetterSet::Ideal)
        );
        assert_eq!(Letters::parse("", "<script>"), Letters::default());
        assert_eq!(
            Letters::aligned(LetterSet::Traced).version(),
            "v0 (traced) aligned"
        );
        assert_eq!(
            Letters::of(LetterSet::Traced).version(),
            LetterSet::Traced.version()
        );
        assert_eq!(ALIGNED.default, "off");
    }

    #[test]
    fn each_version_s_lettering_json_names_it() {
        for s in LetterSet::ALL {
            let lettering = s
                .lettering()
                .unwrap_or_else(|| panic!("{s:?}: lettering.json"));
            assert_eq!(lettering.version, s.as_str());
            assert_eq!(lettering.name, s.name());
            assert_eq!(lettering.date.len(), 10, "{s:?}");
            assert!(!lettering.what.trim().is_empty(), "{s:?}");
        }
    }
}
