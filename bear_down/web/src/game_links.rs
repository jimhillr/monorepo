//! The row of links under a game's time, on Picks and Schedule: where to
//! follow it off this site. `cli/src/game_links.rs` draws the same row before
//! the app runs.

use dioxus::prelude::*;

use crate::play_by_play;

#[component]
pub fn GameLinks(
    /// The game's id (`2026_17_DET_CHI`).
    id: String,
    /// The team whose page this is.
    team: String,
) -> Element {
    let play_by_play = play_by_play::link(&id, &team);
    rsx! {
        if let Some(link) = play_by_play {
            span { class: "game-links",
                a { href: "{link.url}", rel: "noopener", aria_label: "{link.name}", {play_by_play::LABEL} }
            }
        }
    }
}
