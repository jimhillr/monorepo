//! The plain list a teacher sends home to each family before their child
//! practices (sparkhill decision 0002 item 11): the school notice's
//! `[home]`, word for word, to print or copy.

use super::{Answer, COLUMN, Desk, ROW};
use crate::components::my_learners::{BUTTON, CARD, NOTE, QUIET_BUTTON};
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
        section { class: "send-home", "aria-labelledby": "send-home-title", style: CARD,
            h3 { id: "send-home-title", style: "margin: 0; font-size: 1.05rem;", "The list to send home" }
            p { style: NOTE, "Give it to each family before their child practices. It is the same for every class." }
            div { class: "home-list", style: "border: 1px solid #D4E6EA; border-radius: 8px; padding: 12px;",
                HomeWords { home, titled: true }
            }
            div { style: ROW,
                button { r#type: "button", style: BUTTON, onclick: move |_| desk.on_print.call(()), "Print the list" }
                button { r#type: "button", style: QUIET_BUTTON,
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
        div { style: COLUMN,
            if titled {
                h4 { style: "margin: 0; font-size: 1rem;", "{home.title}" }
            } else {
                p { style: "margin: 0; font-weight: 600;", "{home.title}" }
            }
            Items { title: KEPT, items: home.shares }
            Items { title: SEES, items: home.who_sees }
            p { style: "margin: 0; font-weight: 600;", "{HOW_LONG}" }
            p { style: "margin: 0;", "{home.kept}" }
            Items { title: NEVER, items: home.never }
        }
    }
}

#[component]
fn Items(title: String, items: Vec<String>) -> Element {
    rsx! {
        p { style: "margin: 0; font-weight: 600;", "{title}" }
        ul { style: "margin: 0;",
            for (i, item) in items.into_iter().enumerate() { li { key: "{i}", "{item}" } }
        }
    }
}
