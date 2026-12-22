//! What `POST /compute` answers, apart from HTTP: the request's checks, the
//! key, which pending finals `games.csv` has, and the 32 guides when the
//! key is new.

use std::time::SystemTime;

use anyhow::{Context, bail};
use bear_down_core::odds::{Computation, Row};
use bear_down_core::{Schedule, Team};
use serde::{Deserialize, Serialize};

/// The most pending games one request may name: more than a season's
/// worth, so a real hand-off never comes near it.
pub const MAX_PENDING: usize = 300;

/// What `Oddsmaker` sends.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    /// The inputs key D1 holds as current, if any.
    pub current: Option<String>,
    /// The nflverse ids of the games the live feed saw go final.
    #[serde(default)]
    pub pending: Vec<String>,
}

/// What `bear_down compute` answers.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Answer {
    /// The inputs key of `games.csv` as it is now, with this binary.
    pub key: String,
    /// The pending games `games.csv` has a score for.
    pub scored: Vec<String>,
    /// The pending games it has no score for yet, or doesn't list.
    pub waiting: Vec<String>,
    /// All 32 guides when `key` isn't the current one; `None` otherwise.
    pub guides: Option<Vec<serde_json::Value>>,
}

impl Request {
    /// Refuses a request no `Oddsmaker` would send: a current key that
    /// isn't 32 lowercase hex digits, too many pending games, or an id that
    /// isn't an nflverse game id's shape.
    pub fn check(&self) -> anyhow::Result<()> {
        if let Some(current) = &self.current
            && !(current.len() == 32
                && current
                    .bytes()
                    .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')))
        {
            bail!("current must be an inputs key, 32 lowercase hex digits");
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
    let schedule = Schedule::parse(csv)?;
    let key = crate::inputs::key(&schedule, simulations);
    let (scored, waiting) = sort_pending(&schedule, &request.pending);
    let guides = if request.current.as_deref() == Some(key.as_str()) {
        None
    } else {
        Some(guides(&schedule, simulations, &key)?)
    };
    Ok(Answer {
        key,
        scored,
        waiting,
        guides,
    })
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
fn guides(
    schedule: &Schedule,
    simulations: Option<u32>,
    key: &str,
) -> anyhow::Result<Vec<serde_json::Value>> {
    let generated_at = crate::rfc3339(SystemTime::now());
    let teams: Vec<Team> = Team::all().collect();
    let built = crate::guides::build_each(schedule, simulations, &generated_at, &teams)?;
    let mut values = Vec::with_capacity(teams.len());
    let mut rows = Vec::with_capacity(teams.len());
    let flex = crate::watch::flex_inputs(schedule)?;
    for (&team, guide) in teams.iter().zip(built) {
        let guide = crate::finish_guide(schedule, guide, team, flex.as_ref())?;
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
                current: None,
                pending: too_many,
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
