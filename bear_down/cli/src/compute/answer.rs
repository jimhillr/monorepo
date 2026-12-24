//! What `POST /compute` answers, apart from HTTP: the request's checks, the
//! key, which pending finals `games.csv` has, and the 32 guides when the
//! key is new.
//!
//! A request may also carry `live`: finals our live feed has and its second
//! source agrees on (fast-guide-refresh step 4). A pending game `games.csv`
//! doesn't have a score for yet is then simulated with the live score, and
//! the guides are a **provisional** computation: their key is
//! [`crate::inputs::provisional_key`], they list those games in
//! `provisional`, and the live Worker serves them to our own site only,
//! never as current (decision 0019 point 5).

use std::time::SystemTime;

use anyhow::{Context, bail};
use bear_down_core::odds::{Computation, Row};
use bear_down_core::{Schedule, Score, Team};
use serde::{Deserialize, Serialize};

/// The most pending games one request may name: more than a season's
/// worth, so a real hand-off never comes near it.
pub const MAX_PENDING: usize = 300;

/// The highest score a live final may give a team: well past any NFL
/// game's, so only a broken feed is refused.
pub const MAX_SCORE: u16 = 200;

/// What `Oddsmaker` sends.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    /// The inputs key D1 holds as current, if any.
    pub current: Option<String>,
    /// The nflverse ids of the games the live feed saw go final.
    #[serde(default)]
    pub pending: Vec<String>,
    /// Pending finals both live sources agree on, with their scores.
    #[serde(default)]
    pub live: Vec<LiveFinal>,
    /// The provisional key the `Oddsmaker` last wrote, so the same
    /// provisional computation isn't made twice.
    #[serde(default)]
    pub known: Option<String>,
}

/// A final from our live feed, confirmed by its second source.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LiveFinal {
    pub id: String,
    pub away_score: u16,
    pub home_score: u16,
}

/// What `bear_down compute` answers.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Answer {
    /// The inputs key of `games.csv` as it is now, with this binary; a
    /// provisional key when `provisional` names games.
    pub key: String,
    /// The pending games `games.csv` has a score for.
    pub scored: Vec<String>,
    /// The pending games it has no score for yet, or doesn't list.
    pub waiting: Vec<String>,
    /// The waiting games simulated with their live score instead.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub provisional: Vec<String>,
    /// All 32 guides when `key` isn't the current or known one; `None`
    /// otherwise.
    pub guides: Option<Vec<serde_json::Value>>,
}

fn is_key(text: &str) -> bool {
    text.len() == 32
        && text
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

impl Request {
    /// Refuses a request no `Oddsmaker` would send: a current or known key
    /// that isn't 32 lowercase hex digits, too many pending games, an id
    /// that isn't an nflverse game id's shape, or a live final that isn't
    /// pending, is named twice or has an impossible score.
    pub fn check(&self) -> anyhow::Result<()> {
        if let Some(current) = &self.current
            && !is_key(current)
        {
            bail!("current must be an inputs key, 32 lowercase hex digits");
        }
        if let Some(known) = &self.known
            && !is_key(known)
        {
            bail!("known must be an inputs key, 32 lowercase hex digits");
        }
        if self.pending.len() > MAX_PENDING {
            bail!(
                "{} pending games, at most {MAX_PENDING}",
                self.pending.len()
            );
        }
        if let Some(id) = self.pending.iter().find(|id| !is_game_id(id)) {
            bail!("{id:?} is not an nflverse game id");
        }
        for (index, live) in self.live.iter().enumerate() {
            if !self.pending.contains(&live.id) {
                bail!("live final {:?} isn't pending", live.id);
            }
            if self.live[..index].iter().any(|other| other.id == live.id) {
                bail!("live final {:?} is named twice", live.id);
            }
            if live.away_score > MAX_SCORE || live.home_score > MAX_SCORE {
                bail!("live final {:?} has an impossible score", live.id);
            }
        }
        Ok(())
    }
}

/// `<season>_<week>_<away>_<home>`, such as `2026_15_GB_CHI`.
fn is_game_id(id: &str) -> bool {
    let parts: Vec<&str> = id.split('_').collect();
    let [season, week, away, home] = parts.as_slice() else {
        return false;
    };
    season.len() == 4
        && season.bytes().all(|byte| byte.is_ascii_digit())
        && week.len() == 2
        && week.bytes().all(|byte| byte.is_ascii_digit())
        && [away, home].iter().all(|team| {
            (2..=3).contains(&team.len()) && team.bytes().all(|b| b.is_ascii_uppercase())
        })
}

/// Answers `request` from `games.csv`'s text.
pub fn answer(csv: &str, request: &Request, simulations: Option<u32>) -> anyhow::Result<Answer> {
    request.check()?;
    let schedule = crate::schedule::parse(csv)?;
    // A file that has lost its betting lines makes no odds: the current ones
    // stay, and every pending game waits for the next try.
    if let Some(current) = &request.current
        && let Some(reason) = crate::schedule::lines_lost(&schedule)
    {
        eprintln!("bear_down: {reason}; keeping the current odds");
        return Ok(Answer {
            key: current.clone(),
            scored: Vec::new(),
            waiting: request.pending.clone(),
            provisional: Vec::new(),
            guides: None,
        });
    }
    let (scored, waiting) = sort_pending(&schedule, &request.pending);
    let (schedule, provisional) = fill_in(schedule, &request.live, &waiting);
    let mut key = crate::inputs::key(&schedule, simulations);
    if !provisional.is_empty() {
        key = crate::inputs::provisional_key(&key, &provisional);
    }
    let made = [&request.current, &request.known]
        .iter()
        .any(|done| done.as_deref() == Some(key.as_str()));
    let guides = if made {
        None
    } else {
        Some(guides(&schedule, simulations, &key, &provisional)?)
    };
    Ok(Answer {
        key,
        scored,
        waiting,
        provisional,
        guides,
    })
}

/// `schedule` with each `waiting` game it lists unplayed given its score
/// from `live`, and the ids of the games filled in, in schedule order.
fn fill_in(schedule: Schedule, live: &[LiveFinal], waiting: &[String]) -> (Schedule, Vec<String>) {
    if live.is_empty() {
        return (schedule, Vec::new());
    }
    let mut filled = Vec::new();
    let games = schedule
        .games()
        .iter()
        .cloned()
        .map(|mut game| {
            let final_ = live.iter().find(|live| live.id == game.id);
            if let Some(final_) = final_
                && game.score.is_none()
                && waiting.contains(&game.id)
            {
                game.score = Some(Score {
                    away: final_.away_score,
                    home: final_.home_score,
                });
                filled.push(game.id.clone());
            }
            game
        })
        .collect();
    if filled.is_empty() {
        return (schedule, filled);
    }
    (Schedule::from_games(games), filled)
}

/// Splits `pending` into the games `schedule` has a score for and the rest,
/// each once, in the order given.
fn sort_pending(schedule: &Schedule, pending: &[String]) -> (Vec<String>, Vec<String>) {
    let (mut scored, mut waiting) = (Vec::new(), Vec::new());
    for id in pending {
        if scored.contains(id) || waiting.contains(id) {
            continue;
        }
        let played = schedule
            .games()
            .iter()
            .any(|game| &game.id == id && game.is_played());
        if played {
            scored.push(id.clone());
        } else {
            waiting.push(id.clone());
        }
    }
    (scored, waiting)
}

/// Every team's finished guide from one simulation, checked the way
/// `Oddsmaker` and D1 will take them: 32 teams, one key, rows D1 accepts.
/// A provisional computation names `key` and its live `provisional` games
/// in every guide.
fn guides(
    schedule: &Schedule,
    simulations: Option<u32>,
    key: &str,
    provisional: &[String],
) -> anyhow::Result<Vec<serde_json::Value>> {
    let generated_at = crate::rfc3339(SystemTime::now());
    let teams: Vec<Team> = Team::all().collect();
    let built = crate::guides::build_each(schedule, simulations, &generated_at, &teams)?;
    let mut values = Vec::with_capacity(teams.len());
    let mut rows = Vec::with_capacity(teams.len());
    let flex = crate::watch::flex_inputs(schedule)?;
    for (&team, guide) in teams.iter().zip(built) {
        let mut guide = crate::finish_guide(schedule, guide, team, flex.as_ref())?;
        if !provisional.is_empty() {
            guide.inputs = Some(key.to_string());
            guide.provisional = provisional.to_vec();
        }
        let value = serde_json::to_value(&guide)?;
        rows.push(Row::from_guide(&value.to_string()).with_context(|| format!("{team}"))?);
        values.push(value);
    }
    let computation = Computation::new(rows)?;
    bear_down_core::odds::insert_rows(&computation)?;
    if computation.key() != key {
        bail!(
            "the guides name inputs key {}, not {key}",
            computation.key()
        );
    }
    Ok(values)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The 2025 regular season with week 18 not yet played.
    const GAMES: &str = include_str!("../../fixtures/compute/games.csv");

    /// A small count keeps the tests fast; the key includes it.
    const SIMULATIONS: Option<u32> = Some(200);

    const CAR_TB: &str = "2025_18_CAR_TB";

    /// The fixture after nflverse records the Panthers at the Buccaneers.
    fn with_car_tb_final() -> String {
        let unplayed = "2025_18_CAR_TB,2025,REG,18,2026-01-03,CAR,,TB,,Home,,3,1";
        assert!(
            GAMES.contains(unplayed),
            "the fixture lists CAR at TB unplayed"
        );
        GAMES.replace(
            unplayed,
            "2025_18_CAR_TB,2025,REG,18,2026-01-03,CAR,14,TB,16,Home,2,3,1",
        )
    }

    fn request(current: Option<&str>, pending: &[&str]) -> Request {
        Request {
            current: current.map(str::to_string),
            pending: pending.iter().map(|id| id.to_string()).collect(),
            live: Vec::new(),
            known: None,
        }
    }

    fn live(id: &str, away_score: u16, home_score: u16) -> LiveFinal {
        LiveFinal {
            id: id.to_string(),
            away_score,
            home_score,
        }
    }

    fn key_of(csv: &str) -> String {
        match Schedule::parse(csv) {
            Ok(schedule) => crate::inputs::key(&schedule, SIMULATIONS),
            Err(error) => panic!("the fixture should parse: {error}"),
        }
    }

    fn ok<T>(result: anyhow::Result<T>) -> T {
        result.unwrap_or_else(|error| panic!("{error:#}"))
    }

    #[test]
    fn no_change_answers_no_guides() {
        let current = key_of(GAMES);
        let answer = ok(answer(GAMES, &request(Some(&current), &[]), SIMULATIONS));
        assert_eq!(answer.key, current);
        assert_eq!(answer.guides, None);
        assert!(answer.scored.is_empty() && answer.waiting.is_empty());
    }

    #[test]
    fn a_final_not_yet_in_nflverse_waits_and_computes_nothing() {
        let current = key_of(GAMES);
        let answer = ok(answer(
            GAMES,
            &request(Some(&current), &[CAR_TB]),
            SIMULATIONS,
        ));
        assert_eq!(answer.guides, None, "games.csv hasn't changed");
        assert!(answer.scored.is_empty());
        assert_eq!(answer.waiting, vec![CAR_TB.to_string()]);
    }

    #[test]
    fn a_file_without_lines_keeps_the_current_odds_and_waits() {
        // A real final came in the same update that lost the lines.
        let lost: String = with_car_tb_final()
            .lines()
            .map(|line| {
                let mut cols: Vec<&str> = line.split(',').collect();
                if cols[0].starts_with("2025_18_") {
                    cols[11] = "";
                }
                cols.join(",") + "\n"
            })
            .collect();
        let current = key_of(GAMES);
        let held = ok(answer(
            &lost,
            &request(Some(&current), &[CAR_TB]),
            SIMULATIONS,
        ));
        assert_eq!(held.key, current);
        assert_eq!(held.guides, None);
        assert!(held.scored.is_empty(), "the final is tried again");
        assert_eq!(held.waiting, vec![CAR_TB.to_string()]);
        // With no odds at all, Elo's are better than none.
        let first = ok(answer(&lost, &request(None, &[CAR_TB]), SIMULATIONS));
        assert!(first.guides.is_some());
    }

    #[test]
    fn a_new_final_answers_all_32_guides_under_the_new_key() {
        let current = key_of(GAMES);
        let csv = with_car_tb_final();
        let answer = ok(answer(
            &csv,
            &request(Some(&current), &[CAR_TB, "2025_18_DAL_NYG", CAR_TB]),
            SIMULATIONS,
        ));
        assert_ne!(answer.key, current);
        assert_eq!(answer.key, key_of(&csv));
        assert_eq!(answer.scored, vec![CAR_TB.to_string()]);
        assert_eq!(answer.waiting, vec!["2025_18_DAL_NYG".to_string()]);
        let guides = answer.guides.unwrap_or_default();
        assert_eq!(guides.len(), 32);
        let mut teams: Vec<&str> = guides
            .iter()
            .filter_map(|guide| guide["team"].as_str())
            .collect();
        teams.sort_unstable();
        teams.dedup();
        assert_eq!(teams.len(), 32, "one guide a team");
        for guide in &guides {
            assert_eq!(guide["inputs"], answer.key.as_str());
            assert_eq!(
                (guide["season"].as_u64(), guide["week"].as_u64()),
                (Some(2025), Some(18))
            );
            assert_eq!(guide["simulations"], 200);
        }
    }

    #[test]
    fn a_confirmed_live_final_nflverse_lacks_is_a_provisional_computation() {
        let current = key_of(GAMES);
        let ask = Request {
            live: vec![live(CAR_TB, 14, 16)],
            ..request(Some(&current), &[CAR_TB])
        };
        let answer = ok(answer(GAMES, &ask, SIMULATIONS));
        // Still waiting for nflverse, so the Oddsmaker keeps asking.
        assert_eq!(answer.waiting, vec![CAR_TB.to_string()]);
        assert_eq!(answer.provisional, vec![CAR_TB.to_string()]);
        // Neither the current key nor the key nflverse will make for the
        // same score.
        let nflverse = key_of(&with_car_tb_final());
        assert_eq!(
            answer.key,
            crate::inputs::provisional_key(&nflverse, &answer.provisional)
        );
        assert_ne!(answer.key, nflverse);
        let guides = answer.guides.unwrap_or_default();
        assert_eq!(guides.len(), 32);
        for guide in &guides {
            assert_eq!(guide["inputs"], answer.key.as_str());
            assert_eq!(guide["provisional"], serde_json::json!([CAR_TB]));
        }
        let rows: Vec<Row> = guides
            .iter()
            .map(|guide| ok(Row::from_guide(&guide.to_string()).map_err(Into::into)))
            .collect();
        assert!(ok(Computation::new(rows).map_err(Into::into)).is_provisional());

        // Asked again with that key known: nothing to compute.
        let again = Request {
            known: Some(answer.key.clone()),
            ..ask
        };
        let answer_again = ok(answer_fn(GAMES, &again));
        assert_eq!(answer_again.key, answer.key);
        assert_eq!(answer_again.guides, None);
    }

    fn answer_fn(csv: &str, request: &Request) -> anyhow::Result<Answer> {
        answer(csv, request, SIMULATIONS)
    }

    #[test]
    fn once_nflverse_has_the_final_the_live_score_is_ignored() {
        let current = key_of(GAMES);
        let csv = with_car_tb_final();
        // The live feed agreeing or not, nflverse's score is the one used.
        let ask = Request {
            live: vec![live(CAR_TB, 99, 0)],
            ..request(Some(&current), &[CAR_TB])
        };
        let answer = ok(answer_fn(&csv, &ask));
        assert_eq!(answer.scored, vec![CAR_TB.to_string()]);
        assert!(answer.provisional.is_empty());
        assert_eq!(answer.key, key_of(&csv));
        let guides = answer.guides.unwrap_or_default();
        assert_eq!(guides.len(), 32);
        assert!(
            guides
                .iter()
                .all(|guide| guide.get("provisional").is_none())
        );
    }

    #[test]
    fn no_current_key_computes() {
        let answer = ok(answer(GAMES, &request(None, &[]), Some(20)));
        assert_eq!(answer.guides.map(|guides| guides.len()), Some(32));
    }

    #[test]
    fn requests_oddsmaker_would_never_send_are_refused() {
        let too_many: Vec<String> = (0..=MAX_PENDING).map(|_| CAR_TB.to_string()).collect();
        let bad = [
            request(Some("ABC"), &[]),
            request(Some(&"A".repeat(32)), &[]),
            request(None, &["2025_18_CAR"]),
            request(None, &["2025_18_car_tb"]),
            request(None, &["'; DROP TABLE bear_down_odds; --"]),
            Request {
                pending: too_many,
                ..request(None, &[])
            },
            Request {
                known: Some("nope".to_string()),
                ..request(None, &[CAR_TB])
            },
            // A live final that isn't pending, named twice, or impossible.
            Request {
                live: vec![live(CAR_TB, 14, 16)],
                ..request(None, &[])
            },
            Request {
                live: vec![live(CAR_TB, 14, 16), live(CAR_TB, 14, 16)],
                ..request(None, &[CAR_TB])
            },
            Request {
                live: vec![live(CAR_TB, 14, 999)],
                ..request(None, &[CAR_TB])
            },
        ];
        for request in bad {
            assert!(request.check().is_err(), "{request:?}");
        }
        assert!(
            request(Some(&"0".repeat(32)), &[CAR_TB, "2026_01_LA_SF"])
                .check()
                .is_ok()
        );
    }

    #[test]
    fn the_request_shape_is_strict() {
        let parse = |text: &str| serde_json::from_str::<Request>(text);
        assert!(parse(r#"{"current":null}"#).is_ok_and(|r| r.pending.is_empty()));
        assert!(parse(r#"{"current":null,"pending":[],"extra":1}"#).is_err());
        assert!(parse(r#"{"pending":"2025_18_CAR_TB"}"#).is_err());
    }
}
