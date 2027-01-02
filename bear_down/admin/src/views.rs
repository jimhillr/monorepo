//! The page itself, drawn from what is already known, with no I/O of its
//! own beyond the shared pages'.

use auth_sdk_access_ui::ui::{
    AdminChangesNotice, BecomeAdmin, FlagsAdmin, PeopleAndAccess, SignInStopped, WaitingNotice,
};
use auth_sdk_access_ui::wire::flags::FLAGS_PATH;
use auth_sdk_access_ui::wire::sign_in::Outcome;
use auth_sdk_access_ui::wire::{OWNER_PATH, PATH as ACCESS_PATH};
use design_system_dioxus::{Copyright, SIGN_IN_LABEL, SIGN_OUT_LABEL, SchemeToggle};
use dioxus::prelude::*;

use crate::account::{Me, Standing, Token};
use crate::problems::{Live, Problem};
use crate::session::{go, here};

mod visitors;

const APP: &str = "Bear Down";

/// `/admin` for where the person stands. `live` is what the live service
/// says is wrong; `None` while it is being asked.
#[component]
pub fn Page(
    standing: Standing,
    live: Option<Live>,
    on_sign_in: EventHandler<()>,
    on_sign_out: EventHandler<()>,
) -> Element {
    rsx! {
        header { class: "ds-masthead",
            div { class: "admin-masthead",
                a { class: "ds-display admin-brand", href: "/", "{APP}" }
                span { class: "ds-eyebrow", "Admin" }
                div { class: "admin-masthead-actions",
                    SchemeToggle { default_theme: "bears" }
                    if standing.signed_in() {
                        button {
                            r#type: "button",
                            class: "admin-button",
                            onclick: move |_| on_sign_out.call(()),
                            {SIGN_OUT_LABEL}
                        }
                    }
                }
            }
        }
        main { class: "admin-main",
            match standing {
                Standing::Loading => rsx! {
                    p { class: "admin-quiet", role: "status", "Loading…" }
                },
                Standing::SignedOut => rsx! { SignIn { on_sign_in } },
                Standing::Stopped(outcome) => rsx! { Stopped { outcome, on_sign_in } },
                Standing::Admin { me, token } => rsx! { Admin { me, token, live } },
                Standing::NoAccess { me, token } => rsx! { NoAccess { me, token } },
                Standing::Unavailable(words) => rsx! {
                    section { class: "admin-card", role: "alert",
                        h1 { "Something went wrong" }
                        p { "{words}" }
                    }
                },
            }
        }
        footer { class: "admin-footer",
            a { href: "/", "This week's picks" }
            a { href: "/help#privacy", "Privacy" }
            Copyright {}
        }
    }
}

#[component]
fn SignIn(on_sign_in: EventHandler<()>) -> Element {
    rsx! {
        section { class: "admin-card",
            h1 { "For the people who run Bear Down" }
            p {
                "You don't need an account to use Bear Down. "
                a { href: "/", "Go to this week's picks" }
                "."
            }
            button {
                r#type: "button",
                class: "admin-button admin-primary",
                onclick: move |_| on_sign_in.call(()),
                {SIGN_IN_LABEL}
            }
        }
    }
}

#[component]
fn Stopped(outcome: Outcome, on_sign_in: EventHandler<()>) -> Element {
    rsx! {
        SignInStopped {
            outcome,
            on_sign_in,
            on_leave: |()| go("/"),
            on_help: |()| go("/help#getting-help"),
            blocked: rsx! {
                "If you asked us to erase it, that is under way and can't be undone. If you didn't ask, "
                a { href: "/help#getting-help", "get help" }
                "."
            },
        }
    }
}

/// Signed in without access. It offers no way to ask for it, so nothing is
/// kept about them: that waits until Bear Down can delete an account
/// (`../../issues/delete-my-account.md`). The owner still gets their way in.
#[component]
fn NoAccess(me: Me, token: Token) -> Element {
    rsx! {
        section { class: "admin-card",
            h1 { "You don't have access to this page" }
            p {
                "It's for the people who run Bear Down. You signed in"
                if let Some(email) = &me.email {
                    " as "
                    strong { "{email}" }
                }
                ", and Bear Down kept nothing about you."
            }
            p {
                "If that's the wrong account, sign out and sign in with the right one. Otherwise, "
                a { href: "/", "go to this week's picks" }
                "."
            }
        }
        BecomeAdmin { app: APP, url: here(OWNER_PATH), token: token.0 }
    }
}

/// The admin's pages, one at a time under what is wrong right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tab {
    People,
    Flags,
    Visitors,
}

const TABS: [(&str, Tab); 3] = [
    ("People and access", Tab::People),
    ("Flags", Tab::Flags),
    ("Visitors", Tab::Visitors),
];

#[component]
fn Admin(me: Me, token: Token, live: Option<Live>) -> Element {
    let mut tab = use_signal(|| Tab::People);
    rsx! {
        Problems { live }
        WaitingNotice { waiting: me.waiting }
        // People and access shows these itself.
        if tab() != Tab::People {
            AdminChangesNotice { changes: me.admin_changes }
        }
        nav { class: "admin-tabs", aria_label: "Admin pages",
            for (name , this) in TABS {
                button {
                    key: "{name}",
                    r#type: "button",
                    class: "admin-button",
                    aria_pressed: if tab() == this { "true" } else { "false" },
                    onclick: move |_| tab.set(this),
                    "{name}"
                }
            }
        }
        match tab() {
            Tab::People => rsx! { PeopleAndAccess { url: here(ACCESS_PATH), token: token.0 } },
            Tab::Flags => rsx! { FlagsAdmin { url: here(FLAGS_PATH), token: token.0 } },
            Tab::Visitors => rsx! { visitors::Visitors { token } },
        }
    }
}

/// What is wrong with the live service right now, each with its fix.
#[component]
fn Problems(live: Option<Live>) -> Element {
    rsx! {
        section { class: "admin-problems", aria_label: "What is wrong right now",
            match live {
                None => rsx! {
                    p { class: "admin-quiet", role: "status", "Checking the live service…" }
                },
                Some(None) => rsx! {
                    h2 { "The live service didn't answer" }
                    p { "Reload the page. If it still says this, check the last deploy, then Cloudflare's status." }
                },
                Some(Some(problems)) if problems.is_empty() => rsx! {
                    p { class: "admin-well", role: "status", "Nothing is wrong right now." }
                },
                Some(Some(problems)) => rsx! {
                    h2 { {count(problems.len())} }
                    ul {
                        for Problem { key , what , fix } in problems {
                            li { key: "{key}",
                                strong { "{what}" }
                                p { "{fix}" }
                            }
                        }
                    }
                },
            }
        }
    }
}

fn count(problems: usize) -> String {
    match problems {
        1 => "1 thing is wrong right now".to_owned(),
        n => format!("{n} things are wrong right now"),
    }
}

#[cfg(test)]
mod tests;
