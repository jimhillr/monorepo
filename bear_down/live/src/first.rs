//! The first score ([performance rule](../../../performance/docs/rules.md)
//! PERF-304): `POST /v1/live/first` answers a page that has just opened in
//! one round trip, before its app has started (`web/public/first-score.js`).
//! The page sends the site passes it keeps, one for each network it was on,
//! and says that it takes the scores without one (`unchecked`). The answer has
//! the scores' words for each card, the `bear-down-live/1` file itself and,
//! when one of the passes works here, the pass to go on with.
//!
//! So a first visit costs one request too: the visitor check runs once the
//! score is on screen, and guards every later read (cost decision 0007). An
//! address gets only a few answers without a pass (`src/clients.rs`), and
//! only to what looks like our page ([`from_our_page`]). Past them the answer
//! is `403 site_only`, and the page runs the check and sends Turnstile's
//! token here.
//!
//! The body goes as `text/plain`, which a browser sends to another origin
//! without asking first (no CORS preflight), so nothing comes before it on
//! the wire. The pass is checked and counted exactly as on
//! `GET /v1/live/scoreboard.json`. Plain Rust, so the rules are tested.

use std::collections::BTreeMap;

use bear_down_core::live_words;
use pay_gate::turnstile;
use serde::{Deserialize, Serialize};

use crate::format::{FinalCheck, Game, GameState, Scoreboard};

/// The route.
pub const PATH: &str = "/v1/live/first";
/// The most kept passes looked at: home, work and the phone's own network.
pub const MOST_PASSES: usize = 3;

/// The Worker's `[[ratelimits]]` binding that holds back a script with no
/// pass before it costs a Durable Object request (`wrangler.toml`).
pub const LIMITER: &str = "FIRST_LIMITER";

/// What the page asks with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ask {
    /// The passes it keeps, the one used last first, and whether it takes
    /// the scores without a pass when none of them works.
    Passes {
        passes: Vec<String>,
        unchecked: bool,
    },
    /// A token Turnstile just gave it.
    Token(String),
}

#[derive(Deserialize)]
struct Body {
    #[serde(default)]
    passes: Vec<String>,
    #[serde(default)]
    token: Option<String>,
    /// Said outright, because a page from before 2026-12-29 can't read an
    /// answer that has no pass.
    #[serde(default)]
    unchecked: bool,
}

impl Ask {
    /// Reads the request's body; `None` when it asks with nothing.
    #[must_use]
    pub fn parse(body: &str) -> Option<Self> {
        let body: Body = serde_json::from_str(body).ok()?;
        if let Some(token) = body.token {
            return turnstile::plausible_token(&token).then_some(Self::Token(token));
        }
        let mut passes = body.passes;
        passes.truncate(MOST_PASSES);
        let unchecked = body.unchecked;
        (unchecked || !passes.is_empty()).then_some(Self::Passes { passes, unchecked })
    }
}

/// Whether a request looks like it comes from our page: its `Origin` is the
/// site's (`from_the_site`) and the browser says our own site sent it. A
/// script can forge both, so this only filters; the allowance is the guard.
#[must_use]
pub fn from_our_page(from_the_site: bool, sec_fetch_site: Option<&str>) -> bool {
    from_the_site && sec_fetch_site == Some("same-site")
}

/// The pass the page goes on with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kept {
    pub pass: String,
    /// Seconds since 1970.
    pub expires_at: u64,
}

/// The answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct First {
    /// None on an answer without a pass: the page gets one by the check.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pass: Option<Kept>,
    /// Each game's score in the words its card shows, by nflverse id. How
    /// old they are is in `scores`; the page shows none that is too old.
    #[serde(default)]
    pub cards: BTreeMap<String, String>,
    pub scores: Scoreboard,
}

impl First {
    #[must_use]
    pub fn new(pass: Option<Kept>, scores: Scoreboard) -> Self {
        let cards = scores
            .games
            .iter()
            .filter_map(|game| Some((game.id.clone(), words(game)?)))
            .collect();
        Self {
            pass,
            cards,
            scores,
        }
    }
}

/// A game's score as its card words it; `None` with no score to show.
fn words(game: &Game) -> Option<String> {
    let state = match game.state {
        GameState::Scheduled | GameState::Off => return None,
        GameState::InProgress => "in_progress",
        GameState::Halftime => "halftime",
        GameState::Final => "final",
    };
    let check = match game.final_check {
        FinalCheck::Disputed => "disputed",
        FinalCheck::Unchecked | FinalCheck::Confirmed => "",
    };
    let detail = live_words::detail(state, game.period, &game.clock, check)?;
    let line = live_words::line(&game.away, game.away_score, &game.home, game.home_score);
    Some(live_words::card(&line, &detail))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board;
    use crate::source::{Fixture, Source};
    use crate::time;

    #[test]
    fn a_page_asks_with_its_passes_or_a_token() {
        assert_eq!(
            Ask::parse(r#"{"passes":["v1.a.b","v1.c.d"]}"#),
            Some(Ask::Passes {
                passes: vec!["v1.a.b".into(), "v1.c.d".into()],
                unchecked: false
            })
        );
        assert_eq!(
            Ask::parse(r#"{"token":"0.turnstile"}"#),
            Some(Ask::Token("0.turnstile".into()))
        );
        for nothing in [
            "",
            "{}",
            "[]",
            r#"{"passes":[]}"#,
            r#"{"token":""}"#,
            r#"{"unchecked":false}"#,
            r#"{"unchecked":1}"#,
        ] {
            assert_eq!(Ask::parse(nothing), None, "{nothing}");
        }
    }

    #[test]
    fn a_page_says_that_it_takes_the_scores_without_a_pass() {
        assert_eq!(
            Ask::parse(r#"{"passes":[],"unchecked":true}"#),
            Some(Ask::Passes {
                passes: vec![],
                unchecked: true
            })
        );
        assert_eq!(
            Ask::parse(r#"{"passes":["v1.a.b"],"unchecked":true}"#),
            Some(Ask::Passes {
                passes: vec!["v1.a.b".into()],
                unchecked: true
            })
        );
        // A token is always checked.
        assert_eq!(
            Ask::parse(r#"{"token":"0.turnstile","unchecked":true}"#),
            Some(Ask::Token("0.turnstile".into()))
        );
        assert_eq!(Ask::parse(r#"{"token":"","unchecked":true}"#), None);
    }

    #[test]
    fn only_what_looks_like_our_page_may_ask_without_a_pass() {
        assert!(from_our_page(true, Some("same-site")));
        assert!(!from_our_page(false, Some("same-site")));
        for other in [None, Some("cross-site"), Some("same-origin"), Some("none")] {
            assert!(!from_our_page(true, other), "{other:?}");
        }
    }

    #[test]
    fn only_a_few_passes_are_looked_at() {
        let body = serde_json::json!({ "passes": vec!["v1.a.b"; 50] }).to_string();
        let Some(Ask::Passes { passes, .. }) = Ask::parse(&body) else {
            panic!("passes");
        };
        assert_eq!(passes.len(), MOST_PASSES);
    }

    #[test]
    fn the_answer_words_each_game_with_a_score() {
        let games = Fixture.parse(Fixture.built_in()).unwrap_or_default();
        let now = time::parse("2026-12-13T19:42:10Z").unwrap_or_default();
        let scores = board::refresh(None, "fixture", Ok(games), now);
        let pass = Kept {
            pass: "v1.a.b".into(),
            expires_at: 5,
        };
        let without = serde_json::to_value(First::new(None, scores.clone())).unwrap_or_default();
        assert_eq!(without.get("pass"), None);
        assert!(without["cards"].get("2026_15_DET_MIN").is_some());
        let first = First::new(Some(pass), scores);
        assert_eq!(
            first.cards.get("2026_15_DET_MIN").map(String::as_str),
            Some("Lions 17, Vikings 14 \u{b7} Q3 4:12")
        );
        assert_eq!(
            first
                .cards
                .get("2026_15_JAX_HOU")
                .map(|c| c.ends_with("Final")),
            Some(true)
        );
        for game in &first.scores.games {
            let has_score = !matches!(game.state, GameState::Scheduled | GameState::Off);
            assert_eq!(first.cards.contains_key(&game.id), has_score, "{}", game.id);
        }
        let text = serde_json::to_string(&first).unwrap_or_default();
        assert!(text.contains(r#""format":"bear-down-live/1""#));
        assert!(text.len() < 8_192, "{} bytes", text.len());
    }
}
