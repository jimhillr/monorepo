//! The row of links under a game's time (`GameLinks` in
//! `web/src/game_links.rs`), as the app draws it.

use bear_down_core::kickoff::{self, Status};
use bear_down_core::listen;
use bear_down_core::words::listen as listen_words;

use crate::play_by_play;
use crate::prerender::escape;

/// The link to the best free way to hear a game (BEAR-029) for a fan in
/// `team`'s home market, or nothing once it is over at `now`.
pub fn listen(
    gameday: &str,
    gametime: Option<&str>,
    (away, home): (&str, &str),
    team: &str,
    now: f64,
) -> String {
    if kickoff::status(gameday, gametime, now) == Status::Played {
        return String::new();
    }
    listen::best(gameday, gametime, away, home, team, true)
        .and_then(listen_words::link)
        .map_or_else(String::new, |(label, url)| {
            format!(
                "<a class=\"listen-link\" href=\"{}\" rel=\"noopener\">{}</a>",
                escape(url),
                escape(&label)
            )
        })
}

/// The row for game `id` on `team`'s page, after its [`listen`] link.
pub fn row(id: &str, team: &str, listen: &str) -> String {
    let play_by_play = play_by_play::link(id, team).map_or_else(String::new, |link| {
        format!(
            "<a href=\"{}\" rel=\"noopener\" aria-label=\"{}\">{}</a>",
            escape(&link.url),
            escape(&link.name),
            play_by_play::LABEL
        )
    });
    if listen.is_empty() && play_by_play.is_empty() {
        return String::new();
    }
    format!("<span class=\"game-links\">{listen}{play_by_play}</span>")
}
