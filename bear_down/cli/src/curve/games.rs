//! The games the yearly curve is fitted to, read from nflverse's
//! `games.csv` with only the columns the curve needs. The betting columns
//! are never read, so no line can reach a win chance.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use anyhow::{Context as _, bail};
use bear_down_core::{GameType, Outcome, Team};
use serde::Deserialize;

/// The columns read, in the order the committed file has them.
const HEADER: &str = "season,game_type,week,away_team,away_score,home_team,home_score,location";

#[derive(Deserialize)]
struct Row {
    season: u16,
    game_type: String,
    week: u8,
    away_team: String,
    away_score: Option<u16>,
    home_team: String,
    home_score: Option<u16>,
    location: String,
}

/// A game with a result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Played {
    pub season: u16,
    pub kind: GameType,
    pub week: u8,
    pub away: Team,
    pub away_score: u16,
    pub home: Team,
    pub home_score: u16,
    pub neutral: bool,
}

impl Played {
    pub fn outcome(&self) -> Outcome {
        match self.home_score.cmp(&self.away_score) {
            std::cmp::Ordering::Greater => Outcome::HomeWin,
            std::cmp::Ordering::Less => Outcome::AwayWin,
            std::cmp::Ordering::Equal => Outcome::Tie,
        }
    }
}

/// Every played game in `csv`, by season, week and home team.
pub fn read(csv: &str) -> anyhow::Result<Vec<Played>> {
    let mut games = Vec::new();
    for (index, row) in csv::Reader::from_reader(csv.as_bytes())
        .deserialize::<Row>()
        .enumerate()
    {
        let row = row.context("games.csv")?;
        games.extend(played(&row).with_context(|| format!("games.csv, game {}", index + 1))?);
    }
    games.sort_by_key(|game| (game.season, game.week, game.home.abbr()));
    Ok(games)
}

/// The row as a played game, or `None` when it has no score yet.
fn played(row: &Row) -> anyhow::Result<Option<Played>> {
    let (away_score, home_score) = match (row.away_score, row.home_score) {
        (Some(away), Some(home)) => (away, home),
        (None, None) => return Ok(None),
        _ => bail!("only one team has a score"),
    };
    let team =
        |abbr: &str| Team::from_abbr(abbr).with_context(|| format!("{abbr:?} is not a team"));
    Ok(Some(Played {
        season: row.season,
        kind: row.game_type.parse().map_err(anyhow::Error::msg)?,
        week: row.week,
        away: team(&row.away_team)?,
        away_score,
        home: team(&row.home_team)?,
        home_score,
        neutral: match row.location.as_str() {
            "Home" => false,
            "Neutral" => true,
            other => bail!("unknown location {other:?}"),
        },
    }))
}

/// The regular seasons and Super Bowls of the last `count` finished seasons
/// and the one before them, whose records the first of them starts from. A
/// season is finished when its Super Bowl has a score, so a season under way
/// is never in it.
pub fn last_finished(games: Vec<Played>, count: u16) -> anyhow::Result<Vec<Played>> {
    let to = games
        .iter()
        .filter(|game| game.kind == GameType::SuperBowl)
        .map(|game| game.season)
        .max()
        .context("no finished season")?;
    let window = to.saturating_sub(count)..=to;
    let kept: Vec<Played> = games
        .into_iter()
        .filter(|game| window.contains(&game.season))
        .filter(|game| matches!(game.kind, GameType::Regular | GameType::SuperBowl))
        .collect();
    let of = |kind| -> BTreeSet<u16> {
        kept.iter()
            .filter(|game| game.kind == kind)
            .map(|game| game.season)
            .collect()
    };
    for (what, seasons) in [
        ("regular season", of(GameType::Regular)),
        ("Super Bowl", of(GameType::SuperBowl)),
    ] {
        if let Some(missing) = window.clone().find(|season| !seasons.contains(season)) {
            bail!("no {what} for {missing}, so there aren't {count} seasons and the one before");
        }
    }
    Ok(kept)
}

/// The games as the committed file has them.
pub fn write(games: &[Played]) -> String {
    let mut text = format!("{HEADER}\n");
    for game in games {
        let _ = writeln!(
            text,
            "{},{},{},{},{},{},{},{}",
            game.season,
            match game.kind {
                GameType::Regular => "REG",
                GameType::WildCard => "WC",
                GameType::Divisional => "DIV",
                GameType::Conference => "CON",
                GameType::SuperBowl => "SB",
            },
            game.week,
            game.away.abbr(),
            game.away_score,
            game.home.abbr(),
            game.home_score,
            if game.neutral { "Neutral" } else { "Home" },
        );
    }
    text
}
