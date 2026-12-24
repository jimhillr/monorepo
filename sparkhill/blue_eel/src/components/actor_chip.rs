//! The header's actor chip (sparkhill decision 0007 item 1): who is using
//! Blue Eel and as what, always shown. Its menu switches between the roles
//! a signed-in adult's account holds, offers Sign in to a guest, and Add a
//! role (the welcome page, sparkhill decision 0008 item 4), Your account and Sign out
//! to an adult. A learner's chip shows their picture and has no
//! menu: the Grown-up button beside it is the way back (decision 0006 item
//! 4, decision 0007 item 5).

use crate::Route;
use crate::actor::Actor;
use crate::components::learner_session::{Picture, SessionState};
use crate::grown_ups::{GrownUpsPart, Part};
use crate::learner_session as session;
use dioxus::document::eval;
use dioxus::prelude::*;
use sparkhill_tracing::avatars::avatar;

const CHIP: &str = "display: flex; align-items: center; gap: 8px; background: #0B5563; border: 2px solid rgba(255,255,255,0.6); border-radius: 999px; padding: 3px 12px 3px 3px; color: white; font: inherit; cursor: pointer; max-width: min(60vw, 100%); box-sizing: border-box;";
const CIRCLE: &str = "width: 32px; height: 32px; flex: none; border-radius: 50%; background: #F9F7F0; color: #0E7A80; display: grid; place-items: center; font-weight: 700;";
const MENU_ITEM: &str = "display: flex; align-items: center; min-height: 44px; box-sizing: border-box; width: 100%; text-align: left; padding: 10px 14px; background: none; border: none; color: #072A40; font: inherit; font-size: 0.95rem; text-decoration: none; cursor: pointer;";

/// The chip for `actor`. `open` lists every role open on this device;
/// `on_pick` gets the role word of the one picked.
#[component]
pub fn ActorChip(actor: Actor, open: Vec<Actor>, on_pick: EventHandler<&'static str>) -> Element {
    let mut menu = use_signal(|| false);
    let learner = matches!(actor, Actor::Learner { .. });
    let role = actor.role();
    let name = actor.name();
    let others: Vec<Actor> = open.into_iter().filter(|a| a.role() != role).collect();
    let signed_in = actor.signed_in();
    let circle = actor.initial();
    // The admin's and testers' persona switcher (auth_sdk decision 0007).
    let switcher = try_use_context::<SessionState>()
        .and_then(|s| (s.account)())
        .filter(|a| a.personas)
        .map(|a| a.token.0);
    // A learner's picture, where they have one, in place of the letter.
    let picture = match &actor {
        Actor::Learner { avatar: name, .. } if avatar(name).is_some() => Some(name.clone()),
        _ => None,
    };
    rsx! {
        div { class: "actor", style: "position: relative; min-width: 0;",
            button {
                r#type: "button",
                class: "actor-chip",
                aria_haspopup: if learner { "false" } else { "true" },
                aria_expanded: "{menu}",
                disabled: learner,
                style: CHIP,
                onclick: move |_| menu.toggle(),
                span { class: "actor-circle", style: CIRCLE, aria_hidden: "true",
                    if let Some(name) = picture {
                        Picture { name, size: 26, decorative: true }
                    } else {
                        "{circle}"
                    }
                }
                span { style: "display: flex; flex-direction: column; align-items: flex-start; line-height: 1.1; min-width: 0;",
                    span { class: "actor-role", style: "font-size: 0.7rem; letter-spacing: 0.06em; text-transform: uppercase;", "{role}" }
                    span { class: "actor-name", style: "font-weight: 700; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; max-width: 40vw;", "{name}" }
                }
            }
            if menu() && !learner {
                div {
                    class: "actor-menu",
                    style: "position: absolute; right: 0; top: calc(100% + 6px); min-width: 220px; background: white; border-radius: 10px; box-shadow: 0 6px 20px rgba(7,42,64,0.25); padding: 6px 0; z-index: 30;",
                    onkeydown: move |e| if e.key() == Key::Escape { menu.set(false) },
                    for other in others {
                        button {
                            r#type: "button",
                            style: MENU_ITEM,
                            onclick: move |_| {
                                menu.set(false);
                                on_pick.call(other.role());
                            },
                            "Switch to {other.role()}"
                        }
                    }
                    if !signed_in {
                        Link { to: Route::SignIn {}, style: MENU_ITEM, onclick: move |_| menu.set(false), "Sign in" }
                    } else {
                        Link { to: Route::Welcome {}, style: MENU_ITEM, onclick: move |_| menu.set(false), "Add a role" }
                        Link { to: Route::YourAccount {}, style: MENU_ITEM, onclick: move |_| menu.set(false), "Your account" }
                        if let Some(token) = switcher {
                            div { class: "actor-personas", style: "padding: 6px 14px;",
                                GrownUpsPart { part: Part::Switcher { token } }
                            }
                        }
                        button {
                            r#type: "button",
                            style: MENU_ITEM,
                            onclick: move |_| {
                                menu.set(false);
                                spawn(async {
                                    let _ = eval(&session::sign_out_js()).join::<String>().await;
                                });
                            },
                            "Sign out"
                        }
                    }
                }
            }
        }
    }
}
