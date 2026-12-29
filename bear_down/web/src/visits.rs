//! Tells Bear Down's own server that a page opened, so it can count how
//! many people use the site and how often (decision 0023,
//! `../../live/src/visits.rs`). It sends one yes or no, whether this starts
//! a visit, and keeps nothing in the browser. The rules are pure and tested
//! natively.
//!
//! It counts everyone without asking first, as design_system decision 0001
//! point 6 allows for a count with no id and no storage, except anyone who
//! said no to measurement under Privacy choices, or whose browser sends Do
//! Not Track or Global Privacy Control.

use design_system_dioxus::{CONSENT_KEY, ConsentPurpose, current_answer};
use wasm_bindgen::prelude::*;

use crate::feedback::CONSENT_HASH;

/// Where a page says it opened, on the page's own origin.
pub const VISIT_PATH: &str = "/api/visit";

/// Away from the page for this long, a fan who comes back starts a new
/// visit: the usual half hour.
const AWAY_MS: f64 = 30.0 * 60.0 * 1000.0;

/// Whether the fan said no to being measured: a saved answer that leaves
/// measurement out. No answer yet is not a no.
fn refused(saved: Option<&str>, now_ms: f64) -> bool {
    current_answer(saved, CONSENT_HASH, now_ms)
        .is_some_and(|granted| !granted.contains(&ConsentPurpose::Measurement))
}

/// Whether a page load starts a visit: it came from outside the site (or
/// from nowhere, such as a typed address), and isn't a reload or the back
/// button, which `navigation` names as the browser does.
fn starts(referrer: &str, origin: &str, navigation: &str) -> bool {
    let from_here = referrer
        .strip_prefix(origin)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'));
    !from_here && !matches!(navigation, "reload" | "back_forward")
}

/// Whether a page shown again starts a visit, given when it was hidden.
fn starts_again(hidden_at_ms: Option<f64>, now_ms: f64) -> bool {
    hidden_at_ms.is_some_and(|hidden| now_ms - hidden >= AWAY_MS)
}

/// What the page sends. The Worker takes this field and no other.
fn body(starts: bool) -> String {
    format!(r#"{{"starts":{starts}}}"#)
}

/// Sends it, unless the fan doesn't want to be counted.
fn send(starts: bool) {
    let saved = crate::local_storage().and_then(|s| s.get_item(CONSENT_KEY).ok().flatten());
    if !signals_no() && !refused(saved.as_deref(), js_sys::Date::now()) {
        crate::quiet::send(VISIT_PATH, body(starts));
    }
}

/// A property of a browser object, or undefined.
fn get(target: &JsValue, name: &str) -> JsValue {
    js_sys::Reflect::get(target, &name.into()).unwrap_or(JsValue::UNDEFINED)
}

/// Whether the browser sends Do Not Track or Global Privacy Control, as the
/// consent banner reads them.
fn signals_no() -> bool {
    let Some(window) = web_sys::window() else {
        return true;
    };
    let navigator = window.navigator();
    get(&navigator, "doNotTrack").as_string().as_deref() == Some("1")
        || get(&window, "doNotTrack").as_string().as_deref() == Some("1")
        || get(&navigator, "globalPrivacyControl").as_bool() == Some(true)
}

/// How the browser got here: `navigate`, `reload`, `back_forward` or
/// `prerender`; empty when it doesn't say.
fn navigation(window: &web_sys::Window) -> String {
    let performance = get(window, "performance");
    get(&performance, "getEntriesByType")
        .dyn_into::<js_sys::Function>()
        .and_then(|entries| entries.call1(&performance, &"navigation".into()))
        .map(|entries| get(&get(&entries, "0"), "type"))
        .ok()
        .and_then(|kind| kind.as_string())
        .unwrap_or_default()
}

/// Counts this page load, and listens for the page's life for a fan who
/// comes back to it. Call it once.
pub fn count() {
    let Some(window) = crate::window() else {
        return;
    };
    let Some(document) = window.document() else {
        return;
    };
    let origin = window.location().origin().unwrap_or_default();
    send(starts(&document.referrer(), &origin, &navigation(&window)));
    let mut hidden_at = None;
    let page = document.clone();
    let seen = Closure::<dyn FnMut()>::new(move || {
        let now = js_sys::Date::now();
        if page.hidden() {
            hidden_at = Some(now);
        } else if starts_again(hidden_at.take(), now) {
            send(true);
        }
    })
    .into_js_value();
    let _ = document.add_event_listener_with_callback("visibilitychange", seen.unchecked_ref());
}

#[cfg(test)]
mod tests {
    use design_system_dioxus::answer_json;

    use super::*;

    const HERE: &str = "https://bear-down.jimhillr.com";
    const NOW: f64 = 1_798_221_600_000.0;

    #[test]
    fn a_visit_starts_from_outside_the_site() {
        for from in [
            "",
            "https://www.google.com/",
            "https://bear-down.jimhillr.com.evil.example/",
        ] {
            assert!(starts(from, HERE, "navigate"), "{from}");
            assert!(!starts(from, HERE, "reload"));
            assert!(!starts(from, HERE, "back_forward"));
        }
        assert!(!starts(
            "https://bear-down.jimhillr.com/standings",
            HERE,
            "navigate"
        ));
        assert!(!starts(HERE, HERE, ""));
    }

    #[test]
    fn half_an_hour_away_starts_another() {
        assert!(!starts_again(None, NOW));
        assert!(!starts_again(Some(NOW - AWAY_MS + 1.0), NOW));
        assert!(starts_again(Some(NOW - AWAY_MS), NOW));
    }

    #[test]
    fn only_a_no_to_measurement_is_a_no() {
        let answer = |granted: &[ConsentPurpose]| answer_json(CONSENT_HASH, NOW - 1.0, granted);
        assert!(!refused(None, NOW));
        assert!(refused(Some(&answer(&[])), NOW));
        assert!(refused(Some(&answer(&[ConsentPurpose::Experiment])), NOW));
        assert!(!refused(Some(&answer(&[ConsentPurpose::Measurement])), NOW));
    }

    #[test]
    fn the_worker_takes_what_the_page_sends() {
        assert_eq!(body(true), r#"{"starts":true}"#);
        let worker = include_str!("../../live/src/visits.rs");
        assert!(worker.contains(&format!("pub const PATH: &str = \"{VISIT_PATH}\"")));
        assert!(worker.contains("pub starts: bool"));
    }
}
