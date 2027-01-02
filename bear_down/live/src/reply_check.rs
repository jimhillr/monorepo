//! What the score adapter understood of the seat's real replies, kept as
//! counts for `/infoz`, so real game days prove the adapter with nobody
//! watching (Friday 2026-12-25 was the first). Each poll the
//! `Scoreboard` compares the reply ([`Reading`]) with the [`Game`] made of
//! it, and each final with nflverse's score once our guide has it.
//!
//! BALLDONTLIE's terms allow no open feed and `/infoz` is open, so it says
//! no game, team, score or clock time: only how many, how long, and the
//! seat's own status words with every digit taken out ([`shape`]).

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::format::{Game, GameState};
use crate::time;

/// How many status words, shapes and starts are kept.
const MAX_WORDS: usize = 16;
const MAX_STARTS: usize = 32;
/// The longest status word or shape kept, in characters.
const MAX_WORD: usize = 32;
/// The least time between two looks at nflverse's scores, in seconds.
const COMPARE_EVERY: u64 = 300;

/// One game of a reply: the seat's own words beside what we made of them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reading {
    pub game: Game,
    /// The seat's state word, such as `in_progress`.
    pub word: String,
    /// Whether the adapter was written for that word.
    pub known: bool,
    /// The seat's status text, such as `Halftime`.
    pub text: String,
    /// Whether each team's quarters sum to its score.
    pub adds_up: bool,
    /// The latest period with a score, whatever the status text names.
    pub scored_period: u8,
}

impl Reading {
    /// Whether the status text says something else than our state does.
    fn contradicts(&self) -> bool {
        let text = self.text.to_ascii_lowercase();
        let state = self.game.state;
        let off = ["postpone", "cancel", "suspend"]
            .iter()
            .any(|word| text.contains(word));
        (text.contains("final") != (state == GameState::Final))
            || (off && state != GameState::Off)
            || (state == GameState::Scheduled && self.game.period > 0)
    }
}

/// Finals beside nflverse's scores.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Finals {
    pub agree: u64,
    pub differ: u64,
    /// Of both, those whose quarters don't sum to the score.
    pub not_adding_up: u64,
}

/// What `/infoz` says under `reply_check`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Tally {
    /// When counting began, RFC 3339 UTC.
    pub since: String,
    /// Replies the adapter couldn't read.
    pub unreadable: u64,
    /// Games seen in each state (and in `overtime`), each game once.
    pub states: BTreeMap<String, u64>,
    /// State words the adapter wasn't written for.
    pub unknown: Vec<String>,
    /// Games whose status text said something else than our state.
    pub contradictions: u64,
    /// Games whose status text named another period than the latest with a
    /// score: whether the source fills a quarter's score at its first snap
    /// or its first points.
    pub periods_differ: u64,
    /// The shapes of the status texts seen.
    pub shapes: Vec<String>,
    /// Seconds from kickoff to the first poll that showed a game on, for
    /// games also seen before it.
    pub starts: Vec<i64>,
    pub finals: Finals,
}

/// The [`Tally`] and what keeps it from counting a game twice.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ReplyCheck {
    pub tally: Tally,
    /// What was already counted of each game in the last reply.
    noted: BTreeMap<String, BTreeSet<String>>,
    /// When nflverse's scores were last looked at, Unix seconds.
    compared_at: u64,
}

/// A final score, away then home.
type Score = (u16, u16);

/// `text` with each run of digits as one `#`, so `4:12 - 3rd` is `#:# - #rd`:
/// the words a seat uses, with no score or clock time in them.
#[must_use]
pub fn shape(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        if c.is_ascii_digit() {
            if !out.ends_with('#') {
                out.push('#');
            }
        } else if c.is_ascii_alphabetic() || " :/-._".contains(c) {
            out.push(c);
        } else {
            out.push('?');
        }
        if out.len() >= MAX_WORD {
            break;
        }
    }
    out
}

/// The name a state goes by in the file (`in_progress`).
fn name(state: GameState) -> &'static str {
    match state {
        GameState::Scheduled => "scheduled",
        GameState::InProgress => "in_progress",
        GameState::Halftime => "halftime",
        GameState::Final => "final",
        GameState::Off => "off",
    }
}

fn add(words: &mut Vec<String>, word: String) {
    if words.len() < MAX_WORDS && !words.contains(&word) {
        words.push(word);
    }
}

impl ReplyCheck {
    fn begin(&mut self, now: u64) {
        if self.tally.since.is_empty() {
            self.tally.since = time::format(now);
        }
    }

    /// Whether `what` is new for `game`, noting it.
    fn note(&mut self, game: &str, what: &str) -> bool {
        self.noted
            .entry(game.to_owned())
            .or_default()
            .insert(what.to_owned())
    }

    /// Counts a reply the adapter couldn't read.
    pub fn unreadable(&mut self, now: u64) {
        self.begin(now);
        self.tally.unreadable += 1;
    }

    /// Takes in one reply polled at `now`.
    pub fn read(&mut self, readings: &[Reading], now: u64) {
        self.begin(now);
        for reading in readings {
            let id = &reading.game.id;
            let state = reading.game.state;
            let before = self
                .noted
                .get(id)
                .is_some_and(|n| n.contains(name(GameState::Scheduled)) && !n.contains("on"));
            if state.is_on() && self.note(id, "on") && before {
                self.start(&reading.game, now);
            }
            if self.note(id, name(state)) {
                *self.tally.states.entry(name(state).into()).or_default() += 1;
            }
            if reading.game.period > 4 && self.note(id, "overtime") {
                *self.tally.states.entry("overtime".into()).or_default() += 1;
            }
            if !reading.known {
                add(&mut self.tally.unknown, shape(&reading.word));
            }
            if reading.contradicts() && self.note(id, "contradiction") {
                self.tally.contradictions += 1;
            }
            if reading.game.period != reading.scored_period && self.note(id, "period") {
                self.tally.periods_differ += 1;
            }
            add(&mut self.tally.shapes, shape(&reading.text));
        }
        // Games the seat no longer names are done with.
        self.noted
            .retain(|id, _| readings.iter().any(|r| r.game.id == *id));
    }

    fn start(&mut self, game: &Game, now: u64) {
        let Some(kickoff) = time::parse(&game.kickoff) else {
            return;
        };
        if let (Ok(now), Ok(kickoff)) = (i64::try_from(now), i64::try_from(kickoff)) {
            self.tally.starts.push(now - kickoff);
            let extra = self.tally.starts.len().saturating_sub(MAX_STARTS);
            self.tally.starts.drain(..extra);
        }
    }

    /// Whether to look at nflverse's scores at `now`: a final in `readings`
    /// waits to be compared, and the last look was a while ago.
    #[must_use]
    pub fn due(&self, readings: &[Reading], now: u64) -> bool {
        now >= self.compared_at + COMPARE_EVERY && readings.iter().any(|r| self.waits(r))
    }

    fn waits(&self, reading: &Reading) -> bool {
        reading.game.state == GameState::Final
            && !self
                .noted
                .get(&reading.game.id)
                .is_some_and(|n| n.contains("compared"))
    }

    /// Compares each waiting final with nflverse's score in `played`.
    pub fn compare(&mut self, readings: &[Reading], played: &BTreeMap<String, Score>, now: u64) {
        self.compared_at = now;
        for reading in readings {
            let game = &reading.game;
            let Some(theirs) = played.get(&game.id).filter(|_| self.waits(reading)) else {
                continue;
            };
            self.note(&game.id, "compared");
            let finals = &mut self.tally.finals;
            if *theirs == (game.away_score, game.home_score) {
                finals.agree += 1;
            } else {
                finals.differ += 1;
            }
            if !reading.adds_up {
                finals.not_adding_up += 1;
            }
        }
    }
}

/// The finals a guide names under `played`, by nflverse id. The current
/// guide is computed from nflverse's `games.csv` alone, never our own feed
/// (decision 0019 point 5), so its scores are a second opinion.
#[must_use]
pub fn played(guide: &str) -> BTreeMap<String, Score> {
    #[derive(Default, Deserialize)]
    struct Guide {
        #[serde(default)]
        played: Vec<Played>,
    }
    #[derive(Deserialize)]
    struct Played {
        id: String,
        away_score: Option<u16>,
        home_score: Option<u16>,
    }
    serde_json::from_str::<Guide>(guide)
        .unwrap_or_default()
        .played
        .into_iter()
        .filter_map(|game| Some((game.id, (game.away_score?, game.home_score?))))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::{BallDontLie, Source};

    fn at(text: &str) -> u64 {
        time::parse(text).unwrap_or_else(|| panic!("{text}"))
    }

    /// One game as BALLDONTLIE sends it, through the real adapter.
    fn readings(word: &str, text: &str, quarters: [Option<u16>; 5], home: u16) -> Vec<Reading> {
        let [q1, q2, q3, q4, ot] = quarters;
        let body = serde_json::json!({ "data": [{
            "visitor_team": { "abbreviation": "GB" }, "home_team": { "abbreviation": "CHI" },
            "week": 16, "season": 2026, "date": "2026-12-25T18:00:00.000Z",
            "status_state": word, "status": text,
            "home_team_score": home, "visitor_team_score": 0,
            "home_team_q1": q1, "home_team_q2": q2, "home_team_q3": q3, "home_team_q4": q4,
            "home_team_ot": ot,
        }] });
        BallDontLie { key: "k".into() }
            .readings(&body.to_string())
            .unwrap_or_else(|e| panic!("{e}"))
    }

    const NONE: [Option<u16>; 5] = [None; 5];

    #[test]
    fn a_whole_game_is_counted_once_a_state() {
        let mut check = ReplyCheck::default();
        let three = [Some(3), None, None, None, None];
        let whole = [Some(3), Some(7), Some(0), Some(7), Some(3)];
        for (when, word, text, quarters, home) in [
            (
                "2026-12-25T17:59:00Z",
                "scheduled",
                "12/25 - 1:00 PM EST",
                NONE,
                0,
            ),
            (
                "2026-12-25T18:03:10Z",
                "in_progress",
                "14:12 - 1st",
                three,
                3,
            ),
            (
                "2026-12-25T18:03:25Z",
                "in_progress",
                "13:58 - 1st",
                three,
                3,
            ),
            ("2026-12-25T19:30:00Z", "in_progress", "Halftime", three, 3),
            ("2026-12-25T21:20:00Z", "final", "Final/OT", whole, 20),
            ("2026-12-25T21:20:15Z", "final", "Final/OT", whole, 20),
        ] {
            check.read(&readings(word, text, quarters, home), at(when));
        }
        let tally = &check.tally;
        let states: Vec<(&str, u64)> = tally.states.iter().map(|(s, n)| (s.as_str(), *n)).collect();
        assert_eq!(
            states,
            [
                ("final", 1),
                ("halftime", 1),
                ("in_progress", 1),
                ("overtime", 1),
                ("scheduled", 1)
            ]
        );
        assert_eq!(tally.starts, [190]);
        assert_eq!(tally.since, "2026-12-25T17:59:00Z");
        assert_eq!(tally.unknown, Vec::<String>::new());
        assert_eq!(tally.contradictions, 0);
        assert_eq!(
            tally.shapes,
            ["#/# - #:# PM EST", "#:# - #st", "Halftime", "Final/OT"]
        );
    }

    #[test]
    fn a_game_first_seen_under_way_has_no_start() {
        let mut check = ReplyCheck::default();
        let on = readings("in_progress", "4:12 - 2nd", NONE, 0);
        check.read(&on, at("2026-12-25T19:00:00Z"));
        assert_eq!(check.tally.starts, Vec::<i64>::new());
    }

    #[test]
    fn what_the_adapter_got_wrong_is_counted() {
        let mut check = ReplyCheck::default();
        check.read(&readings("ended", "Final", NONE, 0), 0);
        check.read(&readings("ended", "Final", NONE, 0), 15);
        assert_eq!(check.tally.unknown, ["ended"]);
        assert_eq!(check.tally.contradictions, 1);
        check.unreadable(30);
        assert_eq!(check.tally.unreadable, 1);
        // A game that started but is still called scheduled.
        let mut check = ReplyCheck::default();
        let started = [Some(3), None, None, None, None];
        check.read(&readings("scheduled", "12/25 - 1:00 PM EST", started, 3), 0);
        assert_eq!(check.tally.contradictions, 1);
    }

    #[test]
    fn a_quarter_the_text_names_before_its_score_is_counted_once() {
        let mut check = ReplyCheck::default();
        let one = [Some(3), None, None, None, None];
        let two = [Some(3), Some(0), None, None, None];
        for (text, quarters) in [
            ("0:04 - 1st", one),
            ("15:00 - 2nd", one),
            ("14:21 - 2nd", one),
            ("14:02 - 2nd", two),
        ] {
            let on = readings("in_progress", text, quarters, 3);
            assert_eq!(on[0].game.period, if text.ends_with("1st") { 1 } else { 2 });
            check.read(&on, 0);
        }
        assert_eq!(check.tally.periods_differ, 1);
        assert_eq!(check.tally.contradictions, 0);
    }

    #[test]
    fn a_final_is_compared_once_nflverse_has_it() {
        let whole = [Some(3), Some(7), Some(0), Some(7), None];
        let mut check = ReplyCheck::default();
        let on = readings("in_progress", "0:12 - 4th", whole, 17);
        check.read(&on, 1_000);
        assert!(!check.due(&on, 1_000));
        let done = readings("final", "Final", whole, 17);
        check.read(&done, 1_015);
        assert!(check.due(&done, 1_015));
        // Not there yet: look again in a while, not on the next poll.
        check.compare(&done, &BTreeMap::new(), 1_015);
        assert!(!check.due(&done, 1_030));
        assert!(check.due(&done, 1_015 + COMPARE_EVERY));
        let guide = r#"{"played":[{"id":"2026_16_GB_CHI","away_score":0,"home_score":17}]}"#;
        check.compare(&done, &played(guide), 1_400);
        let agreed = Finals {
            agree: 1,
            ..Finals::default()
        };
        assert_eq!(check.tally.finals, agreed);
        assert!(!check.due(&done, 9_999));
        check.compare(&done, &played(guide), 9_999);
        assert_eq!(check.tally.finals, agreed);
    }

    #[test]
    fn a_wrong_final_differs_and_its_quarters_dont_add_up() {
        let mut check = ReplyCheck::default();
        let done = readings("final", "Final", [Some(3), None, None, None, None], 17);
        check.read(&done, 1_000);
        let guide = r#"{"played":[{"id":"2026_16_GB_CHI","away_score":0,"home_score":20}]}"#;
        check.compare(&done, &played(guide), 1_000);
        let wrong = Finals {
            differ: 1,
            not_adding_up: 1,
            ..Finals::default()
        };
        assert_eq!(check.tally.finals, wrong);
    }

    #[test]
    fn the_tally_names_no_game_team_score_or_time() {
        let mut check = ReplyCheck::default();
        let whole = [Some(3), Some(7), Some(0), Some(7), None];
        check.read(&readings("in_progress", "4:12 - 4th", whole, 17), 0);
        check.read(&readings("final", "Final 17-0 ★", whole, 17), 15);
        let text = serde_json::to_string(&check.tally).unwrap_or_default();
        for secret in ["GB", "CHI", "2026_16", "17", "4:12"] {
            assert!(!text.contains(secret), "{secret} in {text}");
        }
        assert_eq!(check.tally.shapes, ["#:# - #th", "Final #-# ?"]);
        assert!(shape(&"x".repeat(500)).len() <= MAX_WORD);
    }

    #[test]
    fn words_and_games_kept_are_bounded() {
        let mut check = ReplyCheck::default();
        for n in 0..40u32 {
            let text = "a".repeat(n as usize % 30 + 1);
            check.read(&readings(&text, &text, NONE, 0), 0);
        }
        assert_eq!(check.tally.unknown.len(), MAX_WORDS);
        assert_eq!(check.tally.shapes.len(), MAX_WORDS);
        assert_eq!(check.noted.len(), 1);
        check.read(&[], 0);
        assert!(check.noted.is_empty());
    }

    #[test]
    fn a_guide_without_finals_or_not_a_guide_names_none() {
        assert!(played(r#"{"games":[]}"#).is_empty());
        assert!(played("<html>").is_empty());
        assert!(played(r#"{"played":[{"id":"x"}]}"#).is_empty());
    }
}
