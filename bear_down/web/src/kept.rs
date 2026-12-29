//! The last live scores and odds answer, kept in the tab for the next page
//! load (BEAR-015). Sports fans reload over and over; before this each
//! reload asked the API for both, so a handful in a few seconds ran into our
//! own limits (6 calls a minute a pass, 20 requests in 10 seconds an
//! address) and the cards fell back to "In progress". Now a reload shows
//! what the tab has at once, and asks again only when the last ask is old
//! enough, however many times the fan reloads. The scores keep their age, so
//! the trust rules in `live.rs` (Delayed, taken down) hold as before.
//!
//! Kept in `sessionStorage`: one tab, gone when it closes, sent nowhere.
//! The rules are pure and tested natively.

use std::collections::BTreeMap;

use bear_down_core::live_words;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::live::{Feed, TAKEN_DOWN_AFTER_SECONDS};
use crate::session_storage;

pub const SCORES_KEY: &str = "bear_down.scores";
const ODDS_KEY: &str = "bear_down.odds";

/// After asking for scores, a reload waits out at most this long before it
/// asks again: the page's own pace while a game is on.
const ASK_EVERY_MS: f64 = 15_000.0;
/// Scores with no game on (finals, kickoffs) show for this long.
const SETTLED_FOR_MS: f64 = 3_600_000.0;
/// An odds answer is good for this long. One a minute beside four asks for
/// scores stays within a pass's 6 calls.
const ODDS_FOR_MS: f64 = 60_000.0;
/// And no answer for this long.
const NO_ODDS_FOR_MS: f64 = 15_000.0;

/// The last scores.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Scores {
    pub feed: Feed,
    /// When they were read, in ms since 1970.
    at_ms: f64,
    /// When the page may ask again.
    ask_at_ms: f64,
    /// The words on each game's card, by nflverse id, so a reload shows them
    /// before the app is here (`public/first-score.js`).
    #[serde(default)]
    cards: BTreeMap<String, String>,
}

impl Scores {
    fn new(feed: Feed, now_ms: f64) -> Self {
        let cards = feed
            .games
            .iter()
            .filter_map(|game| {
                let score = feed.score(&game.id, now_ms)?;
                Some((
                    game.id.clone(),
                    live_words::card(&score.line, &score.detail),
                ))
            })
            .collect();
        Self {
            cards,
            feed,
            at_ms: now_ms,
            ask_at_ms: now_ms + ASK_EVERY_MS,
        }
    }

    /// Whether a page that opens at `now_ms` may show them. Not once the
    /// trust rules would hide them, nor when the clock went back.
    fn usable(&self, now_ms: f64) -> bool {
        let good_for = if self.feed.any_on() {
            TAKEN_DOWN_AFTER_SECONDS * 1000.0
        } else {
            SETTLED_FOR_MS
        };
        (0.0..=good_for).contains(&(now_ms - self.at_ms))
    }

    /// Whole seconds from `now_ms` until the page may ask again.
    pub fn wait_seconds(&self, now_ms: f64) -> u32 {
        let ms = (self.ask_at_ms - now_ms).clamp(0.0, ASK_EVERY_MS);
        // From 0 to 15.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let seconds = (ms / 1000.0).ceil() as u32;
        seconds
    }
}

/// What the odds API last said about a team's guide.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
struct Odds {
    team: String,
    /// The API's status and body, or why it gave none.
    answer: Result<(u16, String), String>,
    at_ms: f64,
}

impl Odds {
    fn usable(&self, team: &str, now_ms: f64) -> bool {
        let good_for = match self.answer {
            Ok((200 | 404, _)) => ODDS_FOR_MS,
            _ => NO_ODDS_FOR_MS,
        };
        self.team == team && (0.0..good_for).contains(&(now_ms - self.at_ms))
    }
}

fn load<T: DeserializeOwned>(key: &str) -> Option<T> {
    let text = session_storage()?.get_item(key).ok().flatten()?;
    serde_json::from_str(&text).ok()
}

/// Without storage, or with it full, the next page load just asks.
fn save<T: Serialize>(key: &str, value: &T) {
    if let (Some(storage), Ok(text)) = (session_storage(), serde_json::to_string(value)) {
        let _ = storage.set_item(key, &text);
    }
}

/// The scores this page can open with.
pub fn scores() -> Option<Scores> {
    load(SCORES_KEY).filter(|s: &Scores| s.usable(js_sys::Date::now()))
}

/// Keeps `feed`, just read, for the next page load.
pub fn keep_scores(feed: &Feed) {
    save(SCORES_KEY, &Scores::new(feed.clone(), js_sys::Date::now()));
}

/// An ask for scores just failed: the next page load doesn't repeat it at
/// once either.
pub fn missed_scores() {
    if let Some(mut kept) = scores() {
        kept.ask_at_ms = js_sys::Date::now() + ASK_EVERY_MS;
        save(SCORES_KEY, &kept);
    }
}

/// What the odds API said about `team` moments ago, if this tab asked.
pub fn odds(team: &str) -> Option<Result<(u16, String), String>> {
    load(ODDS_KEY)
        .filter(|o: &Odds| o.usable(team, js_sys::Date::now()))
        .map(|o| o.answer)
}

/// Keeps the odds API's `answer` about `team` for the next page load.
pub fn keep_odds(team: &str, answer: &Result<(u16, String), String>) {
    save(
        ODDS_KEY,
        &Odds {
            team: team.to_string(),
            answer: answer.clone(),
            at_ms: js_sys::Date::now(),
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: f64 = 1_798_398_000_000.0;

    fn feed() -> Feed {
        Feed::parse(include_str!("../../live/fixtures/sunday-in-progress.json"))
            .unwrap_or_else(|e| panic!("{e}"))
    }

    #[test]
    fn reloading_over_and_over_asks_no_more_than_an_open_page() {
        let mut kept = Scores::new(feed(), NOW);
        let mut asks = 0;
        // A reload every half second for a minute.
        for n in 1..=120 {
            let now = NOW + f64::from(n) * 500.0;
            assert!(kept.usable(now));
            if kept.wait_seconds(now) == 0 {
                asks += 1;
                kept = Scores::new(feed(), now);
            }
        }
        assert_eq!(asks, 4);
    }

    #[test]
    fn scores_of_a_game_on_are_used_only_until_they_would_be_hidden() {
        let kept = Scores::new(feed(), NOW);
        assert_eq!(kept.wait_seconds(NOW), 15);
        assert_eq!(kept.wait_seconds(NOW + 14_200.0), 1);
        assert_eq!(kept.wait_seconds(NOW + 15_000.0), 0);
        assert!(kept.usable(NOW + 120_000.0));
        assert!(!kept.usable(NOW + 120_001.0));
        // The clock went back.
        assert!(!kept.usable(NOW - 1.0));
    }

    #[test]
    fn finals_alone_are_used_for_an_hour() {
        let mut feed = feed();
        feed.games.retain(|g| !g.is_on());
        let kept = Scores::new(feed, NOW);
        assert!(kept.usable(NOW + SETTLED_FOR_MS));
        assert!(!kept.usable(NOW + SETTLED_FOR_MS + 1.0));
    }

    #[test]
    fn scores_read_back_as_they_were_kept() {
        let kept = Scores::new(feed(), NOW);
        let text = serde_json::to_string(&kept).unwrap_or_default();
        assert_eq!(serde_json::from_str::<Scores>(&text).ok(), Some(kept));
        // Another version of the page wrote something else.
        assert!(serde_json::from_str::<Scores>(r#"{"feed":{}}"#).is_err());
    }

    #[test]
    fn an_odds_answer_is_used_for_a_minute_and_a_failure_for_15_seconds() {
        let odds = |answer| Odds {
            team: "CHI".into(),
            answer,
            at_ms: NOW,
        };
        for status in [200, 404] {
            let kept = odds(Ok((status, String::new())));
            assert!(kept.usable("CHI", NOW + 59_000.0));
            assert!(!kept.usable("CHI", NOW + 60_000.0));
            assert!(!kept.usable("GB", NOW));
        }
        for answer in [Ok((429, String::new())), Err("no site pass".into())] {
            assert!(odds(answer.clone()).usable("CHI", NOW + 14_000.0));
            assert!(!odds(answer).usable("CHI", NOW + 15_000.0));
        }
    }
}
