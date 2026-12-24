//! The left bar (sparkhill decision 0007 item 2): the views of the role
//! the header's chip names, and nothing else. The shell shows it as a rail
//! on screens 900 px and wider and in the menu drawer on narrower ones.

use crate::actor::{Actor, View};
use crate::components::learner_session::SessionState;
use crate::experts::whats_new::wire::News;
use crate::learner_session as session;
use crate::{Route, VERSION};
use dioxus::document::eval;
use dioxus::prelude::*;

const ITEM: &str = "display: block; padding: 12px 20px; text-decoration: none; color: #072A40;";
const NAME: &str = "display: block; font-size: 1.05rem; font-weight: 600;";
const CAPTION: &str = "display: block; font-size: 0.85rem; color: #555; margin-top: 2px;";
const NEW: &str = "display: inline-block; margin-left: 8px; padding: 0 8px; border-radius: 10px; background: #0B5F64; color: #FFFFFF; font-size: 0.8rem; font-weight: 600; white-space: nowrap;";
const HEADING: &str = "margin: 0; padding: 14px 20px 4px; font-size: 0.75rem; letter-spacing: 0.08em; text-transform: uppercase; color: #5A6B78; font-weight: 600;";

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
            style: "display: flex; flex-direction: column; flex: 1;",
            for section in sections {
                div { class: "left-bar-section",
                    p { class: "left-bar-heading", style: HEADING, "{section.title}" }
                    for view in section.views {
                        Link {
                            to: to(view),
                            onclick: move |_| on_go.call(()),
                            class: "menu-item",
                            // The view open now is marked by the `aria-current`
                            // the router's Link sets, styled in app.css. An
                            // inline style that changed with the route left
                            // the old view's background behind, since a
                            // property the new style no longer names is
                            // never removed.
                            style: ITEM,
                            span { class: "menu-item-name", style: NAME,
                                "{view.name()}"
                                if let Some(new) = news.beside(view) {
                                    " "
                                    span { class: "menu-item-new", style: NEW, "{new}" }
                                }
                            }
                            span { class: "menu-item-caption", style: CAPTION, "{view.caption()}" }
                        }
                    }
                }
            }
            Link {
                to: Route::Help { section: String::new() },
                onclick: move |_| on_go.call(()),
                class: "menu-item menu-help",
                style: "{ITEM} margin-top: auto;",
                span { class: "menu-item-name", style: NAME, "Help" }
                span { class: "menu-item-caption", style: CAPTION, "How to use Blue Eel, and where to ask" }
            }
            // Blue Eel's help desk (user feedback phase 6, SPRK-011).
            Link {
                to: Route::AskForHelp {},
                onclick: move |_| on_go.call(()),
                class: "menu-item menu-ask",
                style: ITEM,
                span { class: "menu-item-name", style: NAME, "Ask for help" }
                span { class: "menu-item-caption", style: CAPTION, "A private link to read the answer, no email" }
            }
            Link {
                to: Route::SendFeedback {},
                onclick: move |_| on_go.call(()),
                class: "menu-item menu-send-feedback",
                style: ITEM,
                span { class: "menu-item-name", style: NAME, "Send feedback" }
                span { class: "menu-item-caption", style: CAPTION, "Tell us what works and what doesn't" }
            }
            Link {
                to: Route::Privacy {},
                onclick: move |_| on_go.call(()),
                class: "menu-item menu-privacy",
                style: ITEM,
                span { class: "menu-item-name", style: NAME, "Privacy" }
                span { class: "menu-item-caption", style: CAPTION, "What Blue Eel keeps, and where" }
            }
            if actor.signed_in() {
                button {
                    r#type: "button",
                    class: "menu-item menu-sign-out",
                    style: "{ITEM} background: none; border: none; text-align: left; font: inherit; cursor: pointer;",
                    onclick: move |_| {
                        on_go.call(());
                        spawn(async {
                            let _ = eval(&session::sign_out_js()).join::<String>().await;
                        });
                    },
                    span { class: "menu-item-name", style: NAME, "Sign out" }
                }
            }
            div {
                class: "menu-footer",
                style: "padding: 14px 20px; display: flex; justify-content: space-between; font-size: 0.85rem; color: #555;",
                span { "v{VERSION}" }
                span { "© 2020" }
            }
        }
    }
}
