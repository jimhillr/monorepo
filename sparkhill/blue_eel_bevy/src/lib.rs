//! Blue Eel's practice screen drawn with Bevy, an experiment for the
//! domain experts to compare with the web app's canvas (Jim, 2026-12-05;
//! `sparkhill/issues/bevy-practice-screen-experiment.md`). The letters,
//! layout and checks are the web app's own, from `sparkhill_tracing`; this
//! crate only draws and takes the pointer. Nothing leaves the device
//! (SPRK-006): it makes no requests at all.

pub mod corridor;
pub mod embed;
pub mod ink;
pub mod lesson;
pub mod num;
pub mod practice;
pub mod screen;
pub mod shapes;
pub mod stage;
#[cfg(target_arch = "wasm32")]
pub mod web;

use bevy::prelude::*;
use bevy::winit::{UpdateMode, WinitSettings};
use practice::Practice;
use sparkhill_tracing::letters::Letters;
use std::time::Duration;

/// The canvas the web build draws into inside Blue Eel's web page, which
/// the page puts there before it starts the build
/// (`blue_eel/src/bevy_js.rs`). Without one the build is the standalone
/// screen, in the `#bevy` canvas of its own page.
pub const EMBEDDED_CANVAS: &str = "canvas[data-eel-bevy]";

/// The letter practised when the address names none, as the web app's
/// letter level starts.
pub const FIRST: &str = "b";

/// The letter or word to practise from a page address's query, such as
/// `?practice=b` (the web app's practice links), or [`FIRST`]. Only the
/// first of a comma-separated list, and only one Blue Eel can draw.
#[must_use]
pub fn word_from_query(query: &str) -> String {
    query
        .trim_start_matches('?')
        .split('&')
        .filter_map(|pair| pair.strip_prefix("practice="))
        .flat_map(|list| list.split([',', '+', ' ']))
        .map(|w| w.replace("%20", ""))
        .find(|w| lesson::demonstration(Letters::default(), w).is_some())
        .unwrap_or_else(|| FIRST.to_string())
}

/// The query of the page this runs in (web), or `?practice=` and the first
/// argument (desktop).
fn query() -> String {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window()
            .and_then(|w| w.location().search().ok())
            .unwrap_or_default()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::env::args()
            .nth(1)
            .map_or_default(|w| format!("?practice={w}"))
    }
}

/// Whether the web build runs inside Blue Eel's page ([`EMBEDDED_CANVAS`]).
fn embedded() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.query_selector(EMBEDDED_CANVAS).ok().flatten())
            .is_some()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        false
    }
}

/// Builds the app and runs the practice screen until the window closes:
/// on its own, the letter or word the address names; inside Blue Eel's
/// page, whatever the page asks for (`embed.rs`).
pub fn main() -> AppExit {
    let embedded = embedded();
    let practice = if embedded {
        Practice::blank()
    } else {
        let word = word_from_query(&query());
        match Practice::new(Letters::default(), &word) {
            Some(practice) => practice,
            None => return AppExit::from_code(1),
        }
    };
    let canvas = if embedded { EMBEDDED_CANVAS } else { "#bevy" };
    let mut app = App::new();
    app.add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            title: String::from("Blue Eel"),
            // The web build draws into its canvas and fills the canvas's
            // parent; desktop ignores both.
            canvas: Some(String::from(canvas)),
            fit_canvas_to_parent: true,
            ..default()
        }),
        ..default()
    }))
    // Draw on change only: a frame for each input, and none while the
    // screen is still. The demonstration and the reward ask for their
    // own frames.
    .insert_resource(WinitSettings {
        focused_mode: UpdateMode::reactive_low_power(Duration::from_secs(5)),
        unfocused_mode: UpdateMode::reactive_low_power(Duration::from_secs(60)),
    })
    .add_plugins(screen::PracticeScreen { practice, embedded });
    #[cfg(target_arch = "wasm32")]
    if embedded {
        app.add_plugins(web::WebPlugin);
    }
    app.run()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_practice_link_names_the_word() {
        assert_eq!(word_from_query("?practice=fun"), "fun");
        assert_eq!(word_from_query("?technique=pattern&practice=o,a"), "o");
        assert_eq!(word_from_query("practice=L"), "L");
    }

    #[test]
    fn no_or_an_unknown_word_starts_with_b() {
        assert_eq!(word_from_query(""), FIRST);
        assert_eq!(word_from_query("?practice=<script>"), FIRST);
        assert_eq!(word_from_query("?practice=1,2,x"), "x");
    }
}
