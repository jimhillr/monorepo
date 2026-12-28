//! Schedule (BEAR-018, decision 0021): every word of the week's games, for
//! `WeekAhead` and `FinalGame` in `web/src/week_ahead.rs` and
//! `web/src/week_final.rs` and for `cli/src/places/schedule.rs`, which each
//! draw it from `rooting.json` (`games` and `played` in
//! `docs/rooting-json.md`).

use super::{gain, percent};
use crate::Tier;
use crate::kickoff::{self, Status};
use crate::names::nickname;

/// The sentence under the heading.
pub const EXPLAIN: &str = "Tap a finished game for what we said before it.";

/// The same for a past week, whose picks are worked out again with today's
/// model.
pub const EXPLAIN_PAST: &str =
    "Tap a game for what today's model says of it from the results before that week.";

/// What the section says when the week has no games.
pub const NO_GAMES: &str = "No games this week.";

/// A finished game's time column.
pub const FINAL: &str = "Final";

/// The time column of a game on now, without a live score.
pub const IN_PROGRESS: &str = "In progress";

/// The time column of a game that is over, without a live final.
pub const PLAYED: &str = "Played";

/// The pill on a game that is over but not yet in the guide.
pub const UPDATING: &str = "Played, updating soon";

/// The heading: "Schedule: Week 16", from the guide's own ("Week 16, 2026
/// season"), on one line of a phone.
pub fn heading(when: &str) -> String {
    let week = when.split_once(", ").map_or(when, |(week, _)| week);
    format!("Schedule: {week}")
}

/// The small print at the foot of the section.
pub fn source_line(updated: &str) -> String {
    format!(
        "Games, times and lines: nflverse (CC-BY-4.0). Chances and picks: ours. Updated {updated}."
    )
}

/// What the section says when the guide missed its expected update.
pub fn stale_line(updated: &str) -> String {
    format!("Not updated since {updated}: times or channels may have changed.")
}

/// The kickoff time alone ("1:00 PM ET"), or "Time not set".
pub fn time_label(gameday: &str, gametime: Option<&str>) -> String {
    let full = kickoff::label(gameday, gametime);
    match full.split_once(" \u{b7} ") {
        Some((_, time)) => time.to_string(),
        None => "Time not set".to_string(),
    }
}

/// The time column of a game the guide has no result for, by the clock:
/// its kickoff time, "In progress" or "Played".
pub fn clock_label(status: Status, gameday: &str, gametime: Option<&str>) -> String {
    match status {
        Status::Upcoming => time_label(gameday, gametime),
        Status::InProgress => IN_PROGRESS.to_string(),
        Status::Played => PLAYED.to_string(),
    }
}

/// The line and our chance on a game the guide has no result for, in the
/// past tense once it has kicked off: both were for before it.
pub fn odds_line(
    status: Status,
    spread_line: Option<f64>,
    home_win_probability: f64,
    home: &str,
    away: &str,
) -> String {
    let line = line_label(spread_line, home, away);
    if status == Status::Upcoming {
        line.map(|text| line_prefix(&text)).unwrap_or_default()
            + &chance_label(home_win_probability, home, away)
    } else {
        line.map(|text| line_was(&text)).unwrap_or_default()
            + &chance_before(home_win_probability, home, away)
    }
}

/// Who shows a game the guide has no result for: "TV: CBS", or "Was on
/// CBS" once it is over.
pub fn on_tv(status: Status, tv: &str) -> String {
    if status == Status::Played {
        was_on(tv)
    } else {
        tv_line(tv)
    }
}

/// "Chiefs at Bears".
pub fn matchup(away: &str, home: &str) -> String {
    format!("{} at {}", nickname(away), nickname(home))
}

/// The betting line in words: "Chiefs by 3.5", "Pick'em", or `None`
/// without one. nflverse gives the home team's expected margin.
pub fn line_label(spread_line: Option<f64>, home: &str, away: &str) -> Option<String> {
    let line = spread_line?;
    if line == 0.0 {
        return Some("Pick'em".to_string());
    }
    let favorite = if line > 0.0 { home } else { away };
    Some(format!("{} by {}", nickname(favorite), line.abs()))
}

/// The line before the chance on a game still to come: "Line: Chiefs by
/// 3.5 · ".
pub fn line_prefix(line: &str) -> String {
    format!("Line: {line} \u{b7} ")
}

/// The favorite's win chance: "Chiefs 62% to win".
pub fn chance_label(home_win_probability: f64, home: &str, away: &str) -> String {
    let (team, chance) = if home_win_probability >= 0.5 {
        (home, home_win_probability)
    } else {
        (away, 1.0 - home_win_probability)
    };
    format!("{} {} to win", nickname(team), percent(chance))
}

/// A channel or stream code from the data files, in words.
pub fn outlet_name(code: &str) -> &str {
    match code {
        "NFLN" => "NFL Network",
        "PRIME" => "Prime Video",
        "NETFLIX" => "Netflix",
        "YOUTUBE" => "YouTube",
        "PEACOCK" => "Peacock",
        "LOCAL" => "local station",
        other => other,
    }
}

/// Who shows the game, from its outlets (`None` when the guide doesn't
/// list the game's channel): "CBS, in some markets", "Prime Video", or
/// why it isn't known.
pub fn tv_label(outlets: Option<&[String]>, regional: bool) -> String {
    let Some(outlets) = outlets else {
        return "not listed".to_string();
    };
    if outlets.is_empty() {
        return "not set yet".to_string();
    }
    let names: Vec<&str> = outlets.iter().map(|code| outlet_name(code)).collect();
    let names = names.join(", ");
    if regional {
        format!("{names}, in some markets")
    } else {
        names
    }
}

/// "TV: CBS", on a game still to come.
pub fn tv_line(tv: &str) -> String {
    format!("TV: {tv}")
}

/// Where a listed channel comes from, for the small print after it: the
/// season file's date and link, or the league's rule (`source` `None`).
pub fn tv_source(source: Option<&str>, checked: Option<&str>) -> (String, Option<String>) {
    let Some(source) = source else {
        return ("Sunday afternoon rule".to_string(), None);
    };
    let date = checked.map_or_else(
        || "checked".to_string(),
        |day| format!("checked {}", kickoff::label(day, None)),
    );
    let url = source
        .find("https://")
        .map(|at| source[at..].trim().to_string());
    (date, url)
}

/// The pick on a game: "Root for the Bears", or "Probably the Bears" when
/// the pick could flip under another setting (`lean`).
pub fn pick_label(nick: &str, lean: bool) -> String {
    if lean {
        format!("Probably the {nick}")
    } else {
        format!("Root for the {nick}")
    }
}

/// The verdict shown when there is no team to root for.
pub fn no_pick_label(tier: Tier) -> &'static str {
    match tier {
        Tier::None => "Can't matter",
        Tier::Small => "Too close to call",
        Tier::Matters | Tier::Negligible => "Doesn't matter",
    }
}

/// How much a game matters, with a pick: "Root for the Bears · +1.2%
/// Super Bowl odds".
pub fn matters_label(nick: &str, lean: bool, swing: f64, odds: &str) -> String {
    format!("{} \u{b7} {} {odds}", pick_label(nick, lean), gain(swing))
}

/// What a finished game meant for the fan's team.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The team we rooted for won.
    Good,
    /// The other team won.
    Bad,
    /// It ended in a tie, so neither result we measured happened.
    Tie,
    /// We said it didn't matter, or couldn't.
    NoMatter,
}

impl Outcome {
    /// The outcome from whom we rooted for and who won (`None`: a tie).
    pub fn of(root_for: Option<&str>, winner: Option<&str>) -> Outcome {
        match (root_for, winner) {
            (None, _) => Outcome::NoMatter,
            (Some(_), None) => Outcome::Tie,
            (Some(root), Some(won)) if root == won => Outcome::Good,
            (Some(_), Some(_)) => Outcome::Bad,
        }
    }
}

/// The pill on a finished game: "Good for the Bears".
pub fn outcome_label(outcome: Outcome, tier: &str, nick: &str) -> String {
    match outcome {
        Outcome::Good => format!("Good for the {nick}"),
        Outcome::Bad => format!("Bad for the {nick}"),
        Outcome::Tie => "A tie: neither result we measured".to_string(),
        Outcome::NoMatter if tier == "none" => format!("Couldn't affect the {nick}"),
        Outcome::NoMatter => format!("Barely mattered to the {nick}"),
    }
}

/// "Chiefs 27, Bills 20", the winner first.
pub fn score_line(away: &str, away_score: u16, home: &str, home_score: u16) -> String {
    let away = (nickname(away), away_score);
    let home = (nickname(home), home_score);
    let (first, second) = if away.1 > home.1 {
        (away, home)
    } else {
        (home, away)
    };
    format!("{} {}, {} {}", first.0, first.1, second.0, second.1)
}

/// What we said before a finished game, in the past tense, on the Super
/// Bowl goal.
pub fn said_before(root_for: Option<&str>, swing: f64, tier: &str) -> String {
    match root_for {
        Some(team) => format!(
            "We rooted for the {}: {} Super Bowl odds.",
            nickname(team),
            gain(swing)
        ),
        None if tier == "none" => "We said it couldn't matter.".to_string(),
        None => "We said it didn't matter.".to_string(),
    }
}

/// What today's model makes of a past week's game, whose guide is worked out
/// again from the results before that week.
pub fn model_said(root_for: Option<&str>, swing: f64, tier: &str) -> String {
    match root_for {
        Some(team) => format!(
            "Root for the {}: {} Super Bowl odds.",
            nickname(team),
            gain(swing)
        ),
        None if tier == "none" => "It couldn't matter.".to_string(),
        None => "It didn't matter.".to_string(),
    }
}

/// "The line was Chiefs by 3.5. ", before the chance we gave.
pub fn line_was(line: &str) -> String {
    format!("The line was {line}. ")
}

/// "We had the Bills 59% to win."
pub fn chance_before(home_win_probability: f64, home: &str, away: &str) -> String {
    format!(
        "We had the {}.",
        chance_label(home_win_probability, home, away)
    )
}

/// "Was on CBS", on a finished game.
pub fn was_on(tv: &str) -> String {
    format!("Was on {tv}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_line_and_chance_name_the_favorite() {
        assert_eq!(
            line_label(Some(-3.5), "CHI", "KC").as_deref(),
            Some("Chiefs by 3.5")
        );
        assert_eq!(
            line_label(Some(7.0), "CHI", "KC").as_deref(),
            Some("Bears by 7")
        );
        assert_eq!(
            line_label(Some(0.0), "CHI", "KC").as_deref(),
            Some("Pick'em")
        );
        assert_eq!(line_label(None, "CHI", "KC"), None);
        assert_eq!(chance_label(0.38, "CHI", "KC"), "Chiefs 62% to win");
        assert_eq!(
            chance_before(0.59, "BUF", "KC"),
            "We had the Bills 59% to win."
        );
        assert_eq!(line_prefix("Pick'em"), "Line: Pick'em \u{b7} ");
        assert_eq!(matchup("KC", "CHI"), "Chiefs at Bears");
    }

    #[test]
    fn times_read_alone_or_say_they_are_not_set() {
        assert_eq!(time_label("2026-12-20", Some("13:00")), "1:00 PM ET");
        assert_eq!(time_label("2026-12-20", None), "Time not set");
    }

    #[test]
    fn a_game_that_has_kicked_off_is_never_still_to_come() {
        let clock = |status| clock_label(status, "2026-12-20", Some("13:00"));
        assert_eq!(clock(Status::Upcoming), "1:00 PM ET");
        assert_eq!(clock(Status::InProgress), "In progress");
        assert_eq!(clock(Status::Played), "Played");
        let odds = |status| odds_line(status, Some(7.0), 0.62, "CHI", "KC");
        assert_eq!(
            odds(Status::Upcoming),
            "Line: Bears by 7 \u{b7} Bears 62% to win"
        );
        assert_eq!(
            odds(Status::InProgress),
            "The line was Bears by 7. We had the Bears 62% to win."
        );
        assert_eq!(on_tv(Status::InProgress, "CBS"), "TV: CBS");
        assert_eq!(on_tv(Status::Played, "CBS"), "Was on CBS");
    }

    #[test]
    fn tv_says_who_shows_it_and_where_that_comes_from() {
        let cbs = ["CBS".to_string()];
        assert_eq!(tv_label(Some(&cbs), true), "CBS, in some markets");
        assert_eq!(tv_label(Some(&["PRIME".to_string()]), false), "Prime Video");
        assert_eq!(tv_label(Some(&[]), false), "not set yet");
        assert_eq!(tv_label(None, false), "not listed");
        assert_eq!(
            tv_source(None, None),
            ("Sunday afternoon rule".to_string(), None)
        );
        assert_eq!(
            tv_source(
                Some("Thursday night window: https://example.com/tnf"),
                Some("2026-12-05")
            ),
            (
                "checked Sat, Dec 5".to_string(),
                Some("https://example.com/tnf".to_string())
            )
        );
        assert_eq!(
            tv_source(Some("league"), None),
            ("checked".to_string(), None)
        );
    }

    #[test]
    fn picks_say_how_much_a_game_matters() {
        assert_eq!(
            matters_label("Bears", false, -0.0123, "Super Bowl odds"),
            "Root for the Bears \u{b7} +1.2% Super Bowl odds"
        );
        assert!(matters_label("Bears", true, 0.02, "playoff odds").starts_with("Probably the"));
        assert_eq!(no_pick_label(Tier::None), "Can't matter");
        assert_eq!(no_pick_label(Tier::Small), "Too close to call");
        assert_eq!(no_pick_label(Tier::Negligible), "Doesn't matter");
    }

    #[test]
    fn a_finished_game_says_what_it_meant() {
        assert_eq!(Outcome::of(Some("KC"), Some("KC")), Outcome::Good);
        assert_eq!(Outcome::of(Some("KC"), Some("BUF")), Outcome::Bad);
        assert_eq!(Outcome::of(Some("KC"), None), Outcome::Tie);
        assert_eq!(Outcome::of(None, Some("KC")), Outcome::NoMatter);
        assert_eq!(
            outcome_label(Outcome::Good, "matters", "Bears"),
            "Good for the Bears"
        );
        assert_eq!(
            outcome_label(Outcome::NoMatter, "none", "Bears"),
            "Couldn't affect the Bears"
        );
        assert_eq!(
            outcome_label(Outcome::NoMatter, "negligible", "Bears"),
            "Barely mattered to the Bears"
        );
        assert_eq!(score_line("KC", 27, "BUF", 20), "Chiefs 27, Bills 20");
        assert_eq!(score_line("KC", 17, "BUF", 24), "Bills 24, Chiefs 17");
        assert_eq!(
            said_before(Some("KC"), -0.0019, "matters"),
            "We rooted for the Chiefs: +0.19% Super Bowl odds."
        );
        assert_eq!(
            said_before(None, 0.0, "none"),
            "We said it couldn't matter."
        );
        assert_eq!(said_before(None, 0.0, "small"), "We said it didn't matter.");
        assert_eq!(line_was("Chiefs by 3.5"), "The line was Chiefs by 3.5. ");
        assert_eq!(was_on("not listed"), "Was on not listed");
    }
}
