//! A finished game in the week ahead (Jim, 2026-12-14: "each week should
//! just include all the games, if they finish just hide all the prediction
//! stuff or change it to be past tense and make it an accordion so it just
//! shows the final score and if that was good or bad"). The verdicts are
//! the ones our model gave before the week's first kickoff (`played` in
//! `docs/rooting-json.md`).

use dioxus::prelude::*;
use serde::Deserialize;

use crate::data::{percent, swing_percent};
use crate::teams;
use crate::week_ahead::{Tv, line_label_for, tv_label, tv_source};

/// One finished game, as the CLI writes it (`cli/src/week_ahead.rs`).
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Played {
    pub id: String,
    pub gameday: String,
    #[serde(default)]
    pub gametime: Option<String>,
    pub away: String,
    pub home: String,
    pub away_score: u16,
    pub home_score: u16,
    /// The home team's chance before the week began.
    pub home_win_probability: f64,
    pub champion: Verdict,
    #[serde(default)]
    pub spread_line: Option<f64>,
    #[serde(default)]
    pub tv: Option<Tv>,
}

/// A goal's verdict on a game before it was played.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Verdict {
    pub root_for: Option<String>,
    pub tier: String,
    pub swing: f64,
}

/// What the result meant for the fan's team.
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

impl Played {
    /// The winner's abbreviation, or `None` for a tie.
    pub fn winner(&self) -> Option<&str> {
        match self.home_score.cmp(&self.away_score) {
            std::cmp::Ordering::Greater => Some(&self.home),
            std::cmp::Ordering::Less => Some(&self.away),
            std::cmp::Ordering::Equal => None,
        }
    }

    /// "Chiefs 27, Bills 20", the winner first.
    pub fn score_line(&self) -> String {
        let away = (teams::nickname(&self.away), self.away_score);
        let home = (teams::nickname(&self.home), self.home_score);
        let (first, second) = if self.away_score > self.home_score {
            (away, home)
        } else {
            (home, away)
        };
        format!("{} {}, {} {}", first.0, first.1, second.0, second.1)
    }

    /// Whether the result was good or bad for the team, on the Super Bowl
    /// goal.
    pub fn outcome(&self) -> Outcome {
        match (&self.champion.root_for, self.winner()) {
            (None, _) => Outcome::NoMatter,
            (Some(_), None) => Outcome::Tie,
            (Some(root), Some(winner)) if root == winner => Outcome::Good,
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

/// What we said before the game, in the past tense.
pub fn said_before(game: &Played) -> String {
    match &game.champion.root_for {
        Some(team) => format!(
            "We rooted for the {}: {} Super Bowl odds.",
            teams::nickname(team),
            swing_percent(game.champion.swing)
        ),
        None if game.champion.tier == "none" => "We said it couldn't matter.".to_string(),
        None => "We said it didn't matter.".to_string(),
    }
}

/// "We had the Bills 59% to win."
pub fn chance_before(game: &Played) -> String {
    let home = game.home_win_probability;
    let (team, chance) = if home >= 0.5 {
        (&game.home, home)
    } else {
        (&game.away, 1.0 - home)
    };
    format!(
        "We had the {} {} to win.",
        teams::nickname(team),
        percent(chance)
    )
}

/// A finished game: the score and what it meant, opening onto what we
/// said before it.
#[component]
pub fn FinalGame(game: Played, team: String) -> Element {
    let nick = teams::nickname(&team).to_string();
    let own = game.away == team || game.home == team;
    let outcome = game.outcome();
    let label = outcome_label(outcome, &game.champion.tier, &nick);
    let pill = match outcome {
        Outcome::Good => "ds-pill week-matters week-good",
        Outcome::Bad => "ds-pill week-matters week-bad",
        Outcome::Tie | Outcome::NoMatter => "ds-pill week-matters",
    };
    let line = line_label_for(game.spread_line, &game.home, &game.away);
    let tv = tv_label(game.tv.as_ref());
    let source = tv_source(game.tv.as_ref());
    rsx! {
        li { class: if own { "week-game final own" } else { "week-game final" }, "data-game": "{game.id}",
            details { class: "week-final",
                summary {
                    span { class: "ds-num week-time", "Final" }
                    span { class: "ds-num teams", "{game.score_line()}" }
                    span { class: "{pill}", "{label}" }
                }
                div { class: "week-before",
                    p { "{said_before(&game)}" }
                    p { class: "meta",
                        if let Some(text) = line {
                            "The line was {text}. "
                        }
                        "{chance_before(&game)}"
                    }
                    p { class: "week-tv",
                        "Was on {tv}"
                        if let Some((text, url)) = source {
                            span { class: "watch-source",
                                " ({text}"
                                if let Some(url) = url {
                                    ", "
                                    a { href: "{url}", rel: "noopener", "source" }
                                }
                                ")"
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game(away_score: u16, home_score: u16, root: Option<&str>, tier: &str) -> Played {
        Played {
            id: "2026_15_KC_BUF".to_string(),
            gameday: "2026-12-13".to_string(),
            gametime: Some("20:20".to_string()),
            away: "KC".to_string(),
            home: "BUF".to_string(),
            away_score,
            home_score,
            home_win_probability: 0.59,
            champion: Verdict {
                root_for: root.map(str::to_string),
                tier: tier.to_string(),
                swing: -0.0019,
            },
            spread_line: Some(-3.5),
            tv: None,
        }
    }

    #[test]
    fn the_result_is_good_or_bad_for_the_team() {
        assert_eq!(game(27, 20, Some("KC"), "matters").outcome(), Outcome::Good);
        assert_eq!(game(20, 27, Some("KC"), "matters").outcome(), Outcome::Bad);
        assert_eq!(game(20, 20, Some("KC"), "matters").outcome(), Outcome::Tie);
        assert_eq!(
            game(27, 20, None, "negligible").outcome(),
            Outcome::NoMatter
        );
        assert_eq!(
            outcome_label(Outcome::Good, "matters", "Bears"),
            "Good for the Bears"
        );
        assert_eq!(
            outcome_label(Outcome::Bad, "small", "Bears"),
            "Bad for the Bears"
        );
        assert_eq!(
            outcome_label(Outcome::NoMatter, "none", "Bears"),
            "Couldn't affect the Bears"
        );
        assert_eq!(
            outcome_label(Outcome::NoMatter, "negligible", "Bears"),
            "Barely mattered to the Bears"
        );
    }

    #[test]
    fn the_score_puts_the_winner_first_and_the_rest_is_past_tense() {
        assert_eq!(
            game(27, 20, None, "none").score_line(),
            "Chiefs 27, Bills 20"
        );
        assert_eq!(
            game(17, 24, None, "none").score_line(),
            "Bills 24, Chiefs 17"
        );
        assert_eq!(
            said_before(&game(27, 20, Some("KC"), "matters")),
            "We rooted for the Chiefs: +0.19% Super Bowl odds."
        );
        assert_eq!(
            said_before(&game(27, 20, None, "none")),
            "We said it couldn't matter."
        );
        assert_eq!(
            chance_before(&game(27, 20, None, "none")),
            "We had the Bills 59% to win."
        );
    }
}
