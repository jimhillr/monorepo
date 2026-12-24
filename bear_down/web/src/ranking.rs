//! Which goal the games are ranked by, kept for the visit in the tab's
//! `sessionStorage`. The standings, injuries and stats pages are documents
//! of their own, so coming back from one starts the app again, and the
//! fan's ranking would be back on the Super Bowl. It isn't carried in the
//! address, as the team is: a ranking opened is told to Bear Down only with
//! consent (`docs/privacy.toml`), and an address reaches the server.

use dioxus::prelude::*;

use crate::data::Goal;
use crate::session_storage;

/// Where the ranking is kept, in this tab only.
const RANKING_KEY: &str = "bear_down.ranking";

/// The word a goal is kept as; `None` for the default, which isn't kept.
fn word(goal: Goal) -> Option<&'static str> {
    match goal {
        Goal::SuperBowl => None,
        Goal::Playoffs => Some("playoffs"),
        Goal::NfcNorth => Some("nfc_north"),
    }
}

/// The goal kept as `word`; the default for none or one we don't know.
fn from_word(kept: Option<&str>) -> Goal {
    [Goal::Playoffs, Goal::NfcNorth]
        .into_iter()
        .find(|goal| word(*goal) == kept)
        .unwrap_or_default()
}

/// The ranking the fan picked earlier in this visit, or the Super Bowl.
pub fn saved() -> Goal {
    let kept = session_storage().and_then(|s| s.get_item(RANKING_KEY).ok().flatten());
    from_word(kept.as_deref())
}

/// Ranks the games by `picked` and keeps it for the visit. Going back to
/// the Super Bowl removes it, so only a changed ranking is ever kept.
pub fn pick(mut goal: Signal<Goal>, picked: Goal) {
    goal.set(picked);
    let Some(storage) = crate::window().and_then(|w| w.session_storage().ok().flatten()) else {
        return;
    };
    let _ = match word(picked) {
        Some(word) => storage.set_item(RANKING_KEY, word),
        None => storage.remove_item(RANKING_KEY),
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kept_ranking_reads_back_and_anything_else_is_the_super_bowl() {
        for goal in [Goal::SuperBowl, Goal::Playoffs, Goal::NfcNorth] {
            assert_eq!(from_word(word(goal)), goal);
        }
        assert_eq!(from_word(Some("a wild card")), Goal::SuperBowl);
    }
}
