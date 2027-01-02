//! Blue Eel's help desk (user feedback phase 6, SPRK-011): **Send
//! feedback** and **Ask for help** in the practice menu, each a page of
//! its own, the page a private support link opens, and the topics and
//! subjects they offer, from the shared `feedback` crates
//! ([user guide](../../../feedback/docs/user/README.md)).
//!
//! The forms send only when the grown-up presses Send, only what they
//! picked and typed, the path of the page they came from (never its query)
//! and the build, to `/api/feedback` and `/api/support` on Blue Eel's own
//! origin (FDBK-001 to FDBK-004). Nothing here reads a learner's name,
//! progress or tracing (SPRK-006, SPRK-011). The Worker checks every body
//! against the same ids (`../blue_eel_manage_worker/src/help_desk.rs`,
//! whose test reads this file). The forms themselves load on demand
//! (`crate::grown_ups`).

use crate::Route;
use crate::components::page_head::{self, PageHead};
use crate::grown_ups::{GrownUpsPart, Part};
use dioxus::prelude::*;
use feedback_dioxus::support::Helpdesk;
use feedback_dioxus::{Product, Topic};

/// The product's name in every body.
pub const PRODUCT: &str = "blue-eel";

/// What Send feedback asks it is about, in the order shown.
#[must_use]
pub fn topics() -> Vec<Topic> {
    vec![
        Topic::new("letters", "The letters and words"),
        Topic::new("checking", "How Blue Eel checks a letter"),
        Topic::new("settings", "Practice settings"),
        Topic::new("help", "The help pages"),
        Topic::new("other", "Something else"),
    ]
}

/// What Ask for help offers under "What do you need help with?".
#[must_use]
pub fn subjects() -> Vec<Topic> {
    vec![
        Topic::new("using", "Using Blue Eel"),
        Topic::new("account", "My account or my learners"),
        Topic::new("privacy", "Privacy and my data"),
        Topic::new("other", "Something else"),
    ]
}

/// Send feedback's product: its name, this build and the topics.
#[must_use]
pub fn product() -> Product {
    Product {
        name: PRODUCT.into(),
        build: crate::VERSION.into(),
        topics: topics(),
    }
}

/// Ask for help's desk: its name, this build and the subjects.
#[must_use]
pub fn desk() -> Helpdesk {
    Helpdesk {
        name: PRODUCT.into(),
        build: crate::VERSION.into(),
        subjects: subjects(),
    }
}

/// The page someone opened Send feedback or Ask for help from, so what
/// they send names that page rather than the form's own. Kept by the
/// shell as the route changes.
#[derive(Clone, Copy)]
pub struct CameFrom(pub Signal<String>);

/// The path `route` stands for, without its query or fragment, or `None`
/// for the help desk's own pages, which never count as where someone came
/// from.
#[must_use]
pub fn came_from(route: &Route) -> Option<String> {
    if matches!(
        route,
        Route::SendFeedback {} | Route::AskForHelp {} | Route::SupportRequest { .. }
    ) {
        return None;
    }
    let address = route.to_string();
    let path = address.split(['?', '#']).next().unwrap_or("/");
    Some(if path.is_empty() {
        "/".into()
    } else {
        path.into()
    })
}

/// The page the forms say they were sent from.
fn page() -> String {
    try_use_context::<CameFrom>().map_or_else(|| "/".into(), |c| (c.0)())
}

/// `/send-feedback`: the feedback form.
#[component]
pub fn SendFeedback() -> Element {
    let page = page();
    rsx! {
        PageHead { head: page_head::SEND_FEEDBACK.head }
        document::Link { rel: "stylesheet", href: feedback_dioxus::FEEDBACK_CSS }
        div { class: "page help-desk",
            h1 { "Tell Blue Eel what you think" }
            p { class: "help-desk-lead",
                "Tell us what works and what doesn't. Nothing is sent until you press Send, and you see exactly what it sends first. Please don't write a learner's name."
            }
            GrownUpsPart { part: Part::SendFeedback { page } }
        }
    }
}

/// `/ask`: Ask for help, then the questions this browser keeps.
#[component]
pub fn AskPage() -> Element {
    let page = page();
    rsx! {
        PageHead { head: page_head::ASK_FOR_HELP.head }
        document::Link { rel: "stylesheet", href: feedback_dioxus::FEEDBACK_CSS }
        div { class: "page help-desk",
            h1 { "Get help with Blue Eel" }
            p { class: "help-desk-lead",
                "Ask anything about Blue Eel. You don't give an email or a name: you get a private link where the answer appears. Please don't write a learner's name."
            }
            GrownUpsPart { part: Part::AskForHelp { page } }
        }
    }
}

/// `/support/<id>#<secret>`: a private link's page. The secret stays in
/// the fragment, which the browser never sends; the Worker answers every
/// `/support/<id>` with this page.
#[component]
pub fn SupportRequestPage(id: String) -> Element {
    let _ = id;
    rsx! {
        PageHead { head: page_head::SUPPORT_REQUEST.head }
        document::Link { rel: "stylesheet", href: feedback_dioxus::FEEDBACK_CSS }
        div { class: "page help-desk",
            h1 { "Your question to Blue Eel" }
            GrownUpsPart { part: Part::SupportLink }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_forms_say_which_page_someone_came_from() {
        assert_eq!(came_from(&Route::Letter {}).as_deref(), Some("/letter"));
        assert_eq!(came_from(&Route::Home {}).as_deref(), Some("/"));
        assert_eq!(
            came_from(&crate::pages::help::at("blue-eel-getting-help")).as_deref(),
            Some("/help")
        );
        assert_eq!(came_from(&Route::SendFeedback {}), None);
        assert_eq!(came_from(&Route::AskForHelp {}), None);
        assert_eq!(came_from(&Route::SupportRequest { id: "abc".into() }), None);
    }

    #[test]
    fn each_page_has_its_address() {
        assert_eq!(
            "/send-feedback".parse::<Route>().ok(),
            Some(Route::SendFeedback {})
        );
        assert_eq!("/ask".parse::<Route>().ok(), Some(Route::AskForHelp {}));
        assert_eq!(
            "/support/0123abcd".parse::<Route>().ok(),
            Some(Route::SupportRequest {
                id: "0123abcd".into()
            })
        );
    }

    #[test]
    fn the_forms_draw_without_sending_anything() {
        let feedback = crate::prerender::markup("/send-feedback");
        for words in [
            ">Tell Blue Eel what you think</h1>",
            "The letters and words",
            "How Blue Eel checks a letter",
            "Please don&#39;t write a learner&#39;s name.",
        ] {
            assert!(feedback.contains(words), "{words}: {feedback}");
        }
        let ask = crate::prerender::markup("/ask");
        for words in [
            ">Get help with Blue Eel</h1>",
            "My account or my learners",
            "Privacy and my data",
            ">Your questions</h2>",
        ] {
            assert!(ask.contains(words), "{words}: {ask}");
        }
        let link = crate::prerender::markup("/support/0123abcd");
        assert!(link.contains(">Your question to Blue Eel</h1>"), "{link}");
    }

    #[test]
    fn the_ids_are_the_workers() {
        let ids: Vec<String> = topics().into_iter().map(|t| t.id).collect();
        assert_eq!(ids, ["letters", "checking", "settings", "help", "other"]);
        let ids: Vec<String> = subjects().into_iter().map(|t| t.id).collect();
        assert_eq!(ids, ["using", "account", "privacy", "other"]);
    }
}
