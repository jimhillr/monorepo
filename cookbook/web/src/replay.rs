//! Session replay, only for visitors who agree to it (design_system decision
//! 0001, points 5 and 9). `docs/privacy.toml` says what PostHog keeps and is
//! sent; the design system's banner asks, and until the visitor accepts,
//! nothing here loads. `public/posthog.js` holds PostHog's settings and the
//! guards that need no app: the production host, privacy signals and our own
//! test traffic.

use design_system_dioxus::{ConsentPurpose, ConsentScript, Purpose, use_consent};
use dioxus::prelude::*;

/// What the site keeps and sends: the text the consent banner, the Privacy
/// choices and the `/privacy` page are built from.
pub const PRIVACY_MANIFEST: &str = include_str!("../../docs/privacy.toml");

/// The Privacy page, linked from the banner and every page's footer.
pub const PRIVACY_HREF: &str = "/privacy";

/// PostHog's loader, served from 'self'.
const LOADER: &str = "/posthog.js";

/// The window event that tells a running loader to read the visitor's
/// answer again, and stop when it is no longer yes.
#[cfg(any(target_arch = "wasm32", test))]
const ANSWERED_EVENT: &str = "cookbook:consent";

/// Whether this page load may run a third party's script: not one that holds
/// or is about to hold a sign-in token (standards decision 0044, item 4),
/// which is Auth0's callback (`code` and `state`, or `error`), the curators'
/// pages, and any page of someone who signed in here before (`remembered`),
/// whom the app may sign back in without a press. Read once, before the router drops the query, and true
/// or false until the next page load, because tokens live in memory for as
/// long.
#[cfg_attr(not(any(target_arch = "wasm32", test)), allow(dead_code))]
pub fn page_load_allows_replay(path: &str, query: &str, remembered: bool) -> bool {
    let curators = path == "/curators" || path.starts_with("/curators/");
    !crate::auth::is_answer(query) && !curators && !remembered
}

/// Loads PostHog once the visitor agrees to replay, unless this page load
/// may not run it, and stops it when they take that back.
#[component]
pub fn Replay(page_load_allows: bool) -> Element {
    let agreed = use_consent(Purpose::Replay);
    use_effect(use_reactive!(|agreed| {
        if !agreed {
            tell_the_loader();
        }
    }));
    rsx! {
        if page_load_allows {
            ConsentScript { purpose: ConsentPurpose::Replay, src: LOADER }
        }
    }
}

/// Sends [`ANSWERED_EVENT`]. With no loader on the page nothing hears it.
fn tell_the_loader() {
    #[cfg(target_arch = "wasm32")]
    if let (Some(window), Ok(event)) = (web_sys::window(), web_sys::Event::new(ANSWERED_EVENT)) {
        let _ = window.dispatch_event(&event);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use design_system_dioxus::CONSENT_KEY;
    use design_system_privacy::{Kind, Manifest, Purpose};

    const POSTHOG_JS: &str = include_str!("../public/posthog.js");

    /// The fingerprint of the manifest's entries that ask first. The browser
    /// tests answer the banner with it (`tests/consent.ts`), so change it
    /// here when those entries change. Every visitor is then asked again.
    const CONSENT_HASH: &str = "eb0cbceb2c28b73c";

    fn manifest() -> Manifest {
        Manifest::parse(PRIVACY_MANIFEST).unwrap_or_else(|error| panic!("privacy.toml: {error}"))
    }

    #[test]
    fn the_browser_tests_answer_for_this_manifest() {
        assert_eq!(manifest().consent_hash(), CONSENT_HASH);
    }

    #[test]
    fn everything_posthog_keeps_or_is_sent_asks_first() {
        let manifest = manifest();
        let stored: Vec<_> = manifest
            .stored
            .iter()
            .filter(|entry| entry.set_by == "PostHog")
            .collect();
        assert!(!stored.is_empty());
        for entry in stored {
            assert!(entry.asks_first(), "{}", entry.key);
            assert_eq!(entry.purpose, Purpose::Replay, "{}", entry.key);
        }
        let sent: Vec<_> = manifest
            .sent
            .iter()
            .filter(|entry| entry.to.contains("PostHog"))
            .collect();
        assert_eq!(sent.len(), 1);
        assert!(sent.iter().all(|entry| entry.asks_first()));
    }

    #[test]
    fn the_manifest_names_the_keys_of_the_loaders_project() {
        let project = POSTHOG_JS
            .split("var PROJECT = \"")
            .nth(1)
            .and_then(|rest| rest.split('"').next())
            .unwrap_or_else(|| panic!("the project token"));
        let prefix = format!("ph_{project}_");
        let manifest = manifest();
        let keys: Vec<_> = manifest
            .stored
            .iter()
            .filter(|entry| entry.set_by == "PostHog" && entry.kind != Kind::Script)
            .collect();
        assert!(!keys.is_empty());
        for entry in keys {
            assert!(entry.key.starts_with(&prefix), "{}", entry.key);
        }
    }

    #[test]
    fn the_loader_reads_the_answer_the_banner_writes() {
        assert!(POSTHOG_JS.contains(&format!("ANSWER_NAME = \"{CONSENT_KEY}\"")));
        assert!(POSTHOG_JS.contains(&format!("ANSWERED_EVENT = \"{ANSWERED_EVENT}\"")));
    }

    #[test]
    fn a_page_load_with_a_sign_in_token_never_runs_replay() {
        for (path, query) in [
            ("/", "?code=made-up&state=made-up"),
            ("/", "?error=access_denied&state=made-up"),
            ("/", "?utm_source=book&code=made-up"),
            ("/curators", ""),
            ("/curators/", ""),
        ] {
            assert!(
                !page_load_allows_replay(path, query, false),
                "{path}{query}"
            );
        }
        for (path, query) in [
            ("/", ""),
            ("/recipe/1", ""),
            ("/", "?utm_source=book"),
            ("/", "?q=code"),
            ("/curatorship", ""),
        ] {
            assert!(page_load_allows_replay(path, query, false), "{path}{query}");
            // Signed in here before: the app may hold a token any moment.
            assert!(!page_load_allows_replay(path, query, true), "{path}{query}");
        }
    }

    #[test]
    fn nothing_loads_before_an_answer() {
        #[component]
        fn Page() -> Element {
            rsx! {
                design_system_dioxus::ConsentProvider { manifest: PRIVACY_MANIFEST,
                    p { "agreed: {use_replay()}" }
                }
            }
        }
        fn use_replay() -> bool {
            use_consent(Purpose::Replay)
        }
        let mut dom = VirtualDom::new(Page);
        dom.rebuild_in_place();
        assert!(dioxus_ssr::render(&dom).contains("agreed: false"));
    }
}
