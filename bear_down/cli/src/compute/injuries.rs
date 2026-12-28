//! What `POST /injuries` answers: this week's injury reports as the
//! `/injuries` page shows them, read from nflverse now (BEAR-020). The live
//! Worker's `Injuries` Durable Object asks every morning in season and
//! hands the answer to the page, so a final report needs no deploy to show
//! (`docs/injuries-json.md`, "Every morning").

use std::time::SystemTime;

use serde::Serialize;

use super::Args;
use crate::injuries;
use crate::injuries_page;

/// The answer; the live Worker reads the same shape (`live/src/injuries.rs`,
/// `Page`).
#[derive(Debug, Serialize)]
struct Answer {
    /// When it was read, RFC 3339 UTC.
    built_at: String,
    /// When nflverse last changed its file, RFC 3339 UTC, if known.
    updated_at: Option<String>,
    /// The page's title, without the site's name.
    title: String,
    /// What goes in the page's `<main>`.
    body: String,
}

/// The answer as JSON.
pub fn answer(args: &Args) -> anyhow::Result<String> {
    let built_at = crate::rfc3339(SystemTime::now());
    let files = injuries::Args::reading(&args.games, args.injuries.as_deref());
    let (report, weeks) = injuries::Files::read(&files)?.latest(&built_at)?;
    let content = injuries_page::content(&report);
    let bar = injuries_page::bar(&weeks, None);
    Ok(serde_json::to_string(&Answer {
        built_at,
        updated_at: report.updated_at,
        title: content.title.clone(),
        body: content.with_bar(&bar),
    })?)
}
