//! `/help`: the user guide (`../docs/user`, compiled in by `build.rs`),
//! asking for help and sending feedback, from the shared `feedback` crates.
//! They need no sign-in and send only when Send is pressed.

use cued_wire::help::{PRODUCT, SUBJECTS, TOPICS};
use dioxus::prelude::*;
use feedback_dioxus::support::Helpdesk;
use feedback_dioxus::{
    AskForHelp, Created, FeedbackForm, HELP_CSS, HelpPanel, MyRequests, Product, SupportLink, Topic,
};
use feedback_manage::ui::{FeedbackInbox, SupportInbox};

use crate::session::{Session, use_sign};

feedback_help::include_guide!();

/// A topic's or subject's words, by its ID.
fn label(id: &str) -> &'static str {
    match id {
        "titles" => "A movie or show, or its facts",
        "watching" => "My lists and Up next",
        "sharing" => "Sharing with a partner",
        "account" => "My account",
        "privacy" => "Privacy and my data",
        _ => "Something else",
    }
}

fn with_labels(ids: &[&str]) -> Vec<Topic> {
    ids.iter().map(|id| Topic::new(id, label(id))).collect()
}

fn desk() -> Helpdesk {
    Helpdesk {
        name: PRODUCT.into(),
        build: env!("CARGO_PKG_VERSION").into(),
        subjects: with_labels(&SUBJECTS),
    }
}

fn product() -> Product {
    Product {
        name: PRODUCT.into(),
        build: env!("CARGO_PKG_VERSION").into(),
        topics: with_labels(&TOPICS),
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Form {
    None,
    Ask,
    Feedback,
}

#[component]
pub fn Help(section: String) -> Element {
    let mut open = use_signal(|| Form::None);
    rsx! {
        document::Stylesheet { href: HELP_CSS }
        div { class: "cued-help",
            HelpPanel { guide: GUIDE, open_at: section }
            section { aria_label: "Reach us",
                match open() {
                    Form::None => rsx! {
                        h2 { "Didn't find it?" }
                        p { "Ask, and you get a private link where the answer shows. Nobody asks for your name or email address." }
                        div { class: "cued-actions",
                            button { class: "cued-button cued-main", onclick: move |_| open.set(Form::Ask), "Ask for help" }
                            button { class: "cued-button", onclick: move |_| open.set(Form::Feedback), "Send feedback" }
                        }
                    },
                    Form::Ask => rsx! {
                        AskForHelp { desk: desk(), on_close: move |()| open.set(Form::None) }
                    },
                    Form::Feedback => rsx! {
                        FeedbackForm { product: product(), on_close: move |()| open.set(Form::None) }
                    },
                }
                MyRequests {}
            }
        }
    }
}

/// `/support/<id>#<secret>`: one question and its answers, for whoever has
/// the link.
#[component]
pub fn Support(id: String, secret: String) -> Element {
    rsx! { SupportLink { desk: desk(), link: Some(Created { id, secret }) } }
}

/// What people asked and sent. The Worker shows it only to Cued's owner.
#[component]
pub fn Inbox() -> Element {
    let session = use_sign().session;
    let token = match &*session.read() {
        Session::In { token, .. } => token.clone(),
        _ => String::new(),
    };
    rsx! {
        h1 { "Inbox" }
        SupportInbox { subjects: with_labels(&SUBJECTS), token: token.clone() }
        FeedbackInbox { topics: with_labels(&TOPICS), token }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{html, text};

    #[test]
    fn the_guide_is_in_the_page_with_getting_help_first() {
        let first = GUIDE.in_help_order()[0].section;
        assert_eq!(first.id, "getting-help");
        let page = text(&html(|| rsx! { Help { section: "" } }));
        for words in ["Add a movie or show", "Ask for help", "Send feedback"] {
            assert!(page.contains(words), "{words}: {page}");
        }
    }

    #[test]
    fn the_guide_never_links_to_a_forge() {
        for section in GUIDE.pages.iter().flat_map(|page| page.sections) {
            assert!(!section.html.contains("git"), "{}", section.id);
        }
    }

    #[test]
    fn every_topic_has_words_of_its_own() {
        for id in TOPICS.iter().chain(&SUBJECTS) {
            assert_eq!(label(id) == "Something else", *id == "other", "{id}");
        }
    }
}
