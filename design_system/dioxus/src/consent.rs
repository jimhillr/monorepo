//! Reading the visitor's consent answer (design_system decision 0001,
//! point 5), so an app can keep `measurement`, `experiment` and `replay`
//! storage and events behind it.
//!
//! ```ignore
//! use design_system_dioxus::{ConsentPurpose, consent_given};
//!
//! if consent_given(ConsentPurpose::Experiment, CONSENT_HASH) {
//!     // keep the A/B id
//! }
//! ```
//!
//! This is the read side of the consent component. The answer lives in
//! `localStorage` under [`CONSENT_KEY`] as
//! `{"hash":"…","at":<ms>,"granted":["experiment"]}`: `hash` is
//! `design_system_privacy::Manifest::consent_hash` of the app's manifest when
//! the visitor answered, `at` when they answered (milliseconds since the
//! epoch), and `granted` the purposes they agreed to. An answer counts only
//! while it matches the manifest and hasn't expired (12 months for consent,
//! 6 for a refusal), and Global Privacy Control or Do Not Track counts as
//! Reject. Until the banner that writes the answer ships
//! (`design_system/issues/consent-component.md`) nobody has consented, so
//! every consent-needing purpose reads as refused.

use serde::Deserialize;

/// The `localStorage` key that keeps the visitor's answer. It is itself
/// `necessary` storage.
pub const CONSENT_KEY: &str = "jimhillr.consent.v1";

/// How long a "yes" to any purpose lasts: 12 months. (A refusal lasts 6,
/// but a refusal allows nothing, so only the banner needs that.)
pub const CONSENT_LIFETIME_MS: f64 = 365.0 * DAY_MS;
const DAY_MS: f64 = 24.0 * 60.0 * 60.0 * 1000.0;

/// A purpose that needs the visitor's consent (decision 0001, point 1).
/// `necessary` and `preference` never do, so they aren't here.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ConsentPurpose {
    /// Counting or timing visits and events.
    Measurement,
    /// Assigning the browser to an A/B arm.
    Experiment,
    /// Product analytics or session recording by a vendor.
    Replay,
}

/// A saved answer, as the banner writes it.
#[derive(Clone, Debug, Deserialize, PartialEq)]
struct Answer {
    hash: String,
    at: f64,
    #[serde(default)]
    granted: Vec<ConsentPurpose>,
}

/// Whether the saved answer `saved` (the raw [`CONSENT_KEY`] value, if any)
/// allows `purpose` at `now_ms` for an app whose consent-needing entries
/// hash to `hash`. `privacy_signal` is Global Privacy Control or Do Not
/// Track, which counts as Reject. Anything unreadable is no consent.
pub fn consent_allows(
    saved: Option<&str>,
    purpose: ConsentPurpose,
    hash: &str,
    now_ms: f64,
    privacy_signal: bool,
) -> bool {
    if privacy_signal {
        return false;
    }
    let Some(answer) = saved.and_then(|text| serde_json::from_str::<Answer>(text).ok()) else {
        return false;
    };
    answer.hash == hash
        && answer.at <= now_ms
        && now_ms - answer.at < CONSENT_LIFETIME_MS
        && answer.granted.contains(&purpose)
}

/// Whether this browser has consented to `purpose` for an app whose
/// consent-needing entries hash to `hash`. Off the web it is always false.
pub fn consent_given(purpose: ConsentPurpose, hash: &str) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        let Some(window) = web_sys::window() else {
            return false;
        };
        let saved = window
            .local_storage()
            .ok()
            .flatten()
            .and_then(|storage| storage.get_item(CONSENT_KEY).ok().flatten());
        consent_allows(
            saved.as_deref(),
            purpose,
            hash,
            js_sys::Date::now(),
            privacy_signal(&window),
        )
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (purpose, hash);
        false
    }
}

/// Whether Global Privacy Control or Do Not Track is on.
#[cfg(target_arch = "wasm32")]
fn privacy_signal(window: &web_sys::Window) -> bool {
    let navigator = window.navigator();
    let get = |target: &wasm_bindgen::JsValue, name: &str| {
        js_sys::Reflect::get(target, &name.into()).unwrap_or(wasm_bindgen::JsValue::UNDEFINED)
    };
    get(&navigator, "doNotTrack").as_string().as_deref() == Some("1")
        || get(window, "doNotTrack").as_string().as_deref() == Some("1")
        || get(&navigator, "globalPrivacyControl").as_bool() == Some(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: f64 = 1_766_000_000_000.0;

    fn saved(hash: &str, at: f64, granted: &str) -> String {
        format!(r#"{{"hash":"{hash}","at":{at},"granted":[{granted}]}}"#)
    }

    #[test]
    fn no_answer_is_no_consent() {
        assert!(!consent_allows(
            None,
            ConsentPurpose::Experiment,
            "h",
            NOW,
            false
        ));
        assert!(!consent_allows(
            Some("not json"),
            ConsentPurpose::Experiment,
            "h",
            NOW,
            false
        ));
    }

    #[test]
    fn a_current_yes_allows_only_its_purposes() {
        let answer = saved("h", NOW - DAY_MS, r#""experiment""#);
        assert!(consent_allows(
            Some(&answer),
            ConsentPurpose::Experiment,
            "h",
            NOW,
            false
        ));
        assert!(!consent_allows(
            Some(&answer),
            ConsentPurpose::Measurement,
            "h",
            NOW,
            false
        ));
    }

    #[test]
    fn a_privacy_signal_counts_as_reject() {
        let answer = saved("h", NOW, r#""experiment","measurement""#);
        assert!(!consent_allows(
            Some(&answer),
            ConsentPurpose::Experiment,
            "h",
            NOW,
            true
        ));
    }

    #[test]
    fn a_changed_manifest_asks_again() {
        let answer = saved("old", NOW, r#""experiment""#);
        assert!(!consent_allows(
            Some(&answer),
            ConsentPurpose::Experiment,
            "new",
            NOW,
            false
        ));
    }

    #[test]
    fn consent_lasts_twelve_months() {
        let fresh = saved("h", NOW - CONSENT_LIFETIME_MS + DAY_MS, r#""replay""#);
        let stale = saved("h", NOW - CONSENT_LIFETIME_MS, r#""replay""#);
        assert!(consent_allows(
            Some(&fresh),
            ConsentPurpose::Replay,
            "h",
            NOW,
            false
        ));
        assert!(!consent_allows(
            Some(&stale),
            ConsentPurpose::Replay,
            "h",
            NOW,
            false
        ));
    }

    #[test]
    fn an_answer_from_the_future_does_not_count() {
        let answer = saved("h", NOW + DAY_MS, r#""experiment""#);
        assert!(!consent_allows(
            Some(&answer),
            ConsentPurpose::Experiment,
            "h",
            NOW,
            false
        ));
    }

    #[test]
    fn a_refusal_allows_nothing() {
        let answer = saved("h", NOW, "");
        for purpose in [
            ConsentPurpose::Measurement,
            ConsentPurpose::Experiment,
            ConsentPurpose::Replay,
        ] {
            assert!(!consent_allows(Some(&answer), purpose, "h", NOW, false));
        }
    }

    #[test]
    fn off_the_web_nothing_is_consented() {
        assert!(!consent_given(ConsentPurpose::Experiment, "h"));
    }
}
