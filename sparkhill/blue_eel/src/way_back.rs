//! The way back from Practice settings and the Practice lab: the practice
//! page last open in this tab, kept in `sessionStorage` so it outlives a
//! full page load. A tap on the prerendered page's own link, before the
//! app has started, is one: `public/assets/first-paint.js` keeps that page
//! under the same key, since the app never ran on it. Only a page's path
//! is kept, never its query or anything about a learner.

use crate::Route;

/// `sessionStorage` key for the practice page last open in this tab, one
/// of `/`, `/letter`, `/word` and `/capital`.
const KEY: &str = "blueeel.last_practice";

/// Whether `route` is a page to go back to: a practice page or Home.
#[must_use]
pub fn is_practice(route: &Route) -> bool {
    matches!(
        route,
        Route::Home {} | Route::Letter {} | Route::Word {} | Route::Capital {}
    )
}

/// The call that keeps `route` as this tab's way back.
#[must_use]
pub fn keep_js(route: &Route) -> String {
    crate::device::tab_set(KEY, &route.to_string())
}

/// The call that reads this tab's way back, or "".
#[must_use]
pub fn load_js() -> String {
    crate::device::tab_get(KEY)
}

/// What [`load_js`] answered, as a page to go back to; nothing for
/// anything that isn't one.
#[must_use]
pub fn read(kept: &str) -> Option<Route> {
    if kept.is_empty() {
        return None;
    }
    kept.parse().ok().filter(is_practice)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_practice_page_is_a_way_back() {
        for route in [
            Route::Home {},
            Route::Letter {},
            Route::Word {},
            Route::Capital {},
        ] {
            assert_eq!(read(&route.to_string()), Some(route));
        }
        for other in ["", "/settings", "/nope", "https://example.com/letter"] {
            assert_eq!(read(other), None, "{other}");
        }
    }

    /// The prerendered page keeps the same pages under the same key.
    #[test]
    fn the_first_paint_script_keeps_the_same_pages() {
        let script = include_str!("../public/assets/first-paint.js");
        assert!(script.contains(&format!("sessionStorage.setItem(\"{KEY}\"")));
        let kept = ["/", "/letter", "/word", "/capital"];
        assert!(script.contains(&format!("{kept:?}")), "{script}");
        assert!(kept.iter().all(|path| read(path).is_some()));
    }
}
