//! Which of the app's own places is showing (decision 0021): the rooting
//! guide, the week's schedule, the watch plan or how it works. The place
//! is in the address as `?view=`, so each has a link to share, and the
//! browser's Back button goes to the one before.

use dioxus::prelude::*;

pub use bear_down_core::nav::{ITEMS, Place};

use crate::data::ArchiveWeek;

/// The place the address asks for: `?view=schedule`, `?view=watch` or
/// `?view=how`, and the rooting guide for anything else.
pub fn from_query(search: &str) -> Place {
    let asked = search
        .trim_start_matches('?')
        .split('&')
        .find_map(|pair| pair.strip_prefix("view="));
    ITEMS
        .into_iter()
        .find(|place| place.view().is_some() && place.view() == asked)
        .unwrap_or(Place::Picks)
}

/// `search` with its `view=` set for `place` (none for the rooting guide),
/// keeping every other parameter, such as `team=` and `arm=`.
pub fn with_view(search: &str, place: Place) -> String {
    let mut params: Vec<String> = search
        .trim_start_matches('?')
        .split('&')
        .filter(|pair| !pair.is_empty() && !pair.starts_with("view="))
        .map(str::to_string)
        .collect();
    if let Some(view) = place.view() {
        params.push(format!("view={view}"));
    }
    if params.is_empty() {
        String::new()
    } else {
        format!("?{}", params.join("&"))
    }
}

/// The page's query string.
pub fn search() -> String {
    web_sys::window()
        .and_then(|window| window.location().search().ok())
        .unwrap_or_default()
}

/// The place the page opens on.
pub fn initial() -> Place {
    from_query(&search())
}

/// The link to `place` from where the page is now: the path with the
/// query's other parameters kept.
pub fn href(place: Place) -> String {
    let path = web_sys::window()
        .and_then(|window| window.location().pathname().ok())
        .unwrap_or_else(|| "/".to_string());
    format!("{path}{}", with_view(&search(), place))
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
        assert_eq!(from_query("?team=KC&view=schedule"), Place::Schedule);
        assert_eq!(from_query("?view=watch"), Place::Watch);
        assert_eq!(from_query("?view=how&arm=b"), Place::How);
        assert_eq!(from_query("?team=KC"), Place::Picks);
        assert_eq!(from_query("?view=standings"), Place::Picks);
        assert_eq!(from_query(""), Place::Picks);
    }

    #[test]
    fn a_place_keeps_the_other_parameters() {
        assert_eq!(
            with_view("?team=KC", Place::Schedule),
            "?team=KC&view=schedule"
        );
        assert_eq!(with_view("?view=schedule&arm=b", Place::Picks), "?arm=b");
        assert_eq!(
            with_view("?view=schedule&arm=b", Place::Watch),
            "?arm=b&view=watch"
        );
        assert_eq!(with_view("", Place::Picks), "");
    }
}
