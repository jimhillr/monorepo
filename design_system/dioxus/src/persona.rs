//! The persona banner ([`auth_sdk` decision 0007](../../../auth_sdk/docs/decisions/0007-per-user-flags-and-personas.md)
//! item 5): while an admin or tester has a persona on, every page shows
//! whose view it is, with a **Stop** button.
//!
//! ```ignore
//! use auth_sdk_access_ui::wire::flags::banner_text;
//! use design_system_dioxus::PersonaBanner;
//!
//! rsx! {
//!     if let Some(active) = me.persona {
//!         PersonaBanner { text: banner_text(&active.name, active.expires_at), on_stop: stop }
//!     }
//! }
//! ```

use dioxus::prelude::*;

/// What the banner's button says.
pub const STOP_LABEL: &str = "Stop";

/// A banner at the top of every page while a persona is on: `text` says
/// whose view it is and until when, and **Stop** calls `on_stop`. It can't
/// be dismissed: the only way to hide it is to stop the persona.
#[component]
pub fn PersonaBanner(text: String, on_stop: EventHandler<()>) -> Element {
    rsx! {
        aside { class: "ds-persona", role: "status", aria_label: "Viewing as a persona",
            p { "{text}" }
            button { r#type: "button", class: "ds-persona-stop", onclick: move |_| on_stop.call(()), {STOP_LABEL} }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[component]
    fn Harness() -> Element {
        rsx! { PersonaBanner { text: "You're seeing this app as New fan.", on_stop: |()| {} } }
    }

    #[test]
    fn names_the_persona_and_offers_stop() {
        let mut dom = VirtualDom::new(Harness);
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom).replace("&#39;", "'");
        assert!(
            html.contains("You're seeing this app as New fan."),
            "{html}"
        );
        assert!(html.contains(r#"role="status""#), "{html}");
        assert!(html.contains(">Stop</button>"), "{html}");
        assert!(!html.contains("Dismiss"), "only Stop hides it: {html}");
    }
}
