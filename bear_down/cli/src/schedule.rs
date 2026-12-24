//! `games.csv` as every command reads it: nflverse's schedule with the
//! moved games and the last week's times as the league has them
//! (`bear_down_core::watch::with_league_slots`). The guide, the odds
//! Container, `stale` and the pages all parse it here, so they agree on
//! each kickoff and on the inputs key. The backtest alone reads the file as
//! it is: it needs no kickoffs.

use bear_down_core::Schedule;
use bear_down_core::watch::{BROADCASTS_2026, SeasonFile, with_league_slots};

/// Parses `games.csv`'s text.
///
/// # Errors
///
/// When it, or the committed season file, doesn't parse.
pub fn parse(csv: &str) -> anyhow::Result<Schedule> {
    let file = SeasonFile::parse(BROADCASTS_2026).map_err(anyhow::Error::msg)?;
    Ok(with_league_slots(&Schedule::parse(csv)?, &file))
}
