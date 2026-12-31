//! "Share with an expert" in Practice settings: where sharing is, for a
//! device with no guardian's account. A guardian shares, answers requests
//! and stops sharing under Sharing, in their own account (sparkhill
//! decision 0006 item 5). Nothing is shared from this panel.

use crate::Route;
use dioxus::prelude::*;

/// How the panel names the learner to a grown-up: their `name`, else the
/// Student name the key was made from, but never an internal key (the
/// default learner, `progress::DEFAULT_LEARNER`, or a session learner's
/// `@<id>`), which reads as a name nobody typed: then "this learner".
fn shown_name(learner: &str, name: Option<String>) -> String {
    name.map(|name| name.trim().to_owned())
        .filter(|name| !name.is_empty())
        .or_else(|| {
            (learner != crate::progress::DEFAULT_LEARNER && !learner.starts_with('@'))
                .then(|| learner.to_owned())
        })
        .unwrap_or_else(|| "this learner".to_owned())
}

/// The panel for `learner`, the key the learner's practice is kept under,
/// called by `shown_name` in its words.
#[component]
pub fn SharePanel(learner: String, #[props(default)] name: Option<String>) -> Element {
    let shown = shown_name(&learner, name);
    rsx! {
        section {
            class: "share-panel",
            "aria-label": "Share with an expert",
            h2 { class: "eel-heading eel-teal", "Share with an expert" }
            p { class: "eel-plain eel-small",
                "If one of Blue Eel's experts asks to see {shown}'s practice, a parent or guardian shares it from their account: sign in, add the learner under My learners, then share under "
                SharingLink {}
                ". Nothing is shared from this device."
            }
        }
    }
}

/// A link to the guardian's Sharing view: the router's, which keeps the
/// guardian's token in memory, or a plain one outside it (a test of the
/// panel alone).
#[component]
fn SharingLink() -> Element {
    if try_use_context::<dioxus::router::RouterContext>().is_some() {
        rsx! { Link { to: Route::Sharing {}, "Sharing" } }
    } else {
        rsx! { a { href: "/sharing", "Sharing" } }
    }
}

#[cfg(test)]
mod tests {
    use super::shown_name;
    use crate::progress::{DEFAULT_LEARNER, session_learner};

    #[test]
    fn an_internal_key_is_never_shown_as_a_name() {
        assert_eq!(shown_name(DEFAULT_LEARNER, None), "this learner");
        assert_eq!(shown_name(&session_learner("l1"), None), "this learner");
        assert_eq!(
            shown_name(DEFAULT_LEARNER, Some("  ".into())),
            "this learner"
        );
    }

    #[test]
    fn a_name_a_grown_up_typed_is_shown() {
        assert_eq!(shown_name("Ada", None), "Ada");
        assert_eq!(shown_name(&session_learner("l1"), Some("Bo".into())), "Bo");
    }
}
