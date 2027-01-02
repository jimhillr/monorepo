//! A finished game in the week ahead (Jim, 2026-12-14: "each week should
//! just include all the games, if they finish just hide all the prediction
//! stuff or change it to be past tense and make it an accordion so it just
//! shows the final score and if that was good or bad"). The verdicts are
//! the ones our model gave before the week's first kickoff (`played` in
//! `docs/rooting-json.md`).

use dioxus::prelude::*;
use serde::Deserialize;

use bear_down_core::words::schedule as words;
pub use bear_down_core::words::schedule::{Outcome, outcome_label};

use crate::game_links::GameLinks;
use crate::proven_picks::Answer;
use crate::schedule_words;
use crate::teams;
use crate::week_ahead::{Tv, tv_label, tv_source};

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
    pub champion: Verdict,
    /// The side the rules alone took before the week's first game, where
    /// they took one (decision 0024). Missing in older files.
    #[serde(default)]
    pub by_rules: Option<String>,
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
        words::score_line(&self.away, self.away_score, &self.home, self.home_score)
    }

    /// Whether the result was good or bad for the team, on the Super Bowl
    /// goal.
    pub fn outcome(&self) -> Outcome {
        Outcome::of(self.champion.root_for.as_deref(), self.winner())
    }
}

/// What we said before the game, in the past tense.
pub fn said_before(game: &Played) -> String {
    words::said_before(
        game.champion.root_for.as_deref(),
        game.champion.swing,
        &game.champion.tier,
    )
}

/// A finished game: the score and what it meant, opening onto what we
/// said before it.
#[component]
pub fn FinalGame(
    game: Played,
    team: String,
    /// A past week's, whose verdict is today's model's, not what the page
    /// said then.
    #[props(default)]
    past: bool,
    /// What the calculator said of it before the week's first game, in place
    /// of the estimate (decision 0027).
    #[props(default)]
    answer: Option<Answer>,
) -> Element {
    let nick = teams::nickname(&team).to_string();
    let own = game.away == team || game.home == team;
    let settled = schedule_words::finished_without_odds(
        answer,
        game.by_rules.as_deref(),
        (&team, own),
        game.winner(),
        past,
    );
    let outcome = settled
        .as_ref()
        .map_or_else(|| game.outcome(), |said| said.outcome);
    let label = match &settled {
        Some(said) => said.label.clone(),
        None => outcome_label(outcome, &game.champion.tier, &nick),
    };
    let pill = match outcome {
        Outcome::Good => "ds-pill week-matters week-good",
        Outcome::Bad => "ds-pill week-matters week-bad",
        Outcome::Tie | Outcome::NoMatter => "ds-pill week-matters",
    };
    let said = if let Some(said) = settled {
        said.said
    } else if past {
        words::model_said(
            game.champion.root_for.as_deref(),
            game.champion.swing,
            &game.champion.tier,
        )
    } else {
        said_before(&game)
    };
    let tv = tv_label(game.tv.as_ref());
    let source = tv_source(game.tv.as_ref());
    rsx! {
        li { class: if own { "week-game final own" } else { "week-game final" }, "data-game": "{game.id}",
            details { class: "week-final",
                summary {
                    span { class: "ds-num week-time", "{words::FINAL}" }
                    span { class: "ds-num teams", "{game.score_line()}" }
                    span { class: "{pill}", "{label}" }
                }
                div { class: "week-before",
                    p { "{said}" }
                    // The archive's guides don't list channels.
                    if !past || game.tv.is_some() {
                    p { class: "week-tv",
                        "{words::was_on(&tv)}"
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
                    GameLinks { id: game.id.clone(), team: team.clone() }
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
            champion: Verdict {
                root_for: root.map(str::to_string),
                tier: tier.to_string(),
                swing: -0.0019,
            },
            by_rules: None,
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
    }
}
