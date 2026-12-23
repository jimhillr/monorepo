//! The consent banner and the "Privacy choices" panel (design_system
//! decision 0001, point 5).
//!
//! ```ignore
//! use design_system_dioxus::{ConsentProvider, PrivacyChoices, Purpose, use_consent};
//!
//! rsx! {
//!     ConsentProvider { manifest: include_str!("../../docs/privacy.toml"), policy_href: "/privacy",
//!         Page {}
//!         SiteFooter { app: "Bear Down", links, PrivacyChoices {} }
//!     }
//! }
//!
//! // Anywhere inside:
//! if use_consent(Purpose::Experiment) { /* keep the A/B id */ }
//! ```
//!
//! The provider reads the app's `docs/privacy.toml`. When no entry needs
//! consent it shows nothing, and [`use_consent`] is true for `necessary`
//! and `preference` only. Otherwise, unless Global Privacy Control or Do
//! Not Track is on (which counts as Reject) or a current answer is saved,
//! it shows a banner above its children with **Accept**, **Reject** and
//! **Choose**, equally prominent, nothing pre-ticked. The page works the
//! same before and after an answer. Refusing or withdrawing a purpose
//! removes its storage keys. Vendor scripts load with [`ConsentScript`],
//! only after consent for their purpose. The banner shows only in the
//! browser, so a prerendered page never flashes it at a visitor who has
//! already answered.

use crate::consent::current_answer;
use crate::consent_ask::{ConsentAsk, consent_asks};
use crate::{ConsentPurpose, answer_json};
use design_system_privacy::{Manifest, Purpose};
use dioxus::prelude::*;

/// What the banner and the panel call the controls.
pub const ACCEPT_LABEL: &str = "Accept";
/// See [`ACCEPT_LABEL`].
pub const REJECT_LABEL: &str = "Reject";
/// See [`ACCEPT_LABEL`].
pub const CHOOSE_LABEL: &str = "Choose";
/// See [`ACCEPT_LABEL`].
pub const SAVE_LABEL: &str = "Save choices";
/// The panel's words when the browser sends a privacy signal.
pub const SIGNAL_NOTE: &str = "Your browser asks sites not to track you (Global Privacy Control or Do Not Track), so these stay off.";
/// The panel's words when nothing needs consent.
pub const NOTHING_TO_ASK: &str = "Nothing on this site needs your consent.";

/// The page's consent state, shared by the provider's descendants.
#[derive(Clone, Copy)]
struct Consent {
    app: CopyValue<String>,
    hash: CopyValue<String>,
    asks: CopyValue<Vec<ConsentAsk>>,
    granted: Signal<Vec<ConsentPurpose>>,
    open: Signal<bool>,
    privacy_signal: bool,
}

/// What a page starts with: the purposes granted and whether the banner
/// shows. Nothing to ask, or a privacy signal, means nothing granted and no
/// banner; a current saved answer is used; otherwise the banner asks.
pub(crate) fn initial(
    has_asks: bool,
    saved: Option<&str>,
    hash: &str,
    now_ms: f64,
    privacy_signal: bool,
) -> (Vec<ConsentPurpose>, bool) {
    if !has_asks || privacy_signal {
        return (Vec::new(), false);
    }
    match current_answer(saved, hash, now_ms) {
        Some(granted) => (granted, false),
        None => (Vec::new(), true),
    }
}

impl Consent {
    fn from_manifest(text: &str) -> Self {
        // An unreadable manifest asks nothing and grants nothing.
        let manifest = Manifest::parse(text).ok();
        let asks = manifest.as_ref().map(consent_asks).unwrap_or_default();
        let hash = manifest
            .as_ref()
            .map(Manifest::consent_hash)
            .unwrap_or_default();
        let app = manifest.map(|m| m.app).unwrap_or_default();
        #[cfg(target_arch = "wasm32")]
        let (saved, now, signal) = (
            crate::consent::browser::saved(),
            js_sys::Date::now(),
            crate::consent::browser::privacy_signal(),
        );
        #[cfg(not(target_arch = "wasm32"))]
        let (saved, now, signal) = (None::<String>, 0.0, false);
        let (granted, open) = initial(!asks.is_empty(), saved.as_deref(), &hash, now, signal);
        Consent::new(
            app,
            hash,
            asks,
            granted,
            open && cfg!(target_arch = "wasm32"),
            signal,
        )
    }

    fn new(
        app: String,
        hash: String,
        asks: Vec<ConsentAsk>,
        granted: Vec<ConsentPurpose>,
        open: bool,
        privacy_signal: bool,
    ) -> Self {
        Consent {
            app: CopyValue::new(app),
            hash: CopyValue::new(hash),
            asks: CopyValue::new(asks),
            granted: Signal::new(granted),
            open: Signal::new(open),
            privacy_signal,
        }
    }

    fn allows(&self, purpose: ConsentPurpose) -> bool {
        !self.privacy_signal && self.granted.read().contains(&purpose)
    }

    /// Saves an answer granting `granted`, removes the storage of every
    /// purpose not granted, and hides the banner.
    fn answer(mut self, granted: Vec<ConsentPurpose>) {
        if self.privacy_signal {
            return;
        }
        let json = answer_json(&self.hash.read(), now_ms(), &granted);
        #[cfg(target_arch = "wasm32")]
        {
            crate::consent::browser::save(&json);
            for ask in self.asks.read().iter() {
                if !granted.contains(&ask.purpose) {
                    for (kind, key) in &ask.keys {
                        crate::consent::browser::remove(*kind, key);
                    }
                }
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = json;
        self.granted.set(granted);
        self.open.set(false);
    }

    fn all(&self) -> Vec<ConsentPurpose> {
        self.asks.read().iter().map(|ask| ask.purpose).collect()
    }
}

fn now_ms() -> f64 {
    #[cfg(target_arch = "wasm32")]
    {
        js_sys::Date::now()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        0.0
    }
}

/// Whether the visitor allows `purpose`. Always true for `necessary` and
/// `preference`. For the rest, true only inside a [`ConsentProvider`] whose
/// visitor agreed, with no privacy signal; it changes when they answer.
pub fn use_consent(purpose: Purpose) -> bool {
    let consent = try_use_context::<Consent>();
    match ConsentPurpose::from_purpose(purpose) {
        None => true,
        Some(purpose) => consent.is_some_and(|consent| consent.allows(purpose)),
    }
}

/// Gives its children the app's consent state, built from `manifest` (the
/// text of the app's `docs/privacy.toml`), and shows the banner above them
/// when the visitor has to be asked. `policy_href` is the app's Privacy
/// page, linked from the banner.
#[component]
pub fn ConsentProvider(
    #[props(into)] manifest: String,
    #[props(default, into)] policy_href: Option<String>,
    children: Element,
) -> Element {
    let consent = use_context_provider(|| Consent::from_manifest(&manifest));
    rsx! {
        if (consent.open)() {
            ConsentBanner { policy_href }
        }
        {children}
    }
}

/// The banner: what the app would do with consent, and Accept, Reject and
/// Choose.
#[component]
fn ConsentBanner(policy_href: Option<String>) -> Element {
    let consent = use_context::<Consent>();
    let mut choosing = use_signal(|| false);
    let asks = consent.asks.read().clone();
    let app = consent.app.read().clone();
    rsx! {
        section { class: "ds-consent", aria_label: "Your consent",
            p { class: "ds-consent-lede",
                strong { "{app} works the same whatever you choose." }
                " If you agree, it will also:"
            }
            ul { class: "ds-consent-purposes",
                for ask in asks.iter() {
                    li { strong { "{ask.purpose.label()}" } ": {ask.purpose.summary()}." }
                }
            }
            if choosing() {
                ChoiceForm {
                    asks: asks.clone(),
                    initial: Vec::new(),
                    disabled: false,
                    on_save: move |granted| consent.answer(granted),
                }
            }
            div { class: "ds-consent-actions",
                button {
                    r#type: "button",
                    class: "ds-consent-button",
                    onclick: move |_| consent.answer(consent.all()),
                    {ACCEPT_LABEL}
                }
                button {
                    r#type: "button",
                    class: "ds-consent-button",
                    onclick: move |_| consent.answer(Vec::new()),
                    {REJECT_LABEL}
                }
                button {
                    r#type: "button",
                    class: "ds-consent-button",
                    aria_expanded: "{choosing()}",
                    onclick: move |_| choosing.set(!choosing()),
                    {CHOOSE_LABEL}
                }
            }
            if let Some(href) = policy_href {
                p { class: "ds-consent-more",
                    a { href: "{href}", "Privacy" }
                    " says what each one keeps and sends. Change your mind any time under Privacy choices."
                }
            }
        }
    }
}

/// One switch per purpose, starting from `initial`, and **Save choices**.
#[component]
fn ChoiceForm(
    asks: Vec<ConsentAsk>,
    initial: Vec<ConsentPurpose>,
    disabled: bool,
    on_save: EventHandler<Vec<ConsentPurpose>>,
) -> Element {
    let mut draft = use_signal(|| initial.clone());
    rsx! {
        fieldset { class: "ds-consent-form",
            legend { "Allow" }
            for ask in asks {
                div { class: "ds-consent-choice", key: "{ask.purpose.label()}",
                    label {
                        input {
                            r#type: "checkbox",
                            checked: draft.read().contains(&ask.purpose),
                            disabled,
                            onchange: move |_| {
                                let mut list = draft.write();
                                if let Some(at) = list.iter().position(|p| *p == ask.purpose) {
                                    list.remove(at);
                                } else {
                                    list.push(ask.purpose);
                                }
                            },
                        }
                        " {ask.purpose.label()}: {ask.purpose.summary()}"
                    }
                    if !ask.reasons.is_empty() {
                        details {
                            summary { "What it keeps and sends" }
                            ul {
                                for reason in ask.reasons.iter() {
                                    li { "{reason}" }
                                }
                            }
                        }
                    }
                }
            }
            button {
                r#type: "button",
                class: "ds-consent-button",
                disabled,
                onclick: move |_| on_save.call(draft()),
                {SAVE_LABEL}
            }
        }
    }
}

/// The "Privacy choices" panel: the visitor's current answer, one switch
/// per purpose, to change or withdraw at any time. Put it where the app's
/// Privacy link leads (or in its footer) inside a [`ConsentProvider`].
#[component]
pub fn PrivacyChoices() -> Element {
    let consent = try_use_context::<Consent>();
    let mut saved = use_signal(|| false);
    let Some(consent) = consent.filter(|c| !c.asks.read().is_empty()) else {
        return rsx! {
            section { class: "ds-consent-panel", aria_label: "Privacy choices",
                p { {NOTHING_TO_ASK} }
            }
        };
    };
    let granted = consent.granted.read().clone();
    let key = format!("{granted:?}");
    rsx! {
        section { class: "ds-consent-panel", aria_label: "Privacy choices",
            if consent.privacy_signal {
                p { {SIGNAL_NOTE} }
            }
            ChoiceForm {
                key: "{key}",
                asks: consent.asks.read().clone(),
                initial: granted,
                disabled: consent.privacy_signal,
                on_save: move |granted| {
                    consent.answer(granted);
                    saved.set(true);
                },
            }
            p { class: "ds-consent-status", role: "status",
                if saved() { "Saved." }
            }
        }
    }
}

/// A vendor script that loads only once the visitor allows `purpose`, from
/// Rust, never from `index.html` (decision 0001, point 5).
#[component]
pub fn ConsentScript(purpose: ConsentPurpose, #[props(into)] src: String) -> Element {
    let allowed = use_consent(purpose.purpose());
    rsx! {
        if allowed {
            document::Script { src }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::consent_ask::ConsentAsk;
    use design_system_privacy::Kind;

    fn asks() -> Vec<ConsentAsk> {
        vec![
            ConsentAsk {
                purpose: ConsentPurpose::Measurement,
                reasons: vec!["Reports a view once.".into()],
                keys: vec![(Kind::SessionStorage, "t.seen".into())],
            },
            ConsentAsk {
                purpose: ConsentPurpose::Experiment,
                reasons: vec!["Keeps you on one version.".into()],
                keys: vec![(Kind::LocalStorage, "t.ab".into())],
            },
        ]
    }

    fn render(app: fn() -> Element) -> String {
        let mut dom = VirtualDom::new(app);
        dom.rebuild_in_place();
        dioxus_ssr::render(&dom).replace("&#39;", "'")
    }

    #[component]
    fn Open() -> Element {
        use_context_provider(|| {
            Consent::new("Test".into(), "h".into(), asks(), Vec::new(), true, false)
        });
        rsx! {
            ConsentBanner { policy_href: Some("/privacy".to_string()) }
            PrivacyChoices {}
            Probe {}
        }
    }

    #[component]
    fn Probe() -> Element {
        let necessary = use_consent(Purpose::Necessary);
        let preference = use_consent(Purpose::Preference);
        let experiment = use_consent(Purpose::Experiment);
        rsx! { p { "probe {necessary} {preference} {experiment}" } }
    }

    #[test]
    fn the_banner_offers_three_equal_buttons_and_ticks_nothing() {
        let html = render(Open);
        assert!(html.contains(r#"aria-label="Your consent""#), "{html}");
        for label in [ACCEPT_LABEL, REJECT_LABEL, CHOOSE_LABEL] {
            assert!(
                html.contains(r#"class="ds-consent-button""#)
                    && html.contains(&format!(">{label}</button>")),
                "{label}: {html}"
            );
        }
        let banner = &html[..html.find("ds-consent-panel").unwrap_or(html.len())];
        assert_eq!(banner.matches(r#"class="ds-consent-button""#).count(), 3);
        assert!(
            !html.contains("checked=true") && !html.contains(r#"checked="true""#),
            "{html}"
        );
        assert!(
            html.contains("Test works the same whatever you choose."),
            "{html}"
        );
        assert!(html.contains("<strong>Experiments</strong>"), "{html}");
        assert!(html.contains(r#"<a href="/privacy">Privacy</a>"#), "{html}");
        assert!(html.contains(r#"aria-expanded="false""#), "{html}");
    }

    #[test]
    fn the_panel_lists_each_purpose_with_its_reasons() {
        let html = render(Open);
        let panel = &html[html.find("ds-consent-panel").unwrap_or(0)..];
        assert!(panel.contains("<legend>Allow</legend>"), "{panel}");
        assert!(panel.contains(r#"type="checkbox""#), "{panel}");
        assert!(panel.contains("Keeps you on one version."), "{panel}");
        assert!(
            panel.contains(&format!(">{SAVE_LABEL}</button>")),
            "{panel}"
        );
        assert!(panel.contains(r#"role="status""#), "{panel}");
    }

    #[test]
    fn only_necessary_and_preference_are_allowed_before_an_answer() {
        assert!(render(Open).contains("probe true true false"));
    }

    #[component]
    fn Granted() -> Element {
        use_context_provider(|| {
            Consent::new(
                "Test".into(),
                "h".into(),
                asks(),
                vec![ConsentPurpose::Experiment],
                false,
                false,
            )
        });
        rsx! { Probe {} PrivacyChoices {} }
    }

    #[test]
    fn a_saved_yes_is_allowed_and_ticked() {
        let html = render(Granted);
        assert!(html.contains("probe true true true"), "{html}");
        assert!(html.contains("checked"), "{html}");
        assert!(!html.contains("ds-consent-button\">Accept"), "{html}");
    }

    #[component]
    fn Signalled() -> Element {
        use_context_provider(|| {
            Consent::new(
                "Test".into(),
                "h".into(),
                asks(),
                vec![ConsentPurpose::Experiment],
                false,
                true,
            )
        });
        rsx! { Probe {} PrivacyChoices {} }
    }

    #[test]
    fn a_privacy_signal_allows_nothing_and_locks_the_panel() {
        let html = render(Signalled);
        assert!(html.contains("probe true true false"), "{html}");
        assert!(html.contains(SIGNAL_NOTE), "{html}");
        assert!(html.contains("disabled"), "{html}");
    }

    #[component]
    fn Nothing() -> Element {
        rsx! {
            ConsentProvider { manifest: "app = \"Plain\"\nlast_changed = \"2026-12-22\"\n",
                Probe {}
                PrivacyChoices {}
            }
        }
    }

    #[test]
    fn nothing_to_ask_shows_no_banner() {
        let html = render(Nothing);
        assert!(!html.contains("ds-consent\""), "{html}");
        assert!(html.contains(NOTHING_TO_ASK), "{html}");
        assert!(html.contains("probe true true false"), "{html}");
    }

    #[component]
    fn Prerendered() -> Element {
        rsx! {
            ConsentProvider {
                manifest: "app = \"Ab\"\nlast_changed = \"2026-12-22\"\n[[stored]]\nkey = \"ab\"\nkind = \"local_storage\"\npurpose = \"experiment\"\nlifetime = \"forever\"\nwhy = \"An arm.\"\n",
                Probe {}
            }
        }
    }

    #[test]
    fn a_prerendered_page_has_no_banner() {
        let html = render(Prerendered);
        assert!(!html.contains(ACCEPT_LABEL), "{html}");
        assert!(html.contains("probe true true false"), "{html}");
    }

    #[test]
    fn the_first_visit_asks_and_a_current_answer_does_not() {
        let yes = answer_json("h", 10.0, &[ConsentPurpose::Replay]);
        assert_eq!(initial(true, None, "h", 20.0, false), (vec![], true));
        assert_eq!(
            initial(true, Some(&yes), "h", 20.0, false),
            (vec![ConsentPurpose::Replay], false)
        );
        assert_eq!(
            initial(true, Some(&yes), "other", 20.0, false),
            (vec![], true)
        );
        assert_eq!(initial(true, None, "h", 20.0, true), (vec![], false));
        assert_eq!(initial(false, None, "h", 20.0, false), (vec![], false));
    }
}
