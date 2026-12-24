//! The plain list a teacher sends home to each family before their child
//! practices (sparkhill decision 0002 item 11): the school notice's
//! `[home]`, word for word, to print or copy.

use super::{Answer, Desk};
use crate::schools::wire::Home;
use crate::schools::{HOW_LONG, KEPT, NEVER, SEES, home_text};
use dioxus::prelude::*;

/// Where Copy's answer shows.
const PLACE: &str = "home-list";

/// The list with **Print** and **Copy the words**.
#[component]
pub fn HomeList(home: Home, desk: Desk) -> Element {
    let text = home_text(&home);
    rsx! {
        section { class: "send-home eel-card", "aria-labelledby": "send-home-title",
            h3 { id: "send-home-title", class: "eel-heading eel-heading-2", "The list to send home" }
            p { class: "eel-note", "Give it to each family before their child practices. It is the same for every class." }
            div { class: "home-list",
                HomeWords { home, titled: true }
            }
            div { class: "eel-row eel-row-center",
                button { r#type: "button", class: "eel-button", onclick: move |_| desk.on_print.call(()), "Print the list" }
                button { r#type: "button", class: "eel-button-quiet",
                    onclick: move |_| desk.on_copy.call((PLACE.to_owned(), text.clone())),
                    "Copy the words"
                }
            }
            Answer { at: PLACE, said: desk.said.clone() }
        }
    }
}

/// The list's own words, as a family reads them. `titled` makes its title a
/// heading; inside a form it is only bold.
#[component]
pub fn HomeWords(home: Home, #[props(default)] titled: bool) -> Element {
    rsx! {
        div { class: "eel-stack",
            if titled {
                h4 { class: "eel-heading eel-heading-3", "{home.title}" }
            } else {
                p { class: "eel-strong", "{home.title}" }
            }
            Items { title: KEPT, items: home.shares }
            Items { title: SEES, items: home.who_sees }
            p { class: "eel-strong", "{HOW_LONG}" }
            p { class: "eel-plain", "{home.kept}" }
            Items { title: NEVER, items: home.never }
        }
    }
}

#[component]
fn Items(title: String, items: Vec<String>) -> Element {
    rsx! {
        p { class: "eel-strong", "{title}" }
        ul { class: "eel-plain",
            for (i, item) in items.into_iter().enumerate() { li { key: "{i}", "{item}" } }
        }
    }
}
