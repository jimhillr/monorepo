//! A book's page: the flip book and its words.
//!
//! Every page's picture and every verse is in the HTML, as a strip to swipe
//! through; `reader/` turns that same strip into a book.

use dioxus::prelude::*;

use crate::books::{Book, Ink, inked, number};
use crate::pack::{PAGES, SIDE};

/// What `page` (from 1) is, for its picture's alt text.
#[must_use]
pub fn page_name(book: &Book, page: usize) -> String {
    match page {
        1 => format!("Front cover of {}, by Jim Hill", book.title),
        26 => "Meet the Psy-Ents in this book".to_string(),
        27 => "More Psy-Ents adventures: the other books".to_string(),
        28 => "Back cover, with the ten science words".to_string(),
        _ => format!("Story page {} of 24", page - 1),
    }
}

#[component]
pub fn Verse(lines: Vec<String>) -> Element {
    rsx! {
        p {
            for (i , line) in lines.iter().enumerate() {
                if i > 0 {
                    br {}
                }
                for (ink , text) in inked(line) {
                    match ink {
                        Ink::Plain => rsx! { "{text}" },
                        Ink::Science => rsx! { b { class: "science", "{text}" } },
                        Ink::Pretend => rsx! { b { class: "pretend", "{text}" } },
                    }
                }
            }
        }
    }
}

#[component]
fn Reader(book: Book) -> Element {
    let side = SIDE.to_string();
    let slider_max = PAGES / 2;
    rsx! {
        section { class: "reader", "aria-label": "Read {book.title}",
            div { class: "stage",
                ol { class: "pages",
                    for page in 1..=PAGES {
                        li { class: "page", id: "page-{page}",
                            img {
                                src: book.picture(page),
                                alt: page_name(&book, page),
                                width: "{side}",
                                height: "{side}",
                                loading: if page <= 3 { "eager" } else { "lazy" },
                                decoding: "async",
                                draggable: "false",
                            }
                        }
                    }
                }
            }
            div { class: "controls",
                button { r#type: "button", class: "turn-back", "aria-label": "Turn back a page", {arrow("M15 5l-7 7 7 7")} }
                div { class: "place",
                    input { r#type: "range", class: "slider", min: "0", max: "{slider_max}", value: "0", step: "1", "aria-label": "Go to a page" }
                    p { class: "counter", role: "status", "Front cover" }
                }
                button { r#type: "button", class: "turn-next", "aria-label": "Turn the page", {arrow("M9 5l7 7-7 7")} }
                button { r#type: "button", class: "full", "Full screen" }
            }
            div { class: "words",
                for (i , spread) in book.spreads.iter().enumerate() {
                    // The first page of the opening, counting pages from 0.
                    div { class: "verse", "data-first": "{2 * i + 1}",
                        Verse { lines: spread.lines.clone() }
                    }
                }
            }
        }
    }
}

fn arrow(path: &'static str) -> Element {
    rsx! {
        svg { width: "28", height: "28", view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "3", stroke_linecap: "round", stroke_linejoin: "round", "aria-hidden": "true",
            path { d: path }
        }
    }
}

/// The version picker: a link to each edition's own page, so nothing of an
/// older one loads until somebody picks it. `reader/` keeps the links on the
/// page being read. A book with one edition has no picker.
#[component]
fn Versions(book: Book) -> Element {
    if book.entry.editions.len() < 2 {
        return rsx! {};
    }
    rsx! {
        nav { class: "versions", "aria-label": "Versions of this book",
            span { "aria-hidden": "true", "Version" }
            for (i , edition) in book.entry.editions.iter().enumerate() {
                a {
                    href: book.entry.path_of(edition),
                    "aria-label": if i == 0 { "Version {number(edition)}, the newest" } else { "Version {number(edition)}" },
                    "aria-current": if *edition == book.edition { "page" },
                    "{number(edition)}"
                    if i == 0 {
                        small { "newest" }
                    }
                }
            }
        }
    }
}

/// The book as PDFs to keep. An older edition offers none.
#[component]
fn Downloads(book: Book) -> Element {
    if book.downloads.is_empty() {
        return rsx! {};
    }
    rsx! {
        section { class: "downloads",
            h2 { "Download this book" }
            ul {
                for file in &book.downloads {
                    li {
                        a { href: "{file.path}", download: "",
                            "{file.kind.title()}"
                            small { "PDF, {file.size()}" }
                        }
                        p { "{file.kind.help()}" }
                    }
                }
            }
        }
    }
}

/// The page of one edition of a book; `next` is the book after it.
#[component]
pub fn BookPage(book: Book, next: Book) -> Element {
    rsx! {
        main { id: "main", class: "book",
            div { class: "book-head",
                h1 { "{book.title}" }
                p { "{book.about()}" }
                Versions { book: book.clone() }
            }
            Reader { book: book.clone() }
            div { class: "after",
                section { class: "find",
                    h2 { "Ten science words" }
                    p {
                        if let Some(topic) = &book.topic {
                            "This book is about {topic.to_lowercase()}. "
                        }
                        "Can you spot each word in orange?"
                    }
                    ul { class: "word-list",
                        for word in book.words() {
                            li { "{word}" }
                        }
                    }
                }
                Downloads { book: book.clone() }
                a { class: "next-book", href: next.path(),
                    img { src: next.cover(), alt: "", width: "120", height: "120", loading: "lazy" }
                    span { small { "Read next" } "{next.title}" }
                }
            }
        }
    }
}
