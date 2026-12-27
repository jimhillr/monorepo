//! What a game on Schedule says in words, without a percentage (decision
//! 0024, point 5): the favorite, the pick and where the numbers are. The
//! app (`week_ahead.rs`) and the prerendered page
//! (`cli/src/places/schedule.rs`) both compile this file. The rest of
//! Schedule's words are in `bear_down_core::words::schedule`.

use bear_down_core::Tier;
use bear_down_core::kickoff::Status;
use bear_down_core::names::nickname;
use bear_down_core::words::schedule as words;

use crate::pick_words::{self, NoSide};

/// The sentence under the heading: what the picks are for, as in "the
/// Bears' Super Bowl chances", and where their numbers are.
pub fn explain(goal: &str) -> String {
    format!(
        "Each pick is about {goal}; the numbers are on the Picks page. {}",
        words::EXPLAIN
    )
}

/// Who is expected to win, and by how much when there is a betting line:
/// "Bears favored by 7", "Bears were favored by 7" once it has kicked off.
pub fn favorite(
    status: Status,
    spread_line: Option<f64>,
    home_win_probability: f64,
    home: &str,
    away: &str,
) -> String {
    let favorite = pick_words::favorite(status, home_win_probability, home, away);
    // The line's own favorite, in the odd case it isn't ours.
    let agrees = |line: f64| (line > 0.0) == (home_win_probability > 0.5);
    match spread_line.filter(|&line| line != 0.0 && agrees(line)) {
        Some(line) if favorite.ends_with("favored") => format!("{favorite} by {}", line.abs()),
        _ => favorite,
    }
}

/// The pill on a game, and whether it holds a pick: the side `by_rules`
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
        (None, None) if no_side == Some(NoSide::CanMatter) => {
            (pick_words::CAN_MATTER.to_string(), false)
        }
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
    fn the_schedule_names_the_favorite_without_a_percentage() {
        let say = |status, line, p| favorite(status, line, p, "CHI", "KC");
        assert_eq!(say(Status::Upcoming, Some(7.0), 0.75), "Bears favored by 7");
        assert_eq!(
            say(Status::Upcoming, Some(-3.5), 0.38),
            "Chiefs favored by 3.5"
        );
        assert_eq!(
            say(Status::Played, Some(-3.5), 0.38),
            "Chiefs were favored by 3.5"
        );
        assert_eq!(say(Status::Upcoming, Some(0.0), 0.5), "No favorite");
        assert_eq!(say(Status::Upcoming, None, 0.62), "Bears favored");
        assert_eq!(say(Status::Upcoming, Some(-1.0), 0.6), "Bears favored");
    }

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
        let line = explain("the Bears' Super Bowl chances");
        assert!(!line.contains('%'), "{line}");
    }
}
