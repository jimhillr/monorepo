//! What `POST /stats` and `POST /matchups` answer: every one of a section's
//! pages from nflverse's files now (BEAR-021, BEAR-027). The live Worker's
//! `Oddsmaker` asks for the stats each morning in season, and for the
//! matchups then and once a final is in `games.csv`, and hands the pages out,
//! so neither needs a deploy to show a game (`docs/rooting-json.md`,
//! "Between deploys").

use std::time::SystemTime;

use serde::Serialize;

use super::Args;
use crate::chrome::Content;
use crate::{matchups, stats};

/// The answer; the live Worker reads the same shape (`live/src/pages.rs`,
/// `Answer`).
#[derive(Debug, Serialize)]
struct Answer {
    /// When the files were read, RFC 3339 UTC.
    built_at: String,
    /// The section's own page and every team's, or none before the season's
    /// first stats.
    pages: Vec<Page>,
}

#[derive(Debug, Serialize)]
struct Page {
    /// "CHI"; `null` is the section's own page.
    team: Option<&'static str>,
    /// The page's title, without the site's name.
    title: String,
    /// What goes in the page's `<main>`.
    body: String,
}

/// The stats pages as JSON.
pub fn stats(args: &Args) -> anyhow::Result<String> {
    let (team, player) = (args.team_stats.as_deref(), args.player_stats.as_deref());
    let files = stats::Args::reading(&args.games, team, player);
    answer(|built_at| stats::latest(&files, built_at))
}

/// The matchups pages as JSON.
pub fn matchups(args: &Args) -> anyhow::Result<String> {
    answer(|built_at| matchups::latest(&args.games, built_at))
}

fn answer(
    read: impl FnOnce(&str) -> anyhow::Result<Vec<(Option<&'static str>, Content)>>,
) -> anyhow::Result<String> {
    let built_at = crate::rfc3339(SystemTime::now());
    let pages = read(&built_at)?
        .into_iter()
        .map(|(team, content)| Page {
            team,
            title: content.title,
            body: content.body,
        })
        .collect();
    Ok(serde_json::to_string(&Answer { built_at, pages })?)
}
