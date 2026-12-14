//! Team and player stats from the nflverse `stats_team` and `stats_player`
//! releases (decision 0018, the open-data seat): each team's season and
//! game lines, the same for its opponents, ranks against the league, and
//! the leaders in passing, rushing, receiving and defense.
//!
//! Only the columns a fan reads are kept (decision 0018, rule 4): headshot
//! links and fantasy columns are never read, so they never reach our files.
//! A column that is blank counts as zero; a column that is missing is an
//! error, so a renamed column shows as "not updated" instead of as zeros.

use std::collections::HashMap;
use std::fmt;
use std::ops::AddAssign;

use serde::Serialize;

/// Why a stats file couldn't be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatsError(String);

impl fmt::Display for StatsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for StatsError {}

impl From<csv::Error> for StatsError {
    fn from(error: csv::Error) -> Self {
        StatsError(error.to_string())
    }
}

/// One side's numbers for a game or a season. Yards are net: passing
/// yards less the yards lost to sacks, as the league's team stats count
/// them.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize)]
pub struct Line {
    pub completions: f64,
    pub attempts: f64,
    pub passing_yards: f64,
    pub passing_tds: f64,
    pub interceptions_thrown: f64,
    pub sacks_allowed: f64,
    pub carries: f64,
    pub rushing_yards: f64,
    pub rushing_tds: f64,
    pub fumbles_lost: f64,
    pub sacks: f64,
    pub interceptions: f64,
    pub fumble_recoveries: f64,
    pub penalties: f64,
    pub penalty_yards: f64,
    pub field_goals_made: f64,
    pub field_goals_tried: f64,
}

impl Line {
    /// Net passing plus rushing yards.
    pub fn yards(&self) -> f64 {
        self.passing_yards + self.rushing_yards
    }

    /// Interceptions thrown and fumbles lost.
    pub fn giveaways(&self) -> f64 {
        self.interceptions_thrown + self.fumbles_lost
    }

    /// Interceptions made and opponents' fumbles recovered.
    pub fn takeaways(&self) -> f64 {
        self.interceptions + self.fumble_recoveries
    }
}

impl AddAssign for Line {
    fn add_assign(&mut self, other: Line) {
        self.completions += other.completions;
        self.attempts += other.attempts;
        self.passing_yards += other.passing_yards;
        self.passing_tds += other.passing_tds;
        self.interceptions_thrown += other.interceptions_thrown;
        self.sacks_allowed += other.sacks_allowed;
        self.carries += other.carries;
        self.rushing_yards += other.rushing_yards;
        self.rushing_tds += other.rushing_tds;
        self.fumbles_lost += other.fumbles_lost;
        self.sacks += other.sacks;
        self.interceptions += other.interceptions;
        self.fumble_recoveries += other.fumble_recoveries;
        self.penalties += other.penalties;
        self.penalty_yards += other.penalty_yards;
        self.field_goals_made += other.field_goals_made;
        self.field_goals_tried += other.field_goals_tried;
    }
}

/// One team's line in one game, a row of `stats_team_week_<season>.csv`.
#[derive(Debug, Clone, PartialEq)]
pub struct TeamGame {
    pub season: u16,
    pub week: u8,
    /// `REG` or `POST`.
    pub season_type: String,
    /// The nflverse game id, as in `games.csv`.
    pub game_id: String,
    pub team: String,
    pub opponent: String,
    pub line: Line,
}

/// One player's regular season, a row of `stats_player_reg_<season>.csv`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PlayerSeason {
    pub name: String,
    pub position: String,
    /// The player's latest team; a player traded in season carries their
    /// whole season to it.
    pub team: String,
    #[serde(skip_serializing_if = "is_zero")]
    pub games: f64,
    #[serde(skip_serializing_if = "is_zero")]
    pub completions: f64,
    #[serde(skip_serializing_if = "is_zero")]
    pub attempts: f64,
    #[serde(skip_serializing_if = "is_zero")]
    pub passing_yards: f64,
    #[serde(skip_serializing_if = "is_zero")]
    pub passing_tds: f64,
    #[serde(skip_serializing_if = "is_zero")]
    pub interceptions_thrown: f64,
    #[serde(skip_serializing_if = "is_zero")]
    pub carries: f64,
    #[serde(skip_serializing_if = "is_zero")]
    pub rushing_yards: f64,
    #[serde(skip_serializing_if = "is_zero")]
    pub rushing_tds: f64,
    #[serde(skip_serializing_if = "is_zero")]
    pub receptions: f64,
    #[serde(skip_serializing_if = "is_zero")]
    pub targets: f64,
    #[serde(skip_serializing_if = "is_zero")]
    pub receiving_yards: f64,
    #[serde(skip_serializing_if = "is_zero")]
    pub receiving_tds: f64,
    /// Solo tackles plus assists.
    #[serde(skip_serializing_if = "is_zero")]
    pub tackles: f64,
    #[serde(skip_serializing_if = "is_zero")]
    pub sacks: f64,
    #[serde(skip_serializing_if = "is_zero")]
    pub interceptions: f64,
}

/// Leaves a zero out of the JSON: a receiver needs no passing columns.
#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_zero(value: &f64) -> bool {
    *value == 0.0
}

/// The header of a CSV file, to read columns by name.
struct Columns(HashMap<String, usize>);

impl Columns {
    fn new(headers: &csv::StringRecord, needed: &[&str]) -> Result<Self, StatsError> {
        let map: HashMap<String, usize> = headers
            .iter()
            .enumerate()
            .map(|(index, name)| (name.to_string(), index))
            .collect();
        if let Some(missing) = needed.iter().find(|name| !map.contains_key(**name)) {
            return Err(StatsError(format!("the file has no {missing} column")));
        }
        Ok(Columns(map))
    }

    fn text<'r>(&self, record: &'r csv::StringRecord, name: &str) -> &'r str {
        self.0
            .get(name)
            .and_then(|&index| record.get(index))
            .unwrap_or("")
    }

    /// A number; blank is zero.
    fn number(&self, record: &csv::StringRecord, name: &str) -> Result<f64, StatsError> {
        let text = self.text(record, name).trim();
        if text.is_empty() || text == "NA" {
            return Ok(0.0);
        }
        text.parse()
            .map_err(|_| StatsError(format!("{name} {text:?} is not a number")))
    }
}

const LINE_COLUMNS: [&str; 19] = [
    "completions",
    "attempts",
    "passing_yards",
    "sack_yards_lost",
    "passing_tds",
    "passing_interceptions",
    "sacks_suffered",
    "carries",
    "rushing_yards",
    "rushing_tds",
    "fumbles_lost_total",
    "def_sacks",
    "def_interceptions",
    "fumble_recovery_opp",
    "penalties",
    "penalty_yards",
    "fg_made",
    "fg_att",
    "rushing_fumbles_lost",
];

fn line(columns: &Columns, record: &csv::StringRecord) -> Result<Line, StatsError> {
    let n = |name| columns.number(record, name);
    Ok(Line {
        completions: n("completions")?,
        attempts: n("attempts")?,
        // nflverse has counted sack yards both as negative and positive
        // numbers over the years; either way they come off.
        passing_yards: n("passing_yards")? - n("sack_yards_lost")?.abs(),
        passing_tds: n("passing_tds")?,
        interceptions_thrown: n("passing_interceptions")?,
        sacks_allowed: n("sacks_suffered")?,
        carries: n("carries")?,
        rushing_yards: n("rushing_yards")?,
        rushing_tds: n("rushing_tds")?,
        fumbles_lost: n("fumbles_lost_total")?,
        sacks: n("def_sacks")?,
        interceptions: n("def_interceptions")?,
        fumble_recoveries: n("fumble_recovery_opp")?,
        penalties: n("penalties")?,
        penalty_yards: n("penalty_yards")?,
        field_goals_made: n("fg_made")?,
        field_goals_tried: n("fg_att")?,
    })
}

fn reader(text: &str) -> csv::Reader<&[u8]> {
    csv::ReaderBuilder::new()
        .flexible(true)
        .from_reader(text.as_bytes())
}

/// Every row of nflverse `stats_team_week_<season>.csv`.
pub fn parse_team_games(text: &str) -> Result<Vec<TeamGame>, StatsError> {
    let mut reader = reader(text);
    let mut needed = vec![
        "season",
        "week",
        "team",
        "season_type",
        "game_id",
        "opponent_team",
    ];
    needed.extend(LINE_COLUMNS);
    let columns = Columns::new(reader.headers()?, &needed)?;
    let mut games = Vec::new();
    for record in reader.records() {
        let record = record?;
        let whole = |name| -> Result<f64, StatsError> { columns.number(&record, name) };
        games.push(TeamGame {
            season: whole("season")? as u16,
            week: whole("week")? as u8,
            season_type: columns.text(&record, "season_type").to_string(),
            game_id: columns.text(&record, "game_id").to_string(),
            team: columns.text(&record, "team").to_string(),
            opponent: columns.text(&record, "opponent_team").to_string(),
            line: line(&columns, &record)?,
        });
    }
    if games.is_empty() {
        return Err(StatsError("the team stats file has no games".to_string()));
    }
    Ok(games)
}

/// Every regular-season row of nflverse `stats_player_reg_<season>.csv`.
pub fn parse_player_seasons(text: &str) -> Result<Vec<PlayerSeason>, StatsError> {
    let mut reader = reader(text);
    let needed = [
        "player_display_name",
        "position",
        "recent_team",
        "season_type",
        "games",
        "completions",
        "attempts",
        "passing_yards",
        "passing_tds",
        "passing_interceptions",
        "carries",
        "rushing_yards",
        "rushing_tds",
        "receptions",
        "targets",
        "receiving_yards",
        "receiving_tds",
        "def_tackles_solo",
        "def_tackle_assists",
        "def_sacks",
        "def_interceptions",
    ];
    let columns = Columns::new(reader.headers()?, &needed)?;
    let mut players = Vec::new();
    for record in reader.records() {
        let record = record?;
        if columns.text(&record, "season_type") != "REG" {
            continue;
        }
        let n = |name| columns.number(&record, name);
        players.push(PlayerSeason {
            name: columns.text(&record, "player_display_name").to_string(),
            position: columns.text(&record, "position").to_string(),
            team: columns.text(&record, "recent_team").to_string(),
            games: n("games")?,
            completions: n("completions")?,
            attempts: n("attempts")?,
            passing_yards: n("passing_yards")?,
            passing_tds: n("passing_tds")?,
            interceptions_thrown: n("passing_interceptions")?,
            carries: n("carries")?,
            rushing_yards: n("rushing_yards")?,
            rushing_tds: n("rushing_tds")?,
            receptions: n("receptions")?,
            targets: n("targets")?,
            receiving_yards: n("receiving_yards")?,
            receiving_tds: n("receiving_tds")?,
            tackles: n("def_tackles_solo")? + n("def_tackle_assists")?,
            sacks: n("def_sacks")?,
            interceptions: n("def_interceptions")?,
        });
    }
    if players.is_empty() {
        return Err(StatsError(
            "the player stats file has no regular-season rows".to_string(),
        ));
    }
    Ok(players)
}

mod leaders;
mod season;

pub use leaders::{Category, leaders};
pub use season::{MEASURES, Measure, TeamSeason, last_game, rank, team_seasons};

#[cfg(test)]
mod tests;
