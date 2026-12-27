//! The standings and the season's finals, newer than the last deploy
//! (BEAR-019, `docs/rooting-json.md`, "Between deploys"). The site writes
//! `/standings` and `/results.json` only when it deploys, while the odds
//! follow each final, so the site could call a team 12-3 on one page and
//! 11-3 on another. So once a final is in nflverse's games, and each morning
//! in season, the `Oddsmaker` asks the odds Container for both as they are
//! now, and keeps the last good ones. `GET /api/standings` hands the page to
//! `/standings` (`web/public/newer.js`) and `GET /api/results` the finals to
//! the live playoff picture (`web/src/picture.rs`). Only nflverse's finals
//! are in them, never the live source's.
//!
//! Plain Rust, so `cargo test` checks it natively; `glue/oddsmaker.rs`
//! connects it to the Workers runtime.

use bear_down_core::picture::{FORMAT, Results};
use serde::{Deserialize, Serialize};

use crate::injuries::only_words;
use crate::time;

/// The paths on the site's own host: the page, and the finals.
pub const PATH: &str = "/api/standings";
pub const RESULTS_PATH: &str = "/api/results";

/// The most finals a regular season has: 18 weeks of 16 games is more.
const MAX_FINALS: usize = 300;

/// What `bear_down compute serve` answers `POST /standings`
/// (`cli/src/compute/standings.rs`, `Answer`).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Answer {
    /// When the games were read, RFC 3339 UTC.
    pub built_at: String,
    pub title: String,
    /// The HTML in the page's `<main>`.
    pub body: String,
    pub results: Results,
}

/// The page as `GET /api/standings` answers it.
#[derive(Debug, Serialize)]
pub struct Page<'a> {
    pub built_at: &'a str,
    pub title: &'a str,
    pub body: &'a str,
}

impl Answer {
    #[must_use]
    pub fn page(&self) -> Page<'_> {
        Page {
            built_at: &self.built_at,
            title: &self.title,
            body: &self.body,
        }
    }
}

/// How the asks went, for `/infoz`: no game, team or score.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tally {
    /// When the kept standings were read, RFC 3339 UTC.
    pub built_at: Option<String>,
    /// How many finals they count.
    pub finals: usize,
    /// Asks since that gave none.
    pub failed_in_a_row: u32,
}

impl Tally {
    /// Counts one ask: `answer` is what it kept, if anything.
    pub fn asked(&mut self, answer: Option<&Answer>) {
        if let Some(answer) = answer {
            *self = Self {
                built_at: Some(answer.built_at.clone()),
                finals: answer.results.games.len(),
                failed_in_a_row: 0,
            };
        } else {
            self.failed_in_a_row += 1;
        }
    }
}

/// Reads the Container's answer, refusing one that isn't the standings.
///
/// # Errors
///
/// Why it was refused.
pub fn check(answer: &str) -> Result<Answer, &'static str> {
    let answer: Answer = serde_json::from_str(answer).map_err(|_| "not the standings")?;
    if time::parse(&answer.built_at).is_none() {
        return Err("the time isn't RFC 3339");
    }
    only_words(&answer.body)?;
    if answer.results.format != FORMAT || answer.results.generated_at != answer.built_at {
        return Err("the finals aren't this answer's");
    }
    if answer.results.games.len() > MAX_FINALS {
        return Err("too many finals");
    }
    Ok(answer)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answer() -> serde_json::Value {
        serde_json::json!({
            "built_at": "2026-12-27T21:20:00Z",
            "title": "2026 NFL standings",
            "body": "<h1>2026 NFL standings</h1>\n<p class=\"behind\" data-stale-after=\"2026-12-28T01:20:00Z\" hidden></p>\n",
            "results": {
                "format": "bear-down-results/1",
                "generated_at": "2026-12-27T21:20:00Z",
                "season": 2026,
                "games": [{"id": "2026_16_GB_CHI", "away": "GB", "home": "CHI", "winner": "home"}],
            },
        })
    }

    #[test]
    fn keeps_only_the_standings() {
        let good = check(&answer().to_string());
        let good = good.unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(good.results.games.len(), 1);
        // The page is served without the finals.
        let page = serde_json::to_value(good.page()).unwrap_or_default();
        assert_eq!(page["title"], "2026 NFL standings");
        assert!(page.get("results").is_none());

        assert!(check(r#"{"error":"nflverse didn't answer"}"#).is_err());
        let with = |path: &str, value: serde_json::Value| {
            let mut changed = answer();
            if let Some(field) = changed.pointer_mut(path) {
                *field = value;
            }
            check(&changed.to_string())
        };
        assert!(with("/built_at", "today".into()).is_err());
        assert!(with("/body", "".into()).is_err());
        assert!(with("/body", "<h1>x</h1><script src=/x.js></script>".into()).is_err());
        assert!(
            with(
                "/body",
                "<h1>x</h1><a href=\"https://evil.example\">".into()
            )
            .is_err()
        );
        assert!(with("/results/format", "bear-down-results/2".into()).is_err());
        assert!(with("/results/generated_at", "2026-12-20T21:20:00Z".into()).is_err());
        let game = answer()["results"]["games"][0].clone();
        assert!(with("/results/games", vec![game; MAX_FINALS + 1].into()).is_err());
    }

    #[test]
    fn a_failed_ask_keeps_the_last_good_standings() {
        let good = check(&answer().to_string()).unwrap_or_else(|e| panic!("{e}"));
        let mut tally = Tally::default();
        tally.asked(Some(&good));
        tally.asked(None);
        tally.asked(None);
        assert_eq!(tally.built_at.as_deref(), Some("2026-12-27T21:20:00Z"));
        assert_eq!((tally.finals, tally.failed_in_a_row), (1, 2));
        tally.asked(Some(&good));
        assert_eq!(tally.failed_in_a_row, 0);
    }
}
