//! Which of the app's own places is showing (decision 0021): the rooting
//! guide, the week's schedule, the watch plan or how it works. Each has an
//! address of its own (`/schedule`, `/watch`, `/how-it-works`), a page the
//! deploy writes with the place prerendered (step 5), so it has a link to
//! share and the browser's Back button goes to the one before. The rooting
//! guide of a team other than the Bears is at `/teams/<team>`, a page the
//! deploy writes with that team's guide. Older `?view=` and `/?team=`
//! links still open their place and team. The picked week (`?week=2026-17`,
//! BEAR-025) is in the address of every place, and stays when the fan goes
//! from one to another.

use dioxus::prelude::*;

pub use bear_down_core::nav::{ITEMS, Place, team_path};

use crate::data::ArchiveWeek;
use crate::teams;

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

/// The week an address names (`?week=2026-11`, BEAR-025), the same at every
/// place. `None` for this week: no week, or one that isn't a week.
pub fn week_from_address(search: &str) -> Option<ArchiveWeek> {
    search
        .trim_start_matches('?')
        .split('&')
        .find_map(|pair| pair.strip_prefix("week="))
        .and_then(ArchiveWeek::from_value)
}

/// The address of `place` for `team`'s fan (`None` names no team), showing
/// the picked `week` if there is one: its path, with `search`'s other
/// parameters, such as `arm=`, kept and an older link's `view=` dropped.
/// Another team's rooting guide is at a path of its own; the other places
/// name the team as `?team=`.
pub fn address(
    search: &str,
    place: Place,
    team: Option<&str>,
    week: Option<ArchiveWeek>,
) -> String {
    let own_path = team
        .filter(|_| place == Place::Picks)
        .map(team_path)
        .filter(|path| path != place.path());
    let mut params: Vec<String> = search
        .trim_start_matches('?')
        .split('&')
        .filter(|pair| {
            !pair.is_empty()
                && !["team=", "view=", "week="]
                    .iter()
                    .any(|own| pair.starts_with(own))
        })
        .map(str::to_string)
        .collect();
    if own_path.is_none() {
        params.extend(team.map(|team| format!("team={team}")));
    }
    params.extend(week.map(|week| format!("week={}", week.value())));
    let path = own_path.unwrap_or_else(|| place.path().to_string());
    if params.is_empty() {
        path
    } else {
        format!("{path}?{}", params.join("&"))
    }
}

/// The page's path.
pub fn pathname() -> String {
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

/// The team the page's address names, if any.
fn team_named() -> Option<&'static str> {
    teams::from_address(&pathname(), &search())
}

/// The place the page opens on. An older `?view=` or `/?team=` link, or a
/// `?week=` that names no week, is rewritten in the address bar to the place's own
/// address, without a new history entry.
pub fn initial() -> Place {
    let search = search();
    let place = from_address(&pathname(), &search);
    let week = week_from_address(&search);
    let own = address(&search, place, team_named(), week);
    if format!("{}{search}", pathname()) != own
        && let Some(history) = web_sys::window().and_then(|window| window.history().ok())
    {
        let _ = history.replace_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some(&own));
    }
    place
}

/// The picked week the page opens on, or `None` for this week's guide.
pub fn initial_week() -> Option<ArchiveWeek> {
    week_from_address(&search())
}

/// The link to `place` from where the page is now: its address, with the
/// picked week and the query's other parameters kept.
pub fn href(place: Place) -> String {
    let search = search();
    address(&search, place, team_named(), week_from_address(&search))
}

/// The link to a page outside the app, such as the standings, which keeps
/// the picked `week` for the way back (`cli/src/fan_team.js`).
pub fn page_href(place: Place, team: &str, week: Option<ArchiveWeek>) -> String {
    let href = place.href(Some(team));
    let Some(week) = week.map(ArchiveWeek::value) else {
        return href;
    };
    let (path, section) = href
        .split_once('#')
        .map_or((href.as_str(), String::new()), |(path, section)| {
            (path, format!("#{section}"))
        });
    let joiner = if path.contains('?') { '&' } else { '?' };
    format!("{path}{joiner}week={week}{section}")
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

/// Shows `week`, or the one being played for `None`, at the place the page
/// is on, puts it in the address as a new history entry, so it can be
/// shared and Back returns, and goes to the top of the page.
pub fn show_week(mut showing: Signal<Option<ArchiveWeek>>, week: Option<ArchiveWeek>) {
    if let Some(window) = crate::window() {
        go_to(
            &window,
            &address(
                &search(),
                from_address(&pathname(), &search()),
                team_named(),
                week,
            ),
        );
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
/// picked week and the team the address names after each move through the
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
    /// The picked week, which every place keeps.
    week: Option<ArchiveWeek>,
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
                                    show(view, place);
                                },
                                "{place.label()}"
                            }
                        } else {
                            a { href: "{page_href(place, &team, week)}", "{place.label()}" }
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
        assert_eq!(from_address("/teams/KC", "?arm=b"), Place::Picks);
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
        let to = |search, place| address(search, place, teams::from_query(search), None);
        assert_eq!(to("?team=KC", Place::Schedule), "/schedule?team=KC");
        assert_eq!(to("?view=schedule&arm=b", Place::Picks), "/?arm=b");
        assert_eq!(to("?view=schedule&arm=b", Place::Watch), "/watch?arm=b");
        assert_eq!(to("", Place::How), "/how-it-works");
        assert_eq!(to("", Place::Picks), "/");
        assert_eq!(to("?team=KC&arm=b", Place::Picks), "/teams/KC?arm=b");
        assert_eq!(to("?team=KC&arm=b", Place::Watch), "/watch?arm=b&team=KC");
        // The Bears' guide is the front page, named only over a star.
        assert_eq!(to("?team=CHI", Place::Picks), "/?team=CHI");
    }

    #[test]
    fn the_picked_week_is_in_every_places_address_and_opens_from_it() {
        let week = |week| ArchiveWeek { season: 2026, week };
        let picks = |search, week| address(search, Place::Picks, teams::from_query(search), week);
        assert_eq!(picks("", Some(week(7))), "/?week=2026-07");
        assert_eq!(
            picks("?team=KC&week=2026-07", Some(week(11))),
            "/teams/KC?week=2026-11"
        );
        assert_eq!(picks("?team=KC&week=2026-07", None), "/teams/KC");

        assert_eq!(
            address("?team=KC", Place::Schedule, Some("KC"), Some(week(17))),
            "/schedule?team=KC&week=2026-17"
        );

        let opens = week_from_address;
        assert_eq!(opens("?team=KC&week=2026-11"), Some(week(11)));
        assert_eq!(opens("?week=2026-7"), Some(week(7)));
        for search in ["", "?week=", "?week=11", "?week=2026-0", "?week=soon"] {
            assert_eq!(opens(search), None, "{search}");
        }
        assert_eq!(opens("?view=watch&week=2026-11"), Some(week(11)));
    }

    #[test]
    fn a_page_outside_the_app_keeps_the_week_for_the_way_back() {
        let week = Some(ArchiveWeek {
            season: 2026,
            week: 17,
        });
        let to = |place, team| page_href(place, team, week);
        assert_eq!(
            to(Place::Standings, "DET"),
            "/standings?team=DET&week=2026-17"
        );
        assert_eq!(
            to(Place::Injuries, "DET"),
            "/injuries?team=DET&week=2026-17#det"
        );
        assert_eq!(to(Place::Stats, "DET"), "/stats/DET?week=2026-17");
        assert_eq!(
            page_href(Place::Stats, "DET", None),
            Place::Stats.href(Some("DET"))
        );
    }
}
