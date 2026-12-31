//! Up next: the rest of what you started (CUED-004 to CUED-006).

use cued_wire::{Mark, Next, Standing, TitleId, What, Why};
use dioxus::prelude::*;

use crate::api::use_api;
use crate::parts::{AddButton, Outcome, Row, Tap, Trouble, Waiting, use_tap};
use crate::words;

#[component]
pub fn UpNext() -> Element {
    let api = use_api();
    let mut next = use_resource(move || async move { api.get::<Vec<Next>>("/api/up-next").await });
    let tap = use_tap(move |()| next.restart());
    rsx! {
        h1 { "Up next" }
        p { class: "cued-quiet", "The rest of what you started, worked out only from what you marked as watched." }
        Outcome { tap }
        match &*next.read() {
            None => rsx! { Waiting {} },
            Some(Err(failed)) => rsx! {
                Trouble { failed: failed.clone(), on_retry: move |()| next.restart() }
            },
            Some(Ok(next)) => rsx! { Suggestions { next: next.clone(), tap } },
        }
    }
}

/// How many films of a series show before the rest fold away. One James
/// Bond film watched leaves over 20, which would push everything else off
/// the page.
const FIRST: usize = 3;

/// The films of one series, or one show, in the Worker's order.
fn groups(next: Vec<Next>) -> Vec<(Option<String>, Vec<Next>)> {
    let mut groups: Vec<(Option<String>, Vec<Next>)> = Vec::new();
    for next in next {
        let series = match &next.why {
            Why::Series { series } => Some(series.clone()),
            Why::Show { .. } => None,
        };
        match groups.last_mut() {
            Some((last, films)) if *last == series => films.push(next),
            _ => groups.push((series, vec![next])),
        }
    }
    groups
}

#[component]
fn Suggestions(next: Vec<Next>, tap: Tap) -> Element {
    if next.is_empty() {
        return rsx! {
            p { "Nothing is waiting. Mark an episode or a movie as watched, and the rest of its show or series shows up here." }
        };
    }
    rsx! {
        for (series, titles) in groups(next) {
            section { key: "{titles[0].card.id}",
                if let Some(series) = &series {
                    h2 { "{series}" }
                }
                ul { class: "cued-rows",
                    for title in titles.iter().take(FIRST) {
                        Suggestion { key: "{title.card.id}", title: title.clone(), tap }
                    }
                }
                if titles.len() > FIRST {
                    details { class: "cued-more",
                        summary { "{titles.len() - FIRST} more in this series" }
                        ul { class: "cued-rows",
                            for title in titles.iter().skip(FIRST) {
                                Suggestion { key: "{title.card.id}", title: title.clone(), tap }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn Suggestion(title: Next, tap: Tap) -> Element {
    let Next { card, listed, why } = title;
    let line = match &why {
        Why::Show { .. } => words::why(&why),
        Why::Series { .. } => words::kind_and_year(&card),
    };
    let watched = match (card.id, &why) {
        (TitleId::Show(show), Why::Show { next, .. }) => Some(What::Episode {
            show,
            episode: next.id,
        }),
        _ => None,
    };
    let shown = card.clone();
    rsx! {
        Row { card: card.clone(), line,
            if let Some(what) = watched {
                button {
                    class: "cued-button",
                    aria_label: "I watched the next episode of {card.title}",
                    onclick: move |_| {
                        let mark = Mark { what, watched: true, go_ahead: false };
                        tap.mark(mark, words::done(&shown, &mark, Some(&why)));
                    },
                    "Watched it"
                }
            }
            AddButton { card: card.clone(), standing: if listed { Standing::Listed } else { Standing::Neither }, tap }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{black_sails, casino_royale, episode, html, text};

    #[component]
    fn Shown(next: Vec<Next>) -> Element {
        let tap = use_tap(|()| {});
        rsx! { Suggestions { next, tap } }
    }

    fn rest_of_the_show(listed: bool) -> Next {
        Next {
            card: black_sails(),
            listed,
            why: Why::Show {
                next: episode(1, true, false),
                season: 4,
                seasons_left: vec![4, 5],
            },
        }
    }

    fn film(listed: bool) -> Next {
        Next {
            card: casino_royale(),
            listed,
            why: Why::Series {
                series: "James Bond".into(),
            },
        }
    }

    #[test]
    fn cued_005_a_show_says_the_seasons_left_and_a_film_its_series() {
        let page = html(|| rsx! { Shown { next: vec![rest_of_the_show(true), film(false)] } });
        let words = text(&page);
        let show = "Black Sails Seasons 4 and 5 left. Next: season 4, episode 1.";
        assert!(words.contains(show), "{words}");
        assert!(
            words.contains("James Bond Casino Royale Movie, 2006"),
            "{words}"
        );
    }

    #[test]
    fn cued_006_what_is_not_listed_has_an_add_button_and_what_is_listed_says_so() {
        let listed = text(&html(|| rsx! { Shown { next: vec![film(true)] } }));
        assert!(listed.contains("On your list"), "{listed}");
        assert!(!listed.contains("Add"), "{listed}");
        let new = text(&html(|| rsx! { Shown { next: vec![film(false)] } }));
        assert!(new.contains("Add"), "{new}");
        assert!(!new.contains("On your list"), "{new}");
    }

    #[test]
    fn a_long_series_folds_after_its_first_films_and_leaves_none_out() {
        let page = html(|| {
            let many = |n| Next {
                card: cued_wire::Card {
                    id: TitleId::Film(cued_core::FilmId(n)),
                    ..casino_royale()
                },
                ..film(false)
            };
            rsx! { Shown { next: (1..=25).map(many).collect::<Vec<_>>() } }
        });
        assert!(text(&page).contains("22 more in this series"));
        assert_eq!(page.matches("cued-row-title").count(), 25);
        assert_eq!(
            page.find("<details")
                .map(|at| page[..at].matches("cued-row-title").count()),
            Some(3)
        );
    }

    #[test]
    fn cued_004_with_nothing_watched_nothing_is_suggested() {
        let page = text(&html(|| rsx! { Shown { next: vec![] } }));
        assert!(page.starts_with("Nothing is waiting."), "{page}");
    }
}
