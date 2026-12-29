//! The row of links under a game's time (`GameLinks` in
//! `web/src/game_links.rs`), as the app draws it.

use crate::play_by_play;
use crate::prerender::escape;

/// The row for game `id` on `team`'s page.
pub fn row(id: &str, team: &str) -> String {
    play_by_play::link(id, team).map_or_else(String::new, |link| {
        format!(
            "<span class=\"game-links\"><a href=\"{}\" rel=\"noopener\" aria-label=\"{}\">{}</a></span>",
            escape(&link.url),
            escape(&link.name),
            play_by_play::LABEL
        )
    })
}
