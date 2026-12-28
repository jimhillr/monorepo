//! What `POST /standings` answers: the standings page and the season's
//! finals (`/results.json`) from nflverse's games now (BEAR-019). The live
//! Worker's `Oddsmaker` asks once a final is in `games.csv`, and each
//! morning in season, and hands the answer to the pages, so a final needs
//! no deploy to show (`docs/rooting-json.md`, "Between deploys").

use std::time::SystemTime;

use anyhow::Context;
use bear_down_core::picture::Results;
use serde::Serialize;

use super::Args;
use crate::standings;
use crate::static_weeks::Weeks;

/// The answer; the live Worker reads the same shape
/// (`live/src/standings.rs`, `Answer`).
#[derive(Debug, Serialize)]
struct Answer {
    /// When the games were read, RFC 3339 UTC.
    built_at: String,
    /// The page's title, without the site's name.
    title: String,
    /// What goes in the page's `<main>`.
    body: String,
    /// What `/results.json` would hold.
    results: Results,
}

/// The answer as JSON.
pub fn answer(args: &Args) -> anyhow::Result<String> {
    let built_at = crate::rfc3339(SystemTime::now());
    let schedule = crate::schedule::parse(&crate::read_games(&args.games)?)?;
    let season = schedule.latest_season().context("games.csv has no games")?;
    let content = standings::content(&season, &built_at)?;
    let bar = standings::bar(&Weeks::of(&season), None);
    Ok(serde_json::to_string(&Answer {
        results: Results::from_season(&season, &built_at),
        built_at,
        title: content.title.clone(),
        body: content.with_bar(&bar),
    })?)
}
