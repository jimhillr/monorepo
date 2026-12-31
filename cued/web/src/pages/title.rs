//! One title: a show's seasons and episodes, or a film, with ticks.

use cued_core::suggestion::State;
use cued_core::{Day, ShowId};
use cued_wire::{
    Add, Card, Detail, EpisodeLine, Mark, Season, SeriesLine, Standing, TitleId, TitlePage,
    TogetherOnly, What, WithPartner,
};
use dioxus::prelude::*;

use crate::Route;
use crate::api::use_api;
use crate::pages::partner::Offer;
use crate::parts::{AddButton, Outcome, Tap, Tick, TogetherNote, Trouble, Waiting, use_tap};
use crate::sharing::use_ours;
use crate::words;

#[component]
pub fn Title(id: ReadSignal<TitleId>) -> Element {
    let api = use_api();
    let mut page = use_resource(move || {
        let path = format!("/api/titles/{}", id());
        async move { api.get::<TitlePage>(&path).await }
    });
    let ours = use_ours();
    let tap = use_tap(move |()| {
        page.restart();
        ours.refresh.call(());
    });
    match &*page.read() {
        None => rsx! { Waiting {} },
        Some(Err(failed)) => rsx! {
            Trouble { failed: failed.clone(), on_retry: move |()| page.restart() }
        },
        // Another title is on its way.
        Some(Ok(page)) if page.card.id != id() => rsx! { Waiting {} },
        Some(Ok(page)) => rsx! { Page { page: page.clone(), tap } },
    }
}

#[component]
fn Page(page: TitlePage, tap: Tap) -> Element {
    let TitlePage {
        card,
        credit,
        standing,
        partner,
        detail,
    } = page;
    let ended = matches!(&detail, Detail::Show { ended: true, .. });
    let remove = card.clone();
    rsx! {
        article { class: "cued-title",
            h1 { "{card.title}" }
            p { class: "cued-quiet",
                {words::kind_and_year(&card)}
                if ended {
                    ", ended"
                }
            }
            div { class: "cued-actions",
                match standing {
                    Standing::Neither => rsx! { AddButton { card: card.clone(), standing, tap } },
                    Standing::Listed => rsx! {
                        span { class: "cued-chip", "On your list" }
                        button { class: "cued-button", onclick: move |_| tap.remove(&remove), "Remove from list" }
                    },
                    Standing::Watched => rsx! { span { class: "cued-chip", "Watched" } },
                }
            }
            Outcome { tap }
            if let Some(with) = partner {
                Shared { card: card.clone(), standing, with, tap }
            }
            match (card.id, detail) {
                (TitleId::Show(show), Detail::Show { progress, seasons, specials, .. }) => rsx! {
                    p { {words::progress(progress)} }
                    Seasons { card: card.clone(), show, all: standing == Standing::Watched, seasons, specials, tap }
                },
                (TitleId::Film(film), Detail::Film { released, out, watched, series }) => rsx! {
                    FilmTick { card: card.clone(), mark: What::Film { film }, released, out, watched, tap }
                    for line in series {
                        SeriesOf { key: "{line.title}", line, here: card.id }
                    }
                },
                _ => rsx! {},
            }
            p { class: "cued-credit",
                "Facts from "
                a { href: "{credit.url}", rel: "noopener", "{credit.source}" }
                "."
            }
        }
    }
}

/// What a title is to the two who share.
#[component]
fn Shared(card: Card, standing: Standing, with: WithPartner, tap: Tap) -> Element {
    let api = use_api();
    let id = card.id;
    let both = standing == Standing::Listed && with.theirs == Standing::Listed;
    let can_suggest = standing == Standing::Listed
        && with.theirs == Standing::Neither
        && with.sent != Some(State::Waiting);
    let title = card.title.clone();
    let suggest = move |_| {
        let call = async move { api.post("/api/partner/suggestions", &Add { id }).await };
        tap.send(format!("Suggested to your partner: {title}."), call);
    };
    let title = card.title.clone();
    let together = move |_| {
        let on = !with.together.only;
        let done = if on {
            "Together only"
        } else {
            "No longer together only"
        };
        let body = TogetherOnly { id, on };
        let call = async move { api.post("/api/partner/together", &body).await };
        tap.send(format!("{done}: {title}."), call);
    };
    rsx! {
        section { class: "cued-with", aria_labelledby: "cued-with",
            h2 { id: "cued-with", "You and your partner" }
            p { {words::with_partner(&with)} }
            if with.offered {
                Offer { card: card.clone(), tap }
            }
            div { class: "cued-actions",
                TogetherNote { together: with.together }
                if can_suggest {
                    button { class: "cued-button", onclick: suggest, "Suggest to your partner" }
                }
                if both || with.together.only {
                    button { class: "cued-button", onclick: together,
                        if with.together.only { "Lift together only" } else { "Keep to watch together" }
                    }
                }
            }
        }
    }
}

#[component]
fn FilmTick(
    card: Card,
    mark: What,
    released: Option<Day>,
    out: bool,
    watched: Option<Day>,
    tap: Tap,
) -> Element {
    let line = match (watched, out, released) {
        (Some(on), ..) => format!("Watched on {}", words::day(on)),
        (None, true, _) => "Watched".into(),
        (None, false, Some(on)) => format!("Out on {}", words::day(on)),
        (None, false, None) => "Not out yet".into(),
    };
    rsx! {
        div { class: "cued-film",
            Tick {
                label: "I watched {card.title}",
                ticked: watched.is_some(),
                disabled: !out,
                on_tap: move |watched| {
                    let mark = Mark { what: mark, watched, go_ahead: false };
                    tap.mark(mark, words::done(&card, &mark, None));
                },
                span { "{line}" }
            }
        }
    }
}

#[component]
fn SeriesOf(line: SeriesLine, here: TitleId) -> Element {
    rsx! {
        section {
            h2 { "{line.title}" }
            ol { class: "cued-series",
                for film in line.films {
                    li { key: "{film.card.id}",
                        if film.card.id == here {
                            strong { aria_current: "true", "{film.card.title}" }
                        } else {
                            Link { to: Route::Title { id: film.card.id }, "{film.card.title}" }
                        }
                        span { class: "cued-quiet",
                            if let Some(year) = film.card.year {
                                " {year}"
                            }
                            if film.watched {
                                ", watched"
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn Seasons(
    card: Card,
    show: ShowId,
    all: bool,
    seasons: Vec<Season>,
    specials: Vec<EpisodeLine>,
    tap: Tap,
) -> Element {
    // The season they are in opens by itself.
    let left = |season: &Season| season.episodes.iter().any(|e| e.out && !e.watched);
    let current = seasons.iter().find(|season| left(season)).map(|s| s.number);
    let whole = card.clone();
    rsx! {
        if !seasons.is_empty() {
            Tick {
                label: "I watched all of {card.title}",
                ticked: all,
                on_tap: move |watched| {
                    let mark = Mark { what: What::Show { show }, watched, go_ahead: false };
                    tap.mark(mark, words::done(&whole, &mark, None));
                },
                span { "The whole show" }
            }
        }
        for season in seasons {
            Episodes {
                key: "{season.number}",
                name: "Season {season.number}",
                open: current == Some(season.number),
                whole: Some(What::Season { show, season: season.number }),
                all: season.episodes.iter().all(|e| e.watched || !e.out) && season.episodes.iter().any(|e| e.watched),
                episodes: season.episodes,
                card: card.clone(),
                show,
                tap,
            }
        }
        if !specials.is_empty() {
            Episodes { name: "Specials", open: false, whole: None, all: false, episodes: specials, card, show, tap }
        }
    }
}

/// A season that folds away, with a tick for all of it.
#[component]
fn Episodes(
    name: String,
    open: bool,
    whole: Option<What>,
    all: bool,
    episodes: Vec<EpisodeLine>,
    card: Card,
    show: ShowId,
    tap: Tap,
) -> Element {
    // Opened once; then it stays as they leave it.
    let open = use_hook(|| open);
    let seen = episodes.iter().filter(|e| e.watched).count();
    let count = episodes.len();
    let title = card.title.clone();
    let nothing_out = !episodes.iter().any(|e| e.out);
    let season_words = format!("{}, {}", card.title, name.to_lowercase());
    rsx! {
        details { class: "cued-season", open,
            summary {
                h2 { "{name}" }
                span { class: "cued-quiet", "{seen} of {count} watched" }
            }
            if let Some(what) = whole {
                Tick {
                    label: "I watched all of {season_words}",
                    ticked: all,
                    disabled: nothing_out,
                    on_tap: move |watched| {
                        let verb = if watched { "Marked as watched" } else { "No longer marked as watched" };
                        tap.mark(Mark { what, watched, go_ahead: false }, format!("{verb}: {season_words}."));
                    },
                    span { "All of it" }
                }
            }
            ul { class: "cued-episodes",
                for episode in episodes {
                    li { key: "{episode.id.0}",
                        EpisodeTick { episode, title: title.clone(), show, tap }
                    }
                }
            }
        }
    }
}

#[component]
fn EpisodeTick(episode: EpisodeLine, title: String, show: ShowId, tap: Tap) -> Element {
    let name = match episode.number {
        Some(number) => format!("{number}. {}", episode.name),
        None => episode.name.clone(),
    };
    let when = match (episode.released, episode.out) {
        (Some(day), true) => words::day(day),
        (Some(day), false) => format!("Out on {}", words::day(day)),
        (None, _) => "No date yet".into(),
    };
    let what = What::Episode {
        show,
        episode: episode.id,
    };
    let said = format!("{title}, {name}");
    rsx! {
        Tick {
            label: "I watched {name}",
            ticked: episode.watched,
            // A tick on one whose date has moved can still be taken off.
            disabled: !episode.out && !episode.watched,
            on_tap: move |watched| {
                let verb = if watched { "Marked as watched" } else { "No longer marked as watched" };
                tap.mark(Mark { what, watched, go_ahead: false }, format!("{verb}: {said}."));
            },
            span { class: "cued-episode-name", "{name}" }
            span { class: "cued-quiet", "{when}" }
        }
    }
}

#[cfg(test)]
mod tests {
    use cued_wire::{Credit, Progress, SeriesFilm, Together};

    use super::*;
    use crate::testing::{black_sails, casino_royale, episode, html, text};

    #[component]
    fn Shown(page: TitlePage) -> Element {
        let tap = use_tap(|()| {});
        rsx! { Page { page, tap } }
    }

    fn show() -> TitlePage {
        let card = black_sails();
        let season = |number, episodes: Vec<EpisodeLine>| Season {
            number,
            watched: episodes.iter().all(|episode| episode.watched),
            episodes,
        };
        TitlePage {
            credit: credit(card.id),
            card,
            standing: Standing::Listed,
            partner: None,
            detail: Detail::Show {
                ended: true,
                progress: Progress {
                    watched: 3,
                    released: 5,
                },
                seasons: vec![
                    season(1, vec![episode(1, true, true), episode(2, true, true)]),
                    season(2, vec![episode(3, true, true), episode(4, true, false)]),
                    season(3, vec![episode(5, false, false)]),
                ],
                specials: vec![episode(6, true, false)],
            },
        }
    }

    fn credit(id: TitleId) -> Credit {
        Credit::of(id).unwrap_or_else(|| Credit {
            source: String::new(),
            url: String::new(),
        })
    }

    /// Every opening tag with this in it.
    fn tags<'a>(page: &'a str, has: &str) -> Vec<&'a str> {
        let tags = page.split('<').filter_map(|rest| rest.split('>').next());
        tags.filter(|tag| tag.contains(has)).collect()
    }

    #[test]
    fn cued_003_a_show_has_a_tick_for_each_episode_each_season_and_the_whole() {
        let page = html(|| rsx! { Shown { page: show() } });
        let ticks = tags(&page, r#"role="checkbox""#);
        // The show, three seasons, five episodes and a special.
        assert_eq!(ticks.len(), 10, "{ticks:?}");
        let ticked = |label: &str| {
            let tick = ticks.iter().find(|tick| tick.contains(label));
            tick.is_some_and(|tick| tick.contains(r#"aria-checked="true""#))
        };
        assert!(ticked("I watched all of Black Sails, season 1"));
        assert!(!ticked("I watched all of Black Sails, season 2"));
        assert!(ticked("I watched 3. Part 3"));
        assert!(!ticked("I watched 4. Part 4"));
        // Season 3 isn't out, so neither it nor its episode can be ticked.
        assert_eq!(ticks.iter().filter(|t| t.contains("disabled")).count(), 2);
        let words = text(&page);
        assert!(words.contains("3 of 5 episodes watched"), "{words}");
        assert!(words.contains("On your list Remove from list"), "{words}");
    }

    #[test]
    fn only_the_season_they_are_in_starts_open() {
        let page = html(|| rsx! { Shown { page: show() } });
        let open: Vec<bool> = tags(&page, "details class")
            .iter()
            .map(|tag| tag.contains("open"))
            .collect();
        assert_eq!(open, [false, true, false, false]);
    }

    fn film(watched: Option<Day>) -> TitlePage {
        let card = casino_royale();
        let other = SeriesFilm {
            card: black_sails(),
            watched: true,
        };
        TitlePage {
            credit: credit(card.id),
            standing: Standing::Neither,
            partner: None,
            detail: Detail::Film {
                released: Day::new(2006, 11, 14).ok(),
                out: true,
                watched,
                series: vec![SeriesLine {
                    title: "James Bond".into(),
                    films: vec![
                        SeriesFilm {
                            card: card.clone(),
                            watched: false,
                        },
                        other,
                    ],
                }],
            },
            card,
        }
    }

    #[test]
    fn cued_003_a_film_has_one_tick_and_the_day_it_was_watched() {
        let page = html(|| rsx! { Shown { page: film(None) } });
        let ticks = tags(&page, r#"role="checkbox""#);
        assert_eq!(ticks.len(), 1);
        assert!(ticks[0].contains(r#"aria-checked="false""#));
        // It was never on the list, and can be marked all the same.
        assert!(text(&page).contains("Add"));
        let page = html(|| rsx! { Shown { page: film(Day::new(2026, 12, 31).ok()) } });
        assert!(text(&page).contains("Watched on Dec 31, 2026"));
    }

    /// The film, listed, with a partner for whom it stands as `theirs`.
    fn between(theirs: Standing, together: Together, sent: Option<State>) -> TitlePage {
        TitlePage {
            standing: Standing::Listed,
            partner: Some(WithPartner {
                theirs,
                progress: None,
                together,
                sent,
                offered: false,
            }),
            ..film(None)
        }
    }

    #[test]
    fn cued_011_a_title_on_your_list_can_be_suggested_until_they_have_it() {
        let offers = |page: String| text(&page).contains("Suggest to your partner");
        assert!(offers(html(|| {
            rsx! { Shown { page: between(Standing::Neither, Together::default(), None) } }
        })));
        assert!(offers(html(|| {
            let sent = Some(State::Rejected);
            rsx! { Shown { page: between(Standing::Neither, Together::default(), sent) } }
        })));
        let waiting = html(|| {
            let sent = Some(State::Waiting);
            rsx! { Shown { page: between(Standing::Neither, Together::default(), sent) } }
        });
        assert!(text(&waiting).contains("they haven't answered yet"));
        assert!(!offers(waiting));
    }

    #[test]
    fn cued_014_only_a_title_both_have_can_be_kept_for_together() {
        let words = |page: String| text(&page);
        let both = words(html(|| {
            rsx! { Shown { page: between(Standing::Listed, Together::default(), None) } }
        }));
        assert!(both.contains("Keep to watch together"), "{both}");
        let marked = words(html(|| {
            let only = true;
            let together = Together {
                only,
                went_ahead: None,
            };
            rsx! { Shown { page: between(Standing::Listed, together, None) } }
        }));
        assert!(
            marked.contains("Together only Lift together only"),
            "{marked}"
        );
        let one = words(html(|| {
            rsx! { Shown { page: between(Standing::Neither, Together::default(), None) } }
        }));
        assert!(!one.contains("together"), "{one}");
    }

    #[test]
    fn cued_016_every_title_links_to_its_source() {
        for (page, name, url) in [
            (
                html(|| rsx! { Shown { page: show() } }),
                "TVmaze",
                "https://www.tvmaze.com/shows/182",
            ),
            (
                html(|| rsx! { Shown { page: film(None) } }),
                "Wikidata",
                "https://www.wikidata.org/wiki/Q151904",
            ),
        ] {
            assert!(page.contains(&format!(r#"href="{url}""#)), "{page}");
            assert!(text(&page).contains(&format!("Facts from {name}")));
        }
    }
}
