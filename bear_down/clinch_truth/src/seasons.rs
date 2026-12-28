//! The seasons the checks run on: every real one since 2002, and made-up
//! short ones in which all the teams start 0-0.

use std::error::Error;

use bear_down_clinch::Field;
use bear_down_clinch::field::Left;
use bear_down_core::standings::{Conference, wild_cards};
use bear_down_core::{Schedule, Standings, Team};

/// Every 2002 to 2025 game; see `core/fixtures/README.md`.
const SEASONS: &str = include_str!("../../core/fixtures/seasons.csv");

/// The 2026 regular season as it stood before week 16.
const SEASON_2026: &str = include_str!("../../core/fixtures/season-2026-week-15.csv");

/// The seasons to check: 2002 to 2025 without 2022, when a game was called
/// off and counting wins no longer ranks the teams (decision 0024).
pub fn years() -> impl Iterator<Item = u16> {
    (2002..=2025).filter(|&year| year != 2022)
}

/// Every real season.
pub fn real() -> Result<Schedule, Box<dyn Error>> {
    Ok(Schedule::parse(SEASONS)?)
}

/// 2026 up to week 15, with the rest of its schedule.
pub fn snapshot_2026() -> Result<Schedule, Box<dyn Error>> {
    Ok(Schedule::parse(SEASON_2026)?)
}

/// `year` as it stood before `week` was played.
pub fn before(full: &Schedule, year: u16, week: u8) -> Result<Field, Box<dyn Error>> {
    let schedule = full.as_of(year, week)?;
    field(&schedule, year)
}

/// `year` as `schedule` has it.
pub fn field(schedule: &Schedule, year: u16) -> Result<Field, Box<dyn Error>> {
    let season = schedule.season(year).ok_or("no such season")?;
    Ok(Field::new(&season)?)
}

/// The number of the last regular-season week of `year`.
pub fn last_week(year: u16) -> u8 {
    if year >= 2021 { 18 } else { 17 }
}

/// A season nobody has played yet, with these games.
fn from_scratch(games: impl IntoIterator<Item = (Team, Team)>) -> Field {
    let left = games
        .into_iter()
        .enumerate()
        .map(|(index, (home, away))| Left {
            id: format!("made_up_{index}"),
            week: 1,
            home,
            away,
            neutral: false,
        });
    Field {
        standings: Standings::new(),
        points: [0; 32],
        left: left.collect(),
        wild_cards: wild_cards(2026),
        week: Some(1),
    }
}

/// Seasons of one game a team, by name: every team against its own
/// division, against another division of its conference, and against the
/// other conference.
pub fn one_game_each() -> Vec<(&'static str, Field)> {
    let all: Vec<Team> = Team::all().collect();
    let pairs = |other: fn(usize) -> usize| -> Vec<(Team, Team)> {
        (0..32)
            .filter(|&index| index < other(index))
            .map(|index| (all[index], all[other(index)]))
            .collect()
    };
    // A team's number is its conference (16), division (4) and place in it.
    vec![
        ("one division game each", from_scratch(pairs(|t| t ^ 1))),
        ("one conference game each", from_scratch(pairs(|t| t ^ 4))),
        (
            "one game each across conferences",
            from_scratch(pairs(|t| t ^ 16)),
        ),
    ]
}

/// Seasons of two games a team in the NFC alone, by name. The AFC plays
/// nobody, so nothing it is told is worth checking.
pub fn two_games_each() -> Vec<(&'static str, Field)> {
    let nfc: Vec<Team> = Conference::Nfc.teams().collect();
    let pairs = |others: [fn(usize) -> usize; 2]| -> Vec<(Team, Team)> {
        let round = |other: fn(usize) -> usize| {
            (0..16)
                .filter(move |&index| index < other(index))
                .map(move |index| (index, other(index)))
        };
        let games = round(others[0]).chain(round(others[1]));
        games.map(|(home, away)| (nfc[home], nfc[away])).collect()
    };
    vec![
        (
            "two division games each",
            from_scratch(pairs([|t| t ^ 1, |t| t ^ 2])),
        ),
        (
            "a division and a conference game each",
            from_scratch(pairs([|t| t ^ 1, |t| t ^ 4])),
        ),
    ]
}
