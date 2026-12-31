//! What the pages' tests share.
#![allow(clippy::unwrap_used)]

use cued_core::{Day, EpisodeId, FilmId, ShowId};
use cued_wire::{Card, EpisodeLine, TitleId};
use dioxus::prelude::*;

/// `page` as HTML, inside a router and with nobody signed in.
pub fn html(page: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(Harness).with_root_context(Page(page));
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom).replace("&#39;", "'")
}

#[derive(Clone, Copy)]
struct Page(fn() -> Element);

#[component]
fn Harness() -> Element {
    crate::session::provide();
    crate::sharing::provide(|| ());
    rsx! { Router::<TestRoute> {} }
}

#[derive(Clone, Routable, Debug, PartialEq)]
enum TestRoute {
    #[route("/")]
    Tested {},
}

#[component]
fn Tested() -> Element {
    use_context::<Page>().0()
}

/// What a screen reader and a person read, with one space between words.
pub fn text(html: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    for c in html.chars() {
        match c {
            '<' => {
                inside = true;
                out.push(' ');
            }
            '>' => inside = false,
            c if !inside => out.push(c),
            _ => {}
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn black_sails() -> Card {
    Card {
        id: TitleId::Show(ShowId(2913)),
        title: "Black Sails".into(),
        year: Some(2014),
    }
}

pub fn casino_royale() -> Card {
    Card {
        id: TitleId::Film(FilmId(2_430_466)),
        title: "Casino Royale".into(),
        year: Some(2006),
    }
}

pub fn episode(number: u32, out: bool, watched: bool) -> EpisodeLine {
    EpisodeLine {
        id: EpisodeId(u64::from(number)),
        number: Some(number),
        name: format!("Part {number}"),
        released: Day::new(2014, 1, 25).ok(),
        out,
        watched,
    }
}
