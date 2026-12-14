//! Learner setup links (sparkhill decision 0004): the management app writes
//! a link that sets a learner's modes, and Blue Eel reads it. The choices
//! ride in the address's fragment, after `#`, which the browser never sends
//! to any server, so setting a learner up sends nothing about them
//! (SPRK-006):
//!
//! `https://blue-eel.jimhillr.com/#setup=v1;tracing-check=curves;live-feedback=on`
//!
//! Only the modes and choices Blue Eel declares ([`crate::modes::DECLARED`])
//! are written or read; anything else in a link is ignored.

use crate::modes::{ModeDeclaration, declared, declared_choice};
use std::fmt::Write as _;

/// Where the fragment starts, after `#`.
const PREFIX: &str = "setup=";

/// The link format's version, the fragment's first part.
const VERSION: &str = "v1";

/// The longest fragment read, in bytes: far more than every declared mode
/// needs, so a pasted wall of text is dropped rather than scanned.
const MAX_FRAGMENT: usize = 1024;

/// The choices a setup link carries: each declared mode at most once, in
/// the order the link gives them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Setup {
    pub choices: Vec<(&'static ModeDeclaration, &'static str)>,
}

impl Setup {
    /// A setup with `choice` for `mode`, in place of any it had, if both
    /// are declared; anything else leaves it as it was.
    #[must_use]
    pub fn with(mut self, mode: &str, choice: &str) -> Setup {
        let Some(mode) = declared(mode) else {
            return self;
        };
        let Some(choice) = declared_choice(mode, choice) else {
            return self;
        };
        match self.choices.iter_mut().find(|(m, _)| m.key == mode.key) {
            Some(slot) => slot.1 = choice,
            None => self.choices.push((mode, choice)),
        }
        self
    }

    /// The setup's fragment, without the `#`: `setup=v1;key=choice;...`.
    #[must_use]
    pub fn fragment(&self) -> String {
        let mut fragment = format!("{PREFIX}{VERSION}");
        for (mode, choice) in &self.choices {
            let _ = write!(fragment, ";{}={choice}", mode.key);
        }
        fragment
    }

    /// The link that opens Blue Eel at `base` (its address, such as
    /// `https://blue-eel.jimhillr.com`) with this setup.
    #[must_use]
    pub fn link(&self, base: &str) -> String {
        format!("{}/#{}", base.trim_end_matches('/'), self.fragment())
    }

    /// The setup in an address's fragment (with or without its `#`), or
    /// `None` when it isn't a setup link this version of Blue Eel reads or
    /// sets no declared mode. A mode named twice keeps its first choice.
    #[must_use]
    pub fn parse(fragment: &str) -> Option<Setup> {
        let fragment = fragment.strip_prefix('#').unwrap_or(fragment);
        if fragment.len() > MAX_FRAGMENT {
            return None;
        }
        let mut parts = fragment.strip_prefix(PREFIX)?.split(';');
        if parts.next()? != VERSION {
            return None;
        }
        let mut setup = Setup::default();
        for part in parts {
            let Some((key, choice)) = part.split_once('=') else {
                continue;
            };
            let Some(mode) = declared(key) else {
                continue;
            };
            if setup.choices.iter().any(|(m, _)| m.key == mode.key) {
                continue;
            }
            if let Some(choice) = declared_choice(mode, choice) {
                setup.choices.push((mode, choice));
            }
        }
        (!setup.choices.is_empty()).then_some(setup)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modes::{DECLARED, LETTER_SET, LOOK, TRACING_CHECK};

    #[test]
    fn a_link_carries_its_choices_after_the_hash() {
        let setup = Setup::default()
            .with("tracing-check", "curves")
            .with("live-feedback", "on")
            .with("letters", "ideal");
        assert_eq!(
            setup.link("https://blue-eel.jimhillr.com/"),
            "https://blue-eel.jimhillr.com/#setup=v1;tracing-check=curves;live-feedback=on;letters=v2"
        );
        // Picking again replaces the choice in place.
        let setup = setup.with("tracing-check", "compare");
        assert!(
            setup
                .fragment()
                .starts_with("setup=v1;tracing-check=compare;")
        );
    }

    #[test]
    fn a_link_reads_back_as_it_was_written() {
        let mut setup = Setup::default();
        for mode in DECLARED {
            setup = setup.with(mode.key, mode.choices[mode.choices.len() - 1].0);
        }
        assert_eq!(setup.choices.len(), DECLARED.len());
        assert_eq!(Setup::parse(&format!("#{}", setup.fragment())), Some(setup));
    }

    #[test]
    fn undeclared_modes_and_choices_are_never_written() {
        let setup = Setup::default()
            .with("admin", "on")
            .with("look", "<script>")
            .with("look", "design-system");
        assert_eq!(setup.fragment(), "setup=v1;look=design-system");
    }

    #[test]
    fn only_declared_modes_and_choices_are_read() {
        let setup = Setup::parse(
            "#setup=v1;admin=on;tracing-check=curves;live-feedback=<script>;tracing-check=points;junk;LOOK=Design-System;letters=rigid",
        );
        assert_eq!(
            setup,
            Some(Setup {
                choices: vec![
                    (&TRACING_CHECK, "curves"),
                    (&LOOK, "design-system"),
                    (&LETTER_SET, "v1"),
                ],
            })
        );
    }

    #[test]
    fn anything_else_is_not_a_setup_link() {
        for fragment in [
            "",
            "#",
            "#top",
            "#setup=",
            "#setup=v2;look=classic",
            "#setup=v1",
            "#setup=v1;admin=on",
            "#modes=v1;look=classic",
        ] {
            assert_eq!(Setup::parse(fragment), None, "{fragment}");
        }
        let long = format!("#setup=v1;look=classic;{}", "x".repeat(MAX_FRAGMENT));
        assert_eq!(Setup::parse(&long), None);
    }
}
