//! What a game on Schedule says in words, without a percentage (decision
//! 0024, point 5): the pick and where the numbers are. The
//! app (`week_ahead.rs`) and the prerendered page
//! (`cli/src/places/schedule.rs`) both compile this file. The rest of
//! Schedule's words are in `bear_down_core::words::schedule`.

use bear_down_core::Tier;
use bear_down_core::names::nickname;
use bear_down_core::words::schedule::{self as words, Outcome};

use crate::pick_words::{CAN_MATTER, NoSide, a_win, capitalized};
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

/// A finished game the calculator had settled before its week's first game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Final {
    /// Whether the result was good or bad for the team.
    pub outcome: Outcome,
    /// The pill: "Good for the Bears".
    pub label: String,
    /// What was proven before it, in the past tense.
    pub said: String,
}

/// The pill on a finished game whose side wasn't settled.
pub const WAS_EITHER_WAY: &str = "Could have gone either way";

/// What a finished game says for the guide of `team`, from the `answer` of
/// before its week's first game, so the result is good or bad for the side
/// the page named. `winner` is `None` for a tie. In a `past` week the side is
/// worked out again from the results before it, so nothing says "we".
pub fn finished(answer: &Answer, team: &str, winner: Option<&str>, past: bool) -> Final {
    let nick = nickname(team);
    let rooted = |pick: &str, why: String| {
        let outcome = Outcome::of(Some(pick), winner);
        let lead = if past { "Root for" } else { "We rooted for" };
        Final {
            outcome,
            label: words::outcome_label(outcome, "matters", nick),
            said: format!("{lead} the {}: {why}", nickname(pick)),
        }
    };
    let no_side = |label: String, ours: String, theirs: String| Final {
        outcome: Outcome::NoMatter,
        label,
        said: if past { theirs } else { ours },
    };
    match answer {
        Answer::Own => rooted(team, format!("the {nick}' own game.")),
        Answer::Side(side) if side.every_finish() => rooted(
            &side.root_for,
            format!(
                "proven, {} could only help the {nick}' seed.",
                a_win(&side.root_for)
            ),
        ),
        Answer::Side(side) => rooted(
            &side.root_for,
            format!(
                "proven, {} gave the {nick} the better chance at the Super Bowl.",
                a_win(&side.root_for)
            ),
        ),
        Answer::EitherWay => {
            let line = format!("neither result was proven better for the {nick}.");
            no_side(
                WAS_EITHER_WAY.to_string(),
                format!("We said it could go either way: {line}"),
                capitalized(&line),
            )
        }
        Answer::CannotMatter => {
            let line = format!("no result here could change the {nick}' seed.");
            no_side(
                words::outcome_label(Outcome::NoMatter, "none", nick),
                format!("We said it didn't matter: proven, {line}"),
                format!("Proven: {line}"),
            )
        }
    }
}

/// What is settled of a game before the odds have a say: the team's `own` game
/// is always its pick, in a week the calculator can't settle and once the
/// team is out too (BEAR-001); any other game is what the calculator says.
pub fn settled(answer: Option<Answer>, own: bool) -> Option<Answer> {
    if own { Some(Answer::Own) } else { answer }
}

/// What a finished game says when the rules took a side before its week's
/// first game and the calculator hadn't settled it: the result is good or
/// bad for `pick`, whatever the odds made of it (decision 0024, point 3).
pub fn finished_by_rules(pick: &str, team: &str, winner: Option<&str>, past: bool) -> Final {
    let nick = nickname(team);
    let outcome = Outcome::of(Some(pick), winner);
    let lead = if past { "Root for" } else { "We rooted for" };
    Final {
        outcome,
        label: words::outcome_label(outcome, "matters", nick),
        said: format!(
            "{lead} the {}: by the standings and tiebreakers alone, {} could help the {nick}.",
            nickname(pick),
            a_win(pick)
        ),
    }
}

/// What a finished game says without the odds, as the page picked it before:
/// what is [`settled`], then the side `by_rules`. `None` leaves it to the
/// odds of then.
pub fn finished_without_odds(
    answer: Option<Answer>,
    by_rules: Option<&str>,
    (team, own): (&str, bool),
    winner: Option<&str>,
    past: bool,
) -> Option<Final> {
    settled(answer, own).map_or_else(
        || by_rules.map(|pick| finished_by_rules(pick, team, winner, past)),
        |answer| Some(finished(&answer, team, winner, past)),
    )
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

    fn side(by: &str) -> Answer {
        Answer::Side(crate::proven_picks::ProvenSide {
            id: "a".to_string(),
            root_for: "BUF".to_string(),
            by: by.to_string(),
            swing: 9,
        })
    }

    #[test]
    fn a_finished_game_is_good_or_bad_for_the_proven_side() {
        let said = |answer: &Answer, winner, past| finished(answer, "CHI", winner, past);
        let won = said(&side("curve"), Some("BUF"), false);
        assert_eq!(won.outcome, Outcome::Good);
        assert_eq!(won.label, "Good for the Bears");
        assert_eq!(
            won.said,
            "We rooted for the Bills: proven, a Bills win gave the Bears the better chance at the Super Bowl."
        );
        let lost = said(&side("every_finish"), Some("KC"), true);
        assert_eq!(lost.label, "Bad for the Bears");
        assert_eq!(
            lost.said,
            "Root for the Bills: proven, a Bills win could only help the Bears' seed."
        );
        assert_eq!(said(&side("curve"), None, false).outcome, Outcome::Tie);
        let own = finished(&Answer::Own, "CHI", Some("GB"), false);
        assert_eq!(own.label, "Bad for the Bears");
        assert_eq!(own.said, "We rooted for the Bears: the Bears' own game.");
    }

    /// The odds called these games "Barely mattered" on a past week the
    /// calculator can't settle.
    #[test]
    fn a_finished_game_goes_by_the_rules_where_the_calculator_has_no_answer() {
        let said = |answer, rule, own, winner, past| {
            finished_without_odds(answer, rule, ("CHI", own), winner, past)
        };
        let won = said(None, Some("LAC"), false, Some("LAC"), false);
        assert_eq!(
            won,
            Some(Final {
                outcome: Outcome::Good,
                label: "Good for the Bears".to_string(),
                said: "We rooted for the Chargers: by the standings and tiebreakers alone, a Chargers win could help the Bears.".to_string(),
            })
        );
        let lost = said(None, Some("LAC"), false, Some("SF"), true);
        assert_eq!(
            lost.as_ref().map(|said| said.label.as_str()),
            Some("Bad for the Bears")
        );
        assert!(lost.is_some_and(|lost| lost.said.starts_with("Root for the Chargers: ")));
        // What is proven goes first, and the odds come last.
        let either = said(Some(Answer::EitherWay), Some("LAC"), false, None, false);
        assert_eq!(
            either.map(|said| said.label).as_deref(),
            Some(WAS_EITHER_WAY)
        );
        assert_eq!(said(None, None, false, Some("SF"), false), None);
    }

    #[test]
    fn the_teams_own_game_is_always_its_pick() {
        // Out of the playoffs, in a week the calculator can't settle.
        assert_eq!(settled(None, true), Some(Answer::Own));
        assert_eq!(settled(None, false), None);
        let lost = finished_without_odds(None, None, ("ARI", true), Some("LA"), true);
        let lost = lost.map(|said| (said.label, said.said));
        assert_eq!(
            lost,
            Some((
                "Bad for the Cardinals".to_string(),
                "Root for the Cardinals: the Cardinals' own game.".to_string()
            ))
        );
    }

    #[test]
    fn a_finished_game_without_a_side_is_neither_good_nor_bad() {
        let said = |answer: &Answer, past| finished(answer, "CHI", Some("KC"), past);
        let either = said(&Answer::EitherWay, false);
        assert_eq!(either.outcome, Outcome::NoMatter);
        assert_eq!(either.label, "Could have gone either way");
        assert_eq!(
            either.said,
            "We said it could go either way: neither result was proven better for the Bears."
        );
        assert_eq!(
            said(&Answer::EitherWay, true).said,
            "Neither result was proven better for the Bears."
        );
        let never = said(&Answer::CannotMatter, false);
        assert_eq!(never.label, "Couldn't affect the Bears");
        assert_eq!(
            never.said,
            "We said it didn't matter: proven, no result here could change the Bears' seed."
        );
        assert_eq!(
            said(&Answer::CannotMatter, true).said,
            "Proven: no result here could change the Bears' seed."
        );
        // No number anywhere: the swing of a proven side is for the order.
        for answer in [side("curve"), Answer::EitherWay, Answer::CannotMatter] {
            let line = said(&answer, false).said;
            assert!(!line.contains(|c: char| c.is_ascii_digit()), "{line}");
        }
    }
}
