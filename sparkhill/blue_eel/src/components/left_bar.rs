//! The left bar (sparkhill decision 0007 item 2): the views of the role
//! the header's chip names, and nothing else. The shell shows it as a rail
//! on screens 900 px and wider and in the menu drawer on narrower ones.

use crate::actor::{Actor, View};
use crate::components::learner_session::SessionState;
use crate::experts::whats_new::wire::News;
use crate::learner_session as session;
use crate::{Route, VERSION};
use design_system_dioxus::Copyright;
use dioxus::document::eval;
use dioxus::prelude::*;

/// The views for `actor`. `on_go` runs when one is picked, so the drawer
/// can close. `news` is what an expert's or the admin's views have new.
#[component]
pub fn LeftBar(actor: Actor, news: News, on_go: EventHandler<()>) -> Element {
    // The admin and testers (auth_sdk decision 0007 item 5).
    let personas = try_use_context::<SessionState>()
        .and_then(|s| (s.account)())
        .is_some_and(|a| a.personas);
    let mut sections = actor.sections();
    // A page's own address, such as an agent's approve link, is still its
    // view's: the link stays on it, so the router marks it open.
    let here = use_route::<Route>();
    let to = |view: View| {
        let route = view.route();
        let same = here.to_string().split('#').next() == Some(route.to_string().as_str());
        if same { here.clone() } else { route }
    };
    if personas && actor.signed_in() {
        sections.push(crate::actor::Section {
            title: "Testing",
            views: vec![View::Personas],
        });
    }
    rsx! {
        nav {
            aria_label: "Views",
            class: "left-bar-nav",
            for section in sections {
                div { class: "left-bar-section",
                    p { class: "left-bar-heading", "{section.title}" }
                    for view in section.views {
                        Link {
                            to: to(view),
                            onclick: move |_| on_go.call(()),
                            class: "menu-item",
                            // The view open now is marked by the `aria-current`
                            // the router's Link sets, styled in app.css.
                            span { class: "menu-item-name",
                                "{view.name()}"
                                if let Some(new) = news.beside(view) {
                                    " "
                                    span { class: "menu-item-new", "{new}" }
                                }
                            }
                            span { class: "menu-item-caption", "{view.caption()}" }
                        }
                    }
                }
            }
            Link {
                to: Route::Help { section: String::new() },
                onclick: move |_| on_go.call(()),
                class: "menu-item menu-help",
                span { class: "menu-item-name", "Help" }
                span { class: "menu-item-caption", "How to use Blue Eel, and where to ask" }
            }
            // Blue Eel's help desk (user feedback phase 6, SPRK-011).
            Link {
                to: Route::AskForHelp {},
                onclick: move |_| on_go.call(()),
                class: "menu-item menu-ask",
                span { class: "menu-item-name", "Ask for help" }
                span { class: "menu-item-caption", "A private link to read the answer, no email" }
            }
            Link {
                to: Route::SendFeedback {},
                onclick: move |_| on_go.call(()),
                class: "menu-item menu-send-feedback",
                span { class: "menu-item-name", "Send feedback" }
                span { class: "menu-item-caption", "Tell us what works and what doesn't" }
            }
            Link {
                to: Route::Privacy {},
                onclick: move |_| on_go.call(()),
                class: "menu-item menu-privacy",
                span { class: "menu-item-name", "Privacy" }
                span { class: "menu-item-caption", "What Blue Eel keeps, and where" }
            }
            if actor.signed_in() {
                button {
                    r#type: "button",
                    class: "menu-item menu-sign-out",
                    onclick: move |_| {
                        on_go.call(());
                        spawn(async {
                            let _ = eval(&session::sign_out_js()).join::<String>().await;
                        });
                    },
                    span { class: "menu-item-name", "Sign out" }
                }
            }
            div {
                class: "menu-footer",
                span { "v{VERSION}" }
                Copyright {}
            }
        }
    }
}
