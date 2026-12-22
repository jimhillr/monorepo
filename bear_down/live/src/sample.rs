//! Real replies from the score seat, kept for one game day so its adapter
//! can be checked against them (issue `live-recorded-reply-fixture`,
//! Jim's choice of 2026-12-22). The switch is the `RECORD_REPLY_DAY` var: a
//! date, `YYYY-MM-DD`, or empty for off. It is on only from 10:00 UTC that
//! day to 16:00 UTC the next, so a var left behind turns itself off, and
//! everything kept is dropped once it is off.
//!
//! While on, the Durable Object keeps, from each reply it polls:
//! - the latest reply,
//! - every reply that shows a status no kept reply showed yet (at most
//!   [`MAX_KEPT`]), so scheduled, on, halftime, final and any overtime or
//!   delay are each kept once,
//! - when each game first showed each status, so the lag between kickoff
//!   and the seat marking a game started can be read.
//!
//! Only the reply's `data` (the games) is kept: never its `meta`, never a
//! header, and the key is never in a reply. The site's pass reads it at
//! `GET /v1/live/samples.json`, like the scores (BALLDONTLIE's terms allow
//! no open feed); when off, that path is a 404.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::time;

/// How many status-change replies are kept, besides the latest.
pub const MAX_KEPT: usize = 24;
/// How many first-seen lines the timeline keeps.
pub const MAX_TIMELINE: usize = 600;
/// The switch turns on this many seconds into its day (10:00 UTC)...
const ON_FROM: u64 = 10 * 3600;
/// ...and off this many seconds after its day starts (16:00 UTC the next
/// day), past the latest Sunday or Monday night game's end.
const ON_UNTIL: u64 = 40 * 3600;

/// The window `RECORD_REPLY_DAY` names, as Unix seconds `[from, until)`,
/// or `None` when it is empty or not a date.
#[must_use]
pub fn window(day: &str) -> Option<(u64, u64)> {
    let day = day.trim();
    if day.len() != 10 {
        return None;
    }
    let start = time::parse(&format!("{day}T00:00:00Z"))?;
    Some((start + ON_FROM, start + ON_UNTIL))
}

/// Whether the switch is on at `now`.
#[must_use]
pub fn on(day: &str, now: u64) -> bool {
    window(day).is_some_and(|(from, until)| (from..until).contains(&now))
}

/// One kept reply: when it was polled and its games.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Kept {
    pub at: String,
    pub data: Value,
}

/// When one game first showed one status.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Seen {
    pub game: String,
    pub date: String,
    pub status_state: String,
    pub status: String,
    pub first_seen: String,
}

/// What the Durable Object keeps between polls, besides the replies'
/// bodies (each in its own storage key, see [`Samples::keep`]).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Samples {
    /// The day these were kept for; another day's are dropped.
    pub day: String,
    /// How many status-change replies are kept.
    pub kept: usize,
    /// Every `(status_state, status)` a kept reply shows.
    pub statuses: Vec<(String, String)>,
    pub timeline: Vec<Seen>,
}

/// What [`Samples::keep`] asks the caller to store.
#[derive(Debug, Clone, PartialEq)]
pub struct Keep {
    /// Always: the latest reply.
    pub latest: Kept,
    /// The slot (`0..MAX_KEPT`) to store this reply in as a status change.
    pub slot: Option<usize>,
}

fn text(v: &Value, key: &str) -> String {
    match v.get(key) {
        Some(Value::String(s)) => s.clone(),
        Some(Value::Number(n)) => n.to_string(),
        _ => String::new(),
    }
}

/// The games in a seat's reply, or `None` when it isn't a games reply.
#[must_use]
pub fn games(body: &str) -> Option<Value> {
    let reply: Value = serde_json::from_str(body).ok()?;
    let data = reply.get("data")?;
    data.is_array().then(|| data.clone())
}

impl Samples {
    /// Takes in one reply polled at `now` for the switch's `day`: notes
    /// new statuses and says what to store. `None` when the reply holds no
    /// games.
    pub fn keep(&mut self, day: &str, body: &str, now: u64) -> Option<Keep> {
        let data = games(body)?;
        if self.day != day {
            *self = Self {
                day: day.to_owned(),
                ..Self::default()
            };
        }
        let at = time::format(now);
        let mut new_status = false;
        for game in data.as_array().into_iter().flatten() {
            let status = (text(game, "status_state"), text(game, "status"));
            if !self.statuses.contains(&status) {
                self.statuses.push(status.clone());
                new_status = true;
            }
            let id = text(game, "id");
            let known = self
                .timeline
                .iter()
                .any(|s| s.game == id && (&s.status_state, &s.status) == (&status.0, &status.1));
            if !known && self.timeline.len() < MAX_TIMELINE {
                self.timeline.push(Seen {
                    game: id,
                    date: text(game, "date"),
                    status_state: status.0,
                    status: status.1,
                    first_seen: at.clone(),
                });
            }
        }
        let slot = (new_status && self.kept < MAX_KEPT).then(|| {
            self.kept += 1;
            self.kept - 1
        });
        Some(Keep {
            latest: Kept { at, data },
            slot,
        })
    }
}

/// The answer at `GET /v1/live/samples.json`.
#[must_use]
pub fn answer(samples: &Samples, latest: Option<&Kept>, kept: &[Kept]) -> Value {
    serde_json::json!({
        "day": samples.day,
        "latest": latest,
        "kept": kept,
        "timeline": samples.timeline,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(text: &str) -> u64 {
        time::parse(text).unwrap_or_else(|| panic!("{text}"))
    }

    #[test]
    fn the_switch_is_on_for_one_game_day_only() {
        let day = "2026-12-27";
        assert!(!on(day, at("2026-12-27T09:59:59Z")));
        assert!(on(day, at("2026-12-27T10:00:00Z")));
        // Sunday night's game ends after midnight UTC.
        assert!(on(day, at("2026-12-28T05:30:00Z")));
        assert!(on(day, at("2026-12-28T15:59:59Z")));
        assert!(!on(day, at("2026-12-28T16:00:00Z")));
        assert!(!on(day, at("2027-01-03T18:00:00Z")));
    }

    #[test]
    fn empty_or_bad_means_off() {
        let now = at("2026-12-27T18:00:00Z");
        for day in ["", " ", "off", "true", "2026-12-27T00:00:00Z", "2026-13-01"] {
            assert!(!on(day, now), "{day:?}");
        }
    }

    fn reply(games: &[(u64, &str, &str)]) -> String {
        let data: Vec<Value> = games
            .iter()
            .map(|(id, state, status)| {
                serde_json::json!({
                    "id": id,
                    "date": "2026-12-27T18:00:00.000Z",
                    "status_state": state,
                    "status": status,
                    "home_team_score": 0,
                })
            })
            .collect();
        serde_json::json!({ "data": data, "meta": { "next_cursor": 7, "per_page": 100 } })
            .to_string()
    }

    #[test]
    fn keeps_only_the_games_never_the_meta() {
        let mut s = Samples::default();
        let keep = s
            .keep("2026-12-27", &reply(&[(1, "scheduled", "Scheduled")]), 0)
            .unwrap_or_else(|| panic!("a games reply"));
        let text = keep.latest.data.to_string();
        assert!(!text.contains("next_cursor"));
        assert!(keep.latest.data.is_array());
    }

    #[test]
    fn keeps_a_reply_per_new_status_and_the_lag() {
        let day = "2026-12-27";
        let mut s = Samples::default();
        let first = s.keep(
            day,
            &reply(&[(1, "scheduled", "Scheduled"), (2, "scheduled", "Scheduled")]),
            at("2026-12-27T17:50:00Z"),
        );
        assert_eq!(first.map(|k| k.slot), Some(Some(0)));
        // The same statuses again: only the latest is stored.
        let same = s.keep(
            day,
            &reply(&[(1, "scheduled", "Scheduled"), (2, "scheduled", "Scheduled")]),
            at("2026-12-27T18:00:00Z"),
        );
        assert_eq!(same.map(|k| k.slot), Some(None));
        // Game 1 starts a few minutes after kickoff: a new status, kept.
        let started = s.keep(
            day,
            &reply(&[
                (1, "in_progress", "1st Quarter"),
                (2, "scheduled", "Scheduled"),
            ]),
            at("2026-12-27T18:04:15Z"),
        );
        assert_eq!(started.map(|k| k.slot), Some(Some(1)));
        // Game 2 shows a status game 1 already showed: timeline only.
        let second = s.keep(
            day,
            &reply(&[
                (1, "in_progress", "1st Quarter"),
                (2, "in_progress", "1st Quarter"),
            ]),
            at("2026-12-27T18:06:00Z"),
        );
        assert_eq!(second.map(|k| k.slot), Some(None));
        let starts: Vec<(&str, &str)> = s
            .timeline
            .iter()
            .filter(|t| t.status_state == "in_progress")
            .map(|t| (t.game.as_str(), t.first_seen.as_str()))
            .collect();
        assert_eq!(
            starts,
            vec![("1", "2026-12-27T18:04:15Z"), ("2", "2026-12-27T18:06:00Z")]
        );
        assert_eq!(s.timeline.len(), 4);
    }

    #[test]
    fn stops_keeping_status_changes_at_the_cap() {
        let day = "2026-12-27";
        let mut s = Samples::default();
        let mut slots = 0;
        for n in 0..(MAX_KEPT + 5) {
            let status = format!("status {n}");
            if let Some(Keep { slot: Some(_), .. }) =
                s.keep(day, &reply(&[(1, "in_progress", &status)]), 0)
            {
                slots += 1;
            }
        }
        assert_eq!(slots, MAX_KEPT);
    }

    #[test]
    fn a_new_day_starts_afresh_and_errors_keep_nothing() {
        let mut s = Samples::default();
        let _ = s.keep("2026-12-25", &reply(&[(1, "final", "Final")]), 0);
        assert!(
            s.keep("2026-12-27", "{\"error\":\"Unauthorized\"}", 0)
                .is_none()
        );
        assert!(s.keep("2026-12-27", "<html>", 0).is_none());
        let keep = s.keep("2026-12-27", &reply(&[(1, "final", "Final")]), 0);
        assert_eq!(keep.map(|k| k.slot), Some(Some(0)));
        assert_eq!(s.day, "2026-12-27");
        assert_eq!(s.timeline.len(), 1);
    }

    #[test]
    fn the_answer_names_the_day() {
        let s = Samples {
            day: "2026-12-27".into(),
            ..Samples::default()
        };
        let a = answer(&s, None, &[]);
        assert_eq!(a["day"], "2026-12-27");
        assert!(a["kept"].as_array().is_some_and(Vec::is_empty));
    }
}
