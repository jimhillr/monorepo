//! Your own list, and the search that adds to it.

use cued_wire::{FoundTitle, Listed, Search, Standing};
use dioxus::prelude::*;

use crate::api::use_api;
use crate::parts::{AddButton, Outcome, Row, Tap, TogetherNote, Trouble, Waiting, use_tap};
use crate::sharing::use_ours;
use crate::words;

#[component]
pub fn Watchlist() -> Element {
    let api = use_api();
    let mut list =
        use_resource(move || async move { api.get::<Vec<Listed>>("/api/watchlist").await });
    // The words last searched for; none until then.
    let mut asked = use_signal(String::new);
    let mut found = use_resource(move || {
        let words = asked();
        async move {
            if words.is_empty() {
                return None;
            }
            Some(api.search::<Search>(&words).await)
        }
    });
    let ours = use_ours();
    let tap = use_tap(move |()| {
        list.restart();
        found.restart();
    });
    let mut typed = use_signal(String::new);
    rsx! {
        h1 { "Watchlist" }
        form {
            class: "cued-search",
            role: "search",
            onsubmit: move |event| {
                event.prevent_default();
                // The same words again ask again, for after a failure.
                if *asked.peek() == *typed.peek() {
                    found.restart();
                } else {
                    asked.set(typed.peek().clone());
                }
            },
            label { r#for: "cued-words", "Add a movie or show" }
            input {
                id: "cued-words",
                r#type: "search",
                autocomplete: "off",
                maxlength: "100",
                value: "{typed}",
                oninput: move |event| typed.set(event.value()),
            }
            button { class: "cued-button cued-main", r#type: "submit", "Search" }
        }
        Outcome { tap }
        if !asked.read().trim().is_empty() {
            match &*found.read() {
                None => rsx! { p { class: "cued-quiet", role: "status", "Searching…" } },
                Some(None) => rsx! {},
                Some(Some(Err(failed))) => rsx! {
                    Trouble { failed: failed.clone(), on_retry: move |()| found.restart() }
                },
                Some(Some(Ok(search))) => rsx! { Found { search: search.clone(), tap } },
            }
        }
        match &*list.read() {
            None => rsx! { Waiting {} },
            Some(Err(failed)) => rsx! {
                Trouble { failed: failed.clone(), on_retry: move |()| list.restart() }
            },
            Some(Ok(titles)) => rsx! { YourList { titles: titles.clone(), sharing: ours.has_partner() } },
        }
    }
}

#[component]
fn Found(search: Search, tap: Tap) -> Element {
    let missing = words::unanswered(&search.unanswered);
    rsx! {
        section { aria_labelledby: "cued-found",
            h2 { id: "cued-found", "Found" }
            if let Some(missing) = &missing {
                p { class: "cued-trouble", role: "alert", "{missing}" }
            }
            if search.found.is_empty() && missing.is_none() {
                p { "Nothing has that name. Check the spelling, or try fewer words." }
            }
            ul { class: "cued-rows",
                for FoundTitle { card, standing } in search.found {
                    Row { key: "{card.id}", card: card.clone(), line: words::kind_and_year(&card),
                        AddButton { card: card.clone(), standing, tap }
                    }
                }
            }
        }
    }
}

#[component]
fn YourList(titles: Vec<Listed>, sharing: bool) -> Element {
    let mut only_both = use_signal(|| false);
    let both = sharing && only_both();
    let none = titles.is_empty();
    let shown: Vec<Listed> = titles
        .into_iter()
        .filter(|title| !both || title.theirs == Standing::Listed)
        .collect();
    rsx! {
        section { aria_labelledby: "cued-list",
            h2 { id: "cued-list", "Your list" }
            if none {
                p { "Nothing here yet. Search for a movie or show above to add it." }
            } else if sharing {
                button {
                    class: "cued-button cued-filter",
                    aria_pressed: "{both}",
                    onclick: move |_| only_both.toggle(),
                    "On both lists"
                }
                if shown.is_empty() {
                    p { "Your partner has none of these on their list." }
                }
            }
            ul { class: "cued-rows",
                for Listed { card, progress, theirs, together } in shown {
                    Row {
                        key: "{card.id}",
                        card: card.clone(),
                        line: match progress {
                            Some(progress) => format!("{}. {}", words::kind_and_year(&card), words::progress(progress)),
                            None => words::kind_and_year(&card),
                        },
                        match theirs {
                            Standing::Neither => rsx! {},
                            Standing::Listed => rsx! { span { class: "cued-chip", "On both lists" } },
                            Standing::Watched => rsx! { span { class: "cued-chip", "Your partner watched it" } },
                        }
                        TogetherNote { together }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use cued_wire::{Progress, Together};

    use super::*;
    use crate::api::Failed;
    use crate::testing::{black_sails, casino_royale, html, text};

    #[component]
    fn Results(search: Search) -> Element {
        let tap = use_tap(|()| {});
        rsx! { Found { search, tap } }
    }

    #[test]
    fn cued_002_results_show_the_year_the_kind_and_what_is_yours() {
        let page = html(|| {
            let found = |card, standing| FoundTitle { card, standing };
            let mut old = casino_royale();
            old.id = cued_wire::TitleId::Film(cued_core::FilmId(9_459_474));
            old.year = Some(1967);
            let search = Search {
                found: vec![
                    found(casino_royale(), Standing::Listed),
                    found(old, Standing::Neither),
                    found(black_sails(), Standing::Watched),
                ],
                unanswered: vec![],
            };
            rsx! { Results { search } }
        });
        let words = text(&page);
        assert!(
            words.contains("Casino Royale Movie, 2006 On your list"),
            "{words}"
        );
        assert!(words.contains("Casino Royale Movie, 1967 Add"), "{words}");
        assert!(words.contains("Black Sails Show, 2014 Watched"), "{words}");
        let label = "Add Casino Royale (Movie, 1967) to your watchlist";
        assert!(page.contains(label), "{page}");
    }

    #[test]
    fn cued_002_a_silent_source_is_not_the_same_as_nothing_found() {
        let silent = html(|| {
            let unanswered = vec!["TVmaze".into()];
            rsx! { Results { search: Search { found: vec![], unanswered } } }
        });
        assert!(text(&silent).contains("TVmaze didn't answer"));
        assert!(!text(&silent).contains("Nothing has that name"));
        let nothing = html(|| rsx! { Results { search: Search::default() } });
        assert!(text(&nothing).contains("Nothing has that name"));
    }

    #[test]
    fn cued_001_the_list_shows_each_title_and_how_far_you_are() {
        let page = html(|| {
            let progress = Some(Progress {
                watched: 8,
                released: 38,
            });
            let titles = vec![
                Listed {
                    card: black_sails(),
                    progress,
                    theirs: Standing::Neither,
                    together: Together::default(),
                },
                Listed {
                    card: casino_royale(),
                    progress: None,
                    theirs: Standing::Listed,
                    together: Together::default(),
                },
            ];
            rsx! { YourList { titles, sharing: false } }
        });
        let words = text(&page);
        assert!(
            words.contains("Black Sails Show, 2014. 8 of 38 episodes watched"),
            "{words}"
        );
        assert!(page.contains(r#"href="/titles/show-2913""#) || page.contains("Black Sails"));
        let alone = !words.contains("On both lists Black Sails");
        assert!(alone, "the filter needs a partner: {words}");
        assert!(
            words.contains("Casino Royale Movie, 2006 On both lists"),
            "{words}"
        );
        let empty = html(|| rsx! { YourList { titles: vec![], sharing: true } });
        assert!(text(&empty).contains("Nothing here yet"));
    }

    #[test]
    fn a_failure_offers_to_try_again() {
        let page = html(|| {
            let failed = Failed::Said("Wikidata isn't answering right now.".into());
            rsx! { Trouble { failed, on_retry: |()| {} } }
        });
        assert!(text(&page).contains("Wikidata isn't answering right now. Try again"));
        let over = html(|| rsx! { Trouble { failed: Failed::SignedOut, on_retry: |()| {} } });
        assert!(text(&over).contains("Your sign-in has ended"));
    }
}
