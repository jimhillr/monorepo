//! The Admin inbox page, behind the `ui` feature. It draws what it is
//! given and calls nothing: the app reads the counts from its own Worker,
//! for its admin only, and opens the inbox that was picked.

use dioxus::prelude::*;

use crate::{Attention, Inbox};

#[cfg(test)]
mod tests;

/// The page's stylesheet, in the design system's tokens. Linked as a file
/// so an app's Content Security Policy needs no inline styles.
pub const ADMIN_AREA_CSS: Asset = asset!("/assets/admin_area.css");

/// An inbox the product has, and the address of its page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    pub inbox: Inbox,
    pub href: String,
}

/// The Admin inbox of `product`: each inbox it has, in the shared order,
/// with how many wait. `attention` is `None` until the counts are read.
/// `on_open` gets the inbox someone picks, so the app's own router opens it
/// without loading the page again (which would sign them out).
#[component]
pub fn AdminInbox(
    product: String,
    places: Vec<Place>,
    attention: Option<Attention>,
    on_open: EventHandler<Inbox>,
) -> Element {
    let listed: Vec<Place> = Inbox::ALL
        .into_iter()
        .filter_map(|inbox| places.iter().find(|p| p.inbox == inbox).cloned())
        .collect();
    rsx! {
        document::Link { rel: "stylesheet", href: ADMIN_AREA_CSS }
        section { class: "admin-inbox",
            h1 { "Inbox" }
            p { class: "admin-inbox-intro", "What waits for {product}'s admin." }
            ul { class: "admin-inbox-list",
                for place in listed {
                    Row {
                        key: "{place.inbox.name()}",
                        count: attention.as_ref().and_then(|a| a.count(place.inbox)),
                        due: attention.as_ref().and_then(|a| due(a, place.inbox)),
                        place,
                        on_open,
                    }
                }
            }
        }
    }
}

/// When the oldest one in `inbox` is due, if it has a date.
fn due(attention: &Attention, inbox: Inbox) -> Option<String> {
    (inbox == Inbox::Privacy)
        .then(|| attention.oldest_due())
        .flatten()
        .map(|day| format!("Oldest due {day}"))
}

#[component]
fn Row(
    place: Place,
    count: Option<u32>,
    due: Option<String>,
    on_open: EventHandler<Inbox>,
) -> Element {
    let inbox = place.inbox;
    let waits = count.is_some_and(|n| n > 0);
    rsx! {
        li { class: if waits { "admin-inbox-row admin-inbox-waits" } else { "admin-inbox-row" },
            a {
                class: "admin-inbox-link",
                href: "{place.href}",
                onclick: move |event| {
                    // A new tab or window opens the address itself.
                    let keys = event.modifiers();
                    if keys.ctrl() || keys.meta() || keys.shift() {
                        return;
                    }
                    event.prevent_default();
                    on_open.call(inbox);
                },
                span { class: "admin-inbox-name", {inbox.name()} }
                span { class: "admin-inbox-about", {inbox.about()} }
            }
            if let Some(badge) = inbox.badge(count) {
                span { class: "admin-inbox-count", "{badge}" }
            }
            if let Some(due) = due {
                span { class: "admin-inbox-due", "{due}" }
            }
        }
    }
}
