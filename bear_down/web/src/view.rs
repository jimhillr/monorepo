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

/// The past week an address names on the rooting guide (`?week=2026-11`,
/// BEAR-014). `None` for this week: no week, one that isn't a week, or
/// another place, which has no past weeks.
pub fn week_from_address(path: &str, search: &str) -> Option<ArchiveWeek> {
    if from_address(path, search) != Place::Picks {
        return None;
    }
    search
        .trim_start_matches('?')
        .split('&')
        .find_map(|pair| pair.strip_prefix("week="))
        .and_then(ArchiveWeek::from_value)
}

/// The address of `place`, showing the past `week` if there is one: its
/// path, with `search`'s other parameters, such as `team=` and `arm=`, kept
/// and an older link's `view=` dropped.
pub fn address(search: &str, place: Place, week: Option<ArchiveWeek>) -> String {
    let mut params: Vec<String> = search
        .trim_start_matches('?')
        .split('&')
        .filter(|pair| !pair.is_empty() && !pair.starts_with("view=") && !pair.starts_with("week="))
        .map(str::to_string)
        .collect();
    params.extend(week.map(|week| format!("week={}", week.value())));
    if params.is_empty() {
        place.path().to_string()
    } else {
        format!("{}?{}", place.path(), params.join("&"))
    }
}

/// The page's path.
fn pathname() -> String {
    crate::window()
        .and_then(|window| window.location().pathname().ok())
        .unwrap_or_else(|| "/".to_string())
}

/// The page's query string.
pub fn search() -> String {
    crate::window()
        .and_then(|window| window.location().search().ok())
        .unwrap_or_default()
}

/// The place the page opens on. An older `?view=` link, or a `?week=` that
/// names no week, is rewritten in the address bar to the place's own
/// address, without a new history entry.
pub fn initial() -> Place {
    let search = search();
    let place = from_address(&pathname(), &search);
    let own = address(&search, place, week_from_address(&pathname(), &search));
    if format!("{}{search}", pathname()) != own
        && let Some(history) = web_sys::window().and_then(|window| window.history().ok())
    {
        let _ = history.replace_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some(&own));
    }
    place
}

/// The past week the page opens on, or `None` for this week's guide.
pub fn initial_week() -> Option<ArchiveWeek> {
    week_from_address(&pathname(), &search())
}

/// The link to `place` from where the page is now: its address, with the
/// query's other parameters kept but a past week, which a place in the menu
/// always leaves.
pub fn href(place: Place) -> String {
    address(&search(), place, None)
}

/// Puts `address` in the address bar as a new history entry, unless the
/// page is there already.
fn go_to(window: &web_sys::Window, address: &str) {
    if format!("{}{}", pathname(), search()) != address
        && let Ok(history) = window.history()
    {
        let _ = history.push_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some(address));
    }
}

/// Shows `place`, puts it in the address as a new history entry and goes
/// to the top of the page.
pub fn show(mut view: Signal<Place>, place: Place) {
    let Some(window) = crate::window() else {
        view.set(place);
        return;
    };
    go_to(&window, &href(place));
    view.set(place);
    window.scroll_to_with_x_and_y(0.0, 0.0);
}

/// Shows the past `week`, or this week's guide for `None`, puts it in the
/// address as a new history entry, so it can be shared and Back returns
/// (BEAR-014), and goes to the top of the page.
pub fn show_week(mut showing: Signal<Option<ArchiveWeek>>, week: Option<ArchiveWeek>) {
    if let Some(window) = crate::window() {
        go_to(&window, &address(&search(), Place::Picks, week));
        window.scroll_to_with_x_and_y(0.0, 0.0);
    }
    showing.set(week);
}

/// Sets `signal` only when `value` is new, so nothing it feeds loads again.
fn set_if_new<T: PartialEq + 'static>(mut signal: Signal<T>, value: T) {
    if *signal.peek() != value {
        signal.set(value);
    }
}

/// Follows the browser's Back and Forward buttons: shows the place, the
/// past week and the team the address names after each move through the
/// history.
pub fn follow_history(
    view: Signal<Place>,
    showing: Signal<Option<ArchiveWeek>>,
    team: Signal<String>,
) {
    use wasm_bindgen::JsCast;
    use wasm_bindgen::closure::Closure;

    let Some(window) = web_sys::window() else {
        return;
    };
    let listener = Closure::<dyn FnMut()>::new(move || {
        set_if_new(view, initial());
        set_if_new(showing, initial_week());
        set_if_new(team, crate::initial_team());
    });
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
        let to = |search, place| address(search, place, None);
        assert_eq!(to("?team=KC", Place::Schedule), "/schedule?team=KC");
        assert_eq!(to("?view=schedule&arm=b", Place::Picks), "/?arm=b");
        assert_eq!(to("?view=schedule&arm=b", Place::Watch), "/watch?arm=b");
        assert_eq!(to("", Place::How), "/how-it-works");
        assert_eq!(to("", Place::Picks), "/");
        // A place in the menu leaves a past week.
        assert_eq!(to("?week=2026-11&team=KC", Place::Picks), "/?team=KC");
    }

    #[test]
    fn a_past_week_is_in_the_address_and_opens_from_it() {
        let week = |week| ArchiveWeek { season: 2026, week };
        let picks = |search, week| address(search, Place::Picks, week);
        assert_eq!(picks("", Some(week(7))), "/?week=2026-07");
        assert_eq!(
            picks("?team=KC&week=2026-07", Some(week(11))),
            "/?team=KC&week=2026-11"
        );
        assert_eq!(picks("?team=KC&week=2026-07", None), "/?team=KC");

        let opens = |search| week_from_address("/", search);
        assert_eq!(opens("?team=KC&week=2026-11"), Some(week(11)));
        assert_eq!(opens("?week=2026-7"), Some(week(7)));
        for search in ["", "?week=", "?week=11", "?week=2026-0", "?week=soon"] {
            assert_eq!(opens(search), None, "{search}");
        }
        // Only the rooting guide has past weeks.
        assert_eq!(week_from_address("/schedule", "?week=2026-11"), None);
        assert_eq!(opens("?view=watch&week=2026-11"), None);
    }
}
