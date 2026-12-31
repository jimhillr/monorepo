//! Titles two partners save to watch together. Either sets or lifts the
//! mark alone. It warns before a tick and never blocks one.

use thiserror::Error;

/// A title only one of the two has can't be marked.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
#[error("both of you need this title on your list first")]
pub struct NotOnBothLists;

/// Checks that a title may be marked together-only.
///
/// # Errors
///
/// When the two don't both have it.
pub fn mark(on_your_list: bool, on_their_list: bool) -> Result<(), NotOnBothLists> {
    if on_your_list && on_their_list {
        Ok(())
    } else {
        Err(NotOnBothLists)
    }
}

/// What a tick on a title does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tick {
    /// Record it as watched.
    Record,
    /// Record nothing yet: say the title is together-only and ask.
    WarnFirst,
    /// Record it, and let the partner see it was a together-only title.
    RecordAnyway,
}

/// What a tick does, given the mark and whether the person has already seen
/// the warning and chosen to go ahead.
#[must_use]
pub fn tick(together_only: bool, go_ahead: bool) -> Tick {
    match (together_only, go_ahead) {
        (false, _) => Tick::Record,
        (true, false) => Tick::WarnFirst,
        (true, true) => Tick::RecordAnyway,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cued_014_only_a_title_on_both_lists_can_be_marked() {
        assert_eq!(mark(true, true), Ok(()));
        for (yours, theirs) in [(true, false), (false, true), (false, false)] {
            assert_eq!(mark(yours, theirs), Err(NotOnBothLists));
        }
    }

    #[test]
    fn cued_013_a_together_only_tick_warns_first_and_never_blocks() {
        assert_eq!(tick(true, false), Tick::WarnFirst);
        assert_eq!(tick(true, true), Tick::RecordAnyway);
        assert_eq!(tick(false, false), Tick::Record);
        assert_eq!(tick(false, true), Tick::Record);
    }
}
