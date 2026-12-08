//! The `tracing-check` mode as decision 0018 declares it (key, name,
//! choices, default) and the choice itself, [`CheckMode`]. Where a choice
//! is kept is up to the app (`../blue_eel/src/modes.rs` keeps it on the
//! device).

/// A mode as decision 0018 declares one: a key, a plain name and
/// description, its choices and the default.
#[derive(Debug, PartialEq, Eq)]
pub struct ModeDeclaration {
    pub key: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    /// Each choice's key and what the learner gets with it.
    pub choices: &'static [(&'static str, &'static str)],
    pub default: &'static str,
}

/// The tracing check mode.
pub const TRACING_CHECK: ModeDeclaration = ModeDeclaration {
    key: "tracing-check",
    name: "Check",
    description: "Which check decides whether a tracing passes.",
    choices: &[
        ("points", "Today's check, which compares where the ink is"),
        (
            "curves",
            "The new check, which also judges stroke order and direction",
        ),
        (
            "compare",
            "Today's check decides; both checks' verdicts show under the canvas",
        ),
    ],
    default: "points",
};

/// The `tracing-check` mode's choice for a learner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckMode {
    Points,
    Curves,
    Compare,
}

impl CheckMode {
    pub const ALL: [CheckMode; 3] = [CheckMode::Points, CheckMode::Curves, CheckMode::Compare];

    /// The choice's key, as declared in [`TRACING_CHECK`].
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            CheckMode::Points => "points",
            CheckMode::Curves => "curves",
            CheckMode::Compare => "compare",
        }
    }

    /// What the choice does, from [`TRACING_CHECK`].
    #[must_use]
    pub fn description(self) -> &'static str {
        TRACING_CHECK
            .choices
            .iter()
            .find(|(key, _)| *key == self.as_str())
            .map_or("", |(_, what)| what)
    }

    /// The choice named `name`, if it is one.
    fn named(name: &str) -> Option<CheckMode> {
        let name = name.trim();
        CheckMode::ALL
            .into_iter()
            .find(|m| m.as_str().eq_ignore_ascii_case(name))
    }

    /// The choice named `name`, or the default for anything else.
    #[must_use]
    pub fn parse(name: &str) -> CheckMode {
        CheckMode::named(name).unwrap_or_default()
    }
}

impl Default for CheckMode {
    /// The declaration's default.
    fn default() -> Self {
        CheckMode::named(TRACING_CHECK.default).unwrap_or(CheckMode::Points)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_declaration_matches_the_choices() {
        let keys: Vec<&str> = TRACING_CHECK.choices.iter().map(|(k, _)| *k).collect();
        let modes: Vec<&str> = CheckMode::ALL.iter().map(|m| m.as_str()).collect();
        assert_eq!(keys, modes);
        assert_eq!(TRACING_CHECK.default, CheckMode::default().as_str());
        for m in CheckMode::ALL {
            assert!(!m.description().is_empty(), "{m:?}");
        }
    }

    #[test]
    fn names_round_trip_and_anything_else_is_the_default() {
        for m in CheckMode::ALL {
            assert_eq!(CheckMode::parse(m.as_str()), m);
        }
        assert_eq!(CheckMode::parse(" Curves "), CheckMode::Curves);
        assert_eq!(CheckMode::parse(""), CheckMode::Points);
        assert_eq!(CheckMode::parse("<script>"), CheckMode::Points);
    }
}
