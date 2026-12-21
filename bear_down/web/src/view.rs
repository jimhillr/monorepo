//! Which of the app's own places is showing (decision 0021): the rooting
//! guide, the week's schedule, the watch plan or how it works. Each has an
//! address of its own (`/schedule`, `/watch`, `/how-it-works`), a page the
//! deploy writes with the place prerendered (step 5), so it has a link to
//! share and the browser's Back button goes to the one before. Older
//! `?view=` links still open their place.

use dioxus::prelude::*;

pub use bear_down_core::nav::{ITEMS, Place};

use crate::data::ArchiveWeek;

/// The place an address names: its path (`/schedule`), or on the site's
/// front page an older link's `?view=schedule`, `?view=watch` or
/// `?view=how`; the rooting guide for anything else.
pub fn from_address(path: &str, search: &str) -> Place {
    match Place::from_path(path) {
        Some(Place::Picks) | None => {
            let asked = search
                .trim_start_matches('?')
                .split('&')
                .find_map(|pair| pair.strip_prefix("view="));
            ITEMS
                .into_iter()
                .find(|place| place.view().is_some() && place.view() == asked)
                .unwrap_or(Place::Picks)
        }
        Some(place) => place,
    }
}

/// The address of `place`: its path, with `search`'s other parameters,
/// such as `team=` and `arm=`, kept and an older link's `view=` dropped.
pub fn address(search: &str, place: Place) -> String {
    let params: Vec<&str> = search
        .trim_start_matches('?')
        .split('&')
        .filter(|pair| !pair.is_empty() && !pair.starts_with("view="))
        .collect();
    if params.is_empty() {
        place.path().to_string()
    } else {
        format!("{}?{}", place.path(), params.join("&"))
    }
}

/// The page's path.
fn pathname() -> String {
    web_sys::window()
        .and_then(|window| window.location().pathname().ok())
        .unwrap_or_else(|| "/".to_string())
}

/// The page's query string.
pub fn search() -> String {
    web_sys::window()
        .and_then(|window| window.location().search().ok())
        .unwrap_or_default()
}

/// The place the page opens on. An older `?view=` link is rewritten in
/// the address bar to the place's own address, without a new history entry.
pub fn initial() -> Place {
    let search = search();
    let place = from_address(&pathname(), &search);
    let own = address(&search, place);
    if format!("{}{search}", pathname()) != own
        && let Some(history) = web_sys::window().and_then(|window| window.history().ok())
    {
        let _ = history.replace_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some(&own));
    }
    place
}

/// The link to `place` from where the page is now: its address, with the
/// query's other parameters kept.
pub fn href(place: Place) -> String {
    address(&search(), place)
}

/// Shows `place`, puts it in the address as a new history entry and goes
/// to the top of the page.
pub fn show(mut view: Signal<Place>, place: Place) {
    let Some(window) = web_sys::window() else {
        view.set(place);
        return;
    };
    if *view.peek() != place
        && let Ok(history) = window.history()
    {
        let _ = history.push_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some(&href(place)));
    }
    view.set(place);
    window.scroll_to_with_x_and_y(0.0, 0.0);
}

/// Follows the browser's Back and Forward buttons: shows the place the
/// address names after each move through the history.
pub fn follow_history(mut view: Signal<Place>) {
    use wasm_bindgen::JsCast;
    use wasm_bindgen::closure::Closure;

    let Some(window) = web_sys::window() else {
        return;
    };
    let listener = Closure::<dyn FnMut()>::new(move || view.set(initial()));
    let _ = window.add_event_listener_with_callback("popstate", listener.as_ref().unchecked_ref());
    // The page keeps the listener for as long as it is open.
    listener.forget();
}

/// The site's menu, under the masthead on every page. The app's own places
/// change in place; the standings, injuries and stats pages load.
#[component]
pub fn SiteNav(
    view: Signal<Place>,
    team: String,
    /// A past week being shown; picking a place goes back to this week.
    showing: Signal<Option<ArchiveWeek>>,
) -> Element {
    let current = view();
    rsx! {
        nav { class: "site-nav", aria_label: "Site menu",
            ul {
                for place in ITEMS {
                    li { key: "{place.label()}",
                        if place.in_app() {
                            a {
                                href: "{href(place)}",
                                aria_current: if place == current { "page" },
                                onclick: move |event: MouseEvent| {
                                    event.prevent_default();
                                    showing.set(None);
                                    show(view, place);
                                },
                                "{place.label()}"
                            }
                        } else {
                            a { href: "{place.href(Some(&team))}", "{place.label()}" }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_address_names_the_place() {
        assert_eq!(from_address("/schedule", "?team=KC"), Place::Schedule);
        assert_eq!(from_address("/watch", ""), Place::Watch);
        assert_eq!(from_address("/how-it-works.html", "?arm=b"), Place::How);
        assert_eq!(from_address("/", "?team=KC"), Place::Picks);
        assert_eq!(from_address("/", ""), Place::Picks);
        // The path wins over an older link's view.
        assert_eq!(from_address("/watch", "?view=schedule"), Place::Watch);
    }

    #[test]
    fn older_view_links_still_open_their_place() {
        assert_eq!(from_address("/", "?team=KC&view=schedule"), Place::Schedule);
        assert_eq!(from_address("/", "?view=watch"), Place::Watch);
        assert_eq!(from_address("/index.html", "?view=how&arm=b"), Place::How);
        assert_eq!(from_address("/", "?view=standings"), Place::Picks);
    }

    #[test]
    fn a_place_keeps_the_other_parameters() {
        assert_eq!(address("?team=KC", Place::Schedule), "/schedule?team=KC");
        assert_eq!(address("?view=schedule&arm=b", Place::Picks), "/?arm=b");
        assert_eq!(
            address("?view=schedule&arm=b", Place::Watch),
            "/watch?arm=b"
        );
        assert_eq!(address("", Place::How), "/how-it-works");
        assert_eq!(address("", Place::Picks), "/");
    }
}
