//! The row of links under a game's time, on Picks and Schedule: where to
//! follow it off this site. `cli/src/game_links.rs` draws the same row before
//! the app runs.

use bear_down_core::listen::{self, Way};
use bear_down_core::words::listen as listen_words;
use dioxus::prelude::*;

use crate::kickoff::{self, Status};
use crate::play_by_play;

/// The best free way for a fan of `team` to hear a game (BEAR-029), or
/// `None` once it is over at `now`: there is nothing left to hear.
pub fn listen_way(
    gameday: &str,
    gametime: Option<&str>,
    (away, home): (&str, &str),
    team: &str,
    in_market: bool,
    now: f64,
) -> Option<Way> {
    if kickoff::status(gameday, gametime, now) == Status::Played {
        return None;
    }
    listen::best(gameday, gametime, away, home, team, in_market)
}

#[component]
pub fn GameLinks(
    /// The game's id (`2026_17_DET_CHI`).
    id: String,
    /// The team whose page this is.
    team: String,
    /// How to hear it for free ([`listen_way`]), while it isn't over.
    #[props(default)]
    listen: Option<Way>,
) -> Element {
    let play_by_play = play_by_play::link(&id, &team);
    let listen = listen.and_then(listen_words::link);
    if play_by_play.is_none() && listen.is_none() {
        return rsx! {};
    }
    rsx! {
        span { class: "game-links",
            if let Some((label, url)) = listen {
                a { class: "listen-link", href: "{url}", rel: "noopener", "{label}" }
            }
            if let Some(link) = play_by_play {
                a { href: "{link.url}", rel: "noopener", aria_label: "{link.name}", {play_by_play::LABEL} }
            }
        }
    }
}
