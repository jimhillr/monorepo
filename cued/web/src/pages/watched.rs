//! Everything you watched, the latest first.

use cued_wire::WatchedTitle;
use dioxus::prelude::*;

use crate::api::use_api;
use crate::parts::{Row, Trouble, Waiting};
use crate::words;

#[component]
pub fn Watched() -> Element {
    let api = use_api();
    let mut titles =
        use_resource(move || async move { api.get::<Vec<WatchedTitle>>("/api/watched").await });
    rsx! {
        h1 { "Watched" }
        match &*titles.read() {
            None => rsx! { Waiting {} },
            Some(Err(failed)) => rsx! {
                Trouble { failed: failed.clone(), on_retry: move |()| titles.restart() }
            },
            Some(Ok(titles)) => rsx! { History { titles: titles.clone() } },
        }
    }
}

fn line(title: &WatchedTitle) -> String {
    let on = words::day(title.on);
    match title.progress {
        // Only specials.
        Some(progress) if progress.watched == 0 => format!("Specials only. Last on {on}"),
        Some(progress) => format!("{}. Last on {on}", words::progress(progress)),
        None => format!("{}. Watched on {on}", words::kind_and_year(&title.card)),
    }
}

#[component]
fn History(titles: Vec<WatchedTitle>) -> Element {
    rsx! {
        if titles.is_empty() {
            p { "Nothing yet. Open any movie or show and tick what you have seen. It doesn't have to be on your list." }
        }
        ul { class: "cued-rows",
            for title in titles {
                Row { key: "{title.card.id}", card: title.card.clone(), line: line(&title) }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use cued_core::Day;
    use cued_wire::Progress;

    use super::*;
    use crate::testing::{black_sails, casino_royale, html, text};

    #[test]
    fn cued_003_each_title_says_when_and_how_much() {
        let page = html(|| {
            let Ok(on) = Day::new(2026, 12, 31) else {
                return rsx! {};
            };
            let progress = |watched| {
                Some(Progress {
                    watched,
                    released: 38,
                })
            };
            let title = |card, progress| WatchedTitle { card, on, progress };
            let titles = vec![
                title(black_sails(), progress(8)),
                title(casino_royale(), None),
            ];
            rsx! { History { titles } }
        });
        let words = text(&page);
        assert!(
            words.contains("Black Sails 8 of 38 episodes watched. Last on Dec 31, 2026"),
            "{words}"
        );
        let film = "Casino Royale Movie, 2006. Watched on Dec 31, 2026";
        assert!(words.contains(film), "{words}");
    }
}
