//! The header's actor chip (sparkhill decision 0007 item 1): who is using
//! Blue Eel and as what, always shown. Its menu switches between the roles
//! a signed-in adult's account holds, offers Sign in to a guest, and Add a
//! role (the welcome page, sparkhill decision 0008 item 4), Your account and Sign out
//! to an adult. A learner's chip shows their picture and has no
//! menu: the Grown-up button beside it is the way back (decision 0006 item
//! 4, decision 0007 item 5). With larger text on a small screen only its
//! circle shows (`public/assets/app.css`).

use crate::Route;
use crate::actor::Actor;
use crate::components::learner_session::{Picture, SessionState};
use crate::grown_ups::{GrownUpsPart, Part};
use crate::learner_session as session;
use dioxus::document::eval;
use dioxus::prelude::*;
use sparkhill_tracing::avatars::avatar;
use std::rc::Rc;

/// The chip for `actor`. `open` lists every role open on this device;
/// `on_pick` gets the role word of the one picked.
#[component]
pub fn ActorChip(actor: Actor, open: Vec<Actor>, on_pick: EventHandler<&'static str>) -> Element {
    let mut menu = use_signal(|| false);
    // The chip, so closing the menu gives focus back to it (SPRK-010).
    let mut chip = use_signal(|| None::<Rc<MountedData>>);
    let mut close = move || {
        menu.set(false);
        if let Some(chip) = chip() {
            spawn(async move {
                let _ = chip.set_focus(true).await;
            });
        }
    };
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
        div {
            class: "actor",
            // On the wrapper, so Escape closes the menu from the chip too.
            onkeydown: move |e| {
                if e.key() == Key::Escape && menu() {
                    close();
                }
            },
            button {
                r#type: "button",
                class: "actor-chip",
                aria_haspopup: if learner { "false" } else { "true" },
                aria_expanded: "{menu}",
                disabled: learner,
                onmounted: move |e| chip.set(Some(e.data())),
                onclick: move |_| menu.toggle(),
                span { class: "actor-circle", aria_hidden: "true",
                    if let Some(name) = picture {
                        Picture { name, size: 26, decorative: true }
                    } else {
                        "{circle}"
                    }
                }
                span { class: "actor-words",
                    span { class: "actor-role", "{role}" }
                    span { class: "actor-name", "{name}" }
                }
            }
            if menu() && !learner {
                // Under the menu and over the page: a press anywhere else
                // closes the menu, as the left bar's drawer does.
                div { class: "actor-backdrop", onclick: move |_| close() }
                div {
                    class: "actor-menu",
                    for other in others {
                        button {
                            r#type: "button",
                            class: "actor-menu-item",
                            onclick: move |_| {
                                menu.set(false);
                                on_pick.call(other.role());
                            },
                            "Switch to {other.role()}"
                        }
                    }
                    if !signed_in {
                        Link { to: Route::SignIn {}, class: "actor-menu-item", onclick: move |_| menu.set(false), "Sign in" }
                    } else {
                        Link { to: Route::Welcome {}, class: "actor-menu-item", onclick: move |_| menu.set(false), "Add a role" }
                        Link { to: Route::YourAccount {}, class: "actor-menu-item", onclick: move |_| menu.set(false), "Your account" }
                        if let Some(token) = switcher {
                            div { class: "actor-personas",
                                GrownUpsPart { part: Part::Switcher { token } }
                            }
                        }
                        button {
                            r#type: "button",
                            class: "actor-menu-item",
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
