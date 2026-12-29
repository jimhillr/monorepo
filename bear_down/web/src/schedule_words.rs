//! What a game on Schedule says in words, without a percentage (decision
//! 0024, point 5): the pick and where the numbers are. The
//! app (`week_ahead.rs`) and the prerendered page
//! (`cli/src/places/schedule.rs`) both compile this file. The rest of
//! Schedule's words are in `bear_down_core::words::schedule`.

use bear_down_core::Tier;
use bear_down_core::names::nickname;
use bear_down_core::words::schedule as words;

use crate::pick_words::{CAN_MATTER, NoSide};
use crate::proven_picks::{Answer, EITHER_WAY};

/// The sentence under the heading: what the picks are for, the Super Bowl
/// chances of the team whose nickname is `nick`, and where their numbers
/// are, then `more` about the week: [`words::EXPLAIN`] for the one being
/// played.
pub fn explain(nick: &str, more: &str) -> String {
    format!(
        "Each pick is about the {nick}' Super Bowl chances; the reasons are on the Picks page. {more}"
    )
}

/// The pill on a game the calculator settled, for the guide of `team`, and
/// whether it holds a pick.
pub fn proven(answer: &Answer, team: &str) -> (String, bool) {
    let root = |team: &str| (words::pick_label(nickname(team), false), true);
    match answer {
        Answer::Own => root(team),
        Answer::Side(side) => root(&side.root_for),
        Answer::EitherWay => (EITHER_WAY.to_string(), false),
        Answer::CannotMatter => (words::no_pick_label(Tier::Negligible).to_string(), false),
    }
}

/// The pill on a game the calculator hasn't settled, and whether it holds a
/// pick: the side `by_rules`
/// takes first, then the odds' `root_for`, "Probably" when it is a `lean`,
/// or why there is none. A game with `no_side` by the rules is no pick when
/// it can't change the seed, and never "Doesn't matter" when it can.
pub fn matters(
    by_rules: Option<&str>,
    no_side: Option<NoSide>,
    root_for: Option<&str>,
    lean: bool,
    tier: Tier,
) -> (String, bool) {
    let root_for = root_for.filter(|_| no_side != Some(NoSide::CannotMatter));
    match (by_rules, root_for) {
        (Some(team), _) => (words::pick_label(nickname(team), false), true),
        (None, Some(team)) => (words::pick_label(nickname(team), lean), true),
        (None, None) if no_side == Some(NoSide::CanMatter) => (CAN_MATTER.to_string(), false),
        (None, None) if no_side.is_some() => {
            (words::no_pick_label(Tier::Negligible).to_string(), false)
        }
        (None, None) => (words::no_pick_label(tier).to_string(), false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_schedules_pick_is_the_rules_first_and_has_no_number() {
        let say = |rules, odds, lean| matters(rules, None, odds, lean, Tier::Small);
        assert_eq!(
            say(Some("DEN"), Some("KC"), true),
            ("Root for the Broncos".to_string(), true)
        );
        assert_eq!(
            say(None, Some("KC"), true),
            ("Probably the Chiefs".to_string(), true)
        );
        assert_eq!(
            say(None, None, false),
            ("Too close to call".to_string(), false)
        );
        let proven = |no_side, odds| matters(None, Some(no_side), odds, false, Tier::Negligible).0;
        assert_eq!(proven(NoSide::CannotMatter, Some("KC")), "Doesn't matter");
        assert_eq!(proven(NoSide::CanMatter, None), "Can matter");
        assert_eq!(proven(NoSide::CanMatter, Some("KC")), "Root for the Chiefs");
        let line = explain("Bears", words::EXPLAIN);
        assert!(!line.contains('%'), "{line}");
    }
}
