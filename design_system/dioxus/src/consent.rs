//! The visitor's consent answer (design_system decision 0001, point 5), so
//! an app can keep `measurement`, `experiment` and `replay` storage and
//! events behind it.
//!
//! ```ignore
//! use design_system_dioxus::{ConsentPurpose, consent_given};
//!
//! if consent_given(ConsentPurpose::Experiment, CONSENT_HASH) {
//!     // keep the A/B id
//! }
//! ```
//!
//! The answer lives in `localStorage` under [`CONSENT_KEY`] as
//! `{"hash":"…","at":<ms>,"granted":["experiment"]}`: `hash` is
//! `design_system_privacy::Manifest::consent_hash` of the app's manifest when
//! the visitor answered, `at` when they answered (milliseconds since the
//! epoch), and `granted` the purposes they agreed to. An answer counts only
//! while it matches the manifest and hasn't expired (12 months for consent,
//! 6 for a refusal), and Global Privacy Control or Do Not Track counts as
//! Reject. [`ConsentProvider`](crate::ConsentProvider)'s banner and
//! [`PrivacyChoices`](crate::PrivacyChoices) panel write it.

use design_system_i18n::{Message, msg};
use serde::{Deserialize, Serialize};

/// The `localStorage` key that keeps the visitor's answer. It is itself
/// `necessary` storage.
pub const CONSENT_KEY: &str = "jimhillr.consent.v1";

/// How long a "yes" to any purpose lasts: 12 months.
pub const CONSENT_LIFETIME_MS: f64 = 365.0 * DAY_MS;
/// How long a refusal of everything lasts before the banner asks again:
/// 6 months.
pub const REFUSAL_LIFETIME_MS: f64 = 183.0 * DAY_MS;
const DAY_MS: f64 = 24.0 * 60.0 * 60.0 * 1000.0;

/// A purpose that needs the visitor's consent (decision 0001, point 1).
/// `necessary` and `preference` never do, so they aren't here.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum ConsentPurpose {
    /// Counting or timing visits and events.
    Measurement,
    /// Assigning the browser to an A/B arm.
    Experiment,
    /// Product analytics or session recording by a vendor.
    Replay,
}

impl ConsentPurpose {
    /// Every purpose, in the order the banner lists them.
    pub const ALL: [ConsentPurpose; 3] = [
        ConsentPurpose::Measurement,
        ConsentPurpose::Experiment,
        ConsentPurpose::Replay,
    ];

    /// The consent-needing purpose for a manifest purpose, if it is one.
    pub fn from_purpose(purpose: design_system_privacy::Purpose) -> Option<Self> {
        use design_system_privacy::Purpose;
        match purpose {
            Purpose::Measurement => Some(ConsentPurpose::Measurement),
            Purpose::Experiment => Some(ConsentPurpose::Experiment),
            Purpose::Replay => Some(ConsentPurpose::Replay),
            Purpose::Necessary | Purpose::Preference => None,
        }
    }

    /// The manifest purpose it is.
    pub fn purpose(self) -> design_system_privacy::Purpose {
        use design_system_privacy::Purpose;
        match self {
            ConsentPurpose::Measurement => Purpose::Measurement,
            ConsentPurpose::Experiment => Purpose::Experiment,
            ConsentPurpose::Replay => Purpose::Replay,
        }
    }

    /// Its name on a switch.
    pub fn label(self) -> Message {
        match self {
            ConsentPurpose::Measurement => msg::DS_CONSENT_MEASUREMENT,
            ConsentPurpose::Experiment => msg::DS_CONSENT_EXPERIMENT,
            ConsentPurpose::Replay => msg::DS_CONSENT_REPLAY,
        }
    }

    /// What it means, in one short line.
    pub fn summary(self) -> Message {
        match self {
            ConsentPurpose::Measurement => msg::DS_CONSENT_MEASUREMENT_SUMMARY,
            ConsentPurpose::Experiment => msg::DS_CONSENT_EXPERIMENT_SUMMARY,
            ConsentPurpose::Replay => msg::DS_CONSENT_REPLAY_SUMMARY,
        }
    }
}

/// A saved answer, as the banner writes it.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
struct Answer {
    hash: String,
    at: f64,
    #[serde(default)]
    granted: Vec<ConsentPurpose>,
}

/// The purposes a saved answer (the raw [`CONSENT_KEY`] value, if any)
/// grants at `now_ms`, or `None` when there is no current answer for an app
/// whose consent-needing entries hash to `hash`: none saved, unreadable,
/// made for another manifest, from the future, or expired (12 months after
/// a yes to anything, 6 after a refusal of everything). `None` means the
/// banner asks.
pub fn current_answer(saved: Option<&str>, hash: &str, now_ms: f64) -> Option<Vec<ConsentPurpose>> {
    let answer = serde_json::from_str::<Answer>(saved?).ok()?;
    let lifetime = if answer.granted.is_empty() {
        REFUSAL_LIFETIME_MS
    } else {
        CONSENT_LIFETIME_MS
    };
    (answer.hash == hash && answer.at <= now_ms && now_ms - answer.at < lifetime)
        .then_some(answer.granted)
}

/// The [`CONSENT_KEY`] value for an answer granting `granted` at `now_ms`.
pub fn answer_json(hash: &str, now_ms: f64, granted: &[ConsentPurpose]) -> String {
    let mut granted = granted.to_vec();
    granted.sort();
    granted.dedup();
    let answer = Answer {
        hash: hash.to_string(),
        at: now_ms,
        granted,
    };
    serde_json::to_string(&answer).unwrap_or_default()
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
    !privacy_signal
        && current_answer(saved, hash, now_ms).is_some_and(|granted| granted.contains(&purpose))
}

/// Whether this browser has consented to `purpose` for an app whose
/// consent-needing entries hash to `hash`. Off the web it is always false.
/// Inside a [`ConsentProvider`](crate::ConsentProvider), prefer
/// [`use_consent`](crate::use_consent), which also changes when the
/// visitor answers.
pub fn consent_given(purpose: ConsentPurpose, hash: &str) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        consent_allows(
            browser::saved().as_deref(),
            purpose,
            hash,
            js_sys::Date::now(),
            browser::privacy_signal(),
        )
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (purpose, hash);
        false
    }
}

/// The browser side: reading and writing the answer, the privacy signals,
/// and removing withdrawn purposes' storage.
#[cfg(target_arch = "wasm32")]
pub(crate) mod browser {
    use super::CONSENT_KEY;
    use design_system_privacy::Kind;

    fn storage(kind: Kind) -> Option<web_sys::Storage> {
        let window = web_sys::window()?;
        match kind {
            Kind::SessionStorage => window.session_storage().ok().flatten(),
            _ => window.local_storage().ok().flatten(),
        }
    }

    /// The saved answer, if any.
    pub fn saved() -> Option<String> {
        storage(Kind::LocalStorage)?
            .get_item(CONSENT_KEY)
            .ok()
            .flatten()
    }

    /// Saves an answer. With no storage it lasts until the page reloads.
    pub fn save(json: &str) {
        if let Some(storage) = storage(Kind::LocalStorage) {
            let _ = storage.set_item(CONSENT_KEY, json);
        }
    }

    /// Whether Global Privacy Control or Do Not Track is on.
    pub fn privacy_signal() -> bool {
        let Some(window) = web_sys::window() else {
            return false;
        };
        let navigator = window.navigator();
        let get = |target: &wasm_bindgen::JsValue, name: &str| {
            js_sys::Reflect::get(target, &name.into()).unwrap_or(wasm_bindgen::JsValue::UNDEFINED)
        };
        get(&navigator, "doNotTrack").as_string().as_deref() == Some("1")
            || get(&window, "doNotTrack").as_string().as_deref() == Some("1")
            || get(&navigator, "globalPrivacyControl").as_bool() == Some(true)
    }

    /// Removes a stored entry: the key itself and any key under it
    /// (`bear_down.seen` also removes `bear_down.seen.…`), or the cookie of
    /// that name. Scripts and IndexedDB keep nothing we can remove here.
    pub fn remove(kind: Kind, key: &str) {
        match kind {
            Kind::LocalStorage | Kind::SessionStorage => {
                let Some(storage) = storage(kind) else { return };
                let prefix = format!("{key}.");
                let len = storage.length().unwrap_or(0);
                let names: Vec<String> = (0..len)
                    .filter_map(|i| storage.key(i).ok().flatten())
                    .filter(|name| name == key || name.starts_with(&prefix))
                    .collect();
                for name in names {
                    let _ = storage.remove_item(&name);
                }
            }
            Kind::Cookie => {
                if let Some(document) = web_sys::window().and_then(|w| w.document()) {
                    let _ = js_sys::Reflect::set(
                        &document,
                        &"cookie".into(),
                        &format!("{key}=; Max-Age=0; Path=/; SameSite=Lax").into(),
                    );
                }
            }
            Kind::IndexedDb | Kind::Script => {}
        }
    }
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

    #[test]
    fn a_refusal_asks_again_after_six_months() {
        let fresh = saved("h", NOW - REFUSAL_LIFETIME_MS + DAY_MS, "");
        let stale = saved("h", NOW - REFUSAL_LIFETIME_MS, "");
        assert_eq!(current_answer(Some(&fresh), "h", NOW), Some(vec![]));
        assert_eq!(current_answer(Some(&stale), "h", NOW), None);
        // A yes to anything lasts the full 12 months.
        let yes = saved("h", NOW - REFUSAL_LIFETIME_MS, r#""measurement""#);
        assert_eq!(
            current_answer(Some(&yes), "h", NOW),
            Some(vec![ConsentPurpose::Measurement])
        );
    }

    #[test]
    fn the_written_answer_reads_back() {
        let json = answer_json(
            "h",
            NOW,
            &[
                ConsentPurpose::Replay,
                ConsentPurpose::Experiment,
                ConsentPurpose::Replay,
            ],
        );
        assert_eq!(
            json,
            r#"{"hash":"h","at":1766000000000.0,"granted":["experiment","replay"]}"#
        );
        assert!(consent_allows(
            Some(&json),
            ConsentPurpose::Replay,
            "h",
            NOW,
            false
        ));
        assert!(!consent_allows(
            Some(&json),
            ConsentPurpose::Measurement,
            "h",
            NOW,
            false
        ));
        assert_eq!(current_answer(Some(&json), "other", NOW), None);
    }

    #[test]
    fn manifest_purposes_map_to_consent_purposes() {
        use design_system_privacy::Purpose;
        assert_eq!(ConsentPurpose::from_purpose(Purpose::Necessary), None);
        assert_eq!(ConsentPurpose::from_purpose(Purpose::Preference), None);
        assert_eq!(
            ConsentPurpose::from_purpose(Purpose::Replay),
            Some(ConsentPurpose::Replay)
        );
    }
}
