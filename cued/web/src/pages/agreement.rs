//! What everyone reads and agrees to before Cued keeps anything new for
//! them (CUED-015), at their first visit and again when it changes.

use cued_wire::{Agree, Agreement};
use dioxus::prelude::*;

use crate::Route;
use crate::api::{Failed, use_api};
use crate::parts::{Trouble, Waiting};

/// Their pages, once they agreed. Account always opens: seeing, downloading
/// and deleting what Cued has never waits for an agreement.
#[component]
pub fn Agreed(children: Element) -> Element {
    let api = use_api();
    let mut shown =
        use_resource(move || async move { api.get::<Agreement>("/api/agreement").await });
    // They agreed to an older one and only want to look for now.
    let mut looking = use_signal(|| false);
    if matches!(use_route::<Route>(), Route::Account {}) || looking() {
        return children;
    }
    match &*shown.read() {
        None => rsx! { Waiting {} },
        Some(Err(failed)) => rsx! {
            Trouble { failed: failed.clone(), on_retry: move |()| shown.restart() }
        },
        Some(Ok(agreement)) if agreement.agreed == Some(agreement.version) => children,
        Some(Ok(agreement)) => rsx! {
            ToAgree {
                agreement: agreement.clone(),
                on_agreed: move |()| shown.restart(),
                on_look: move |()| looking.set(true),
            }
        },
    }
}

#[component]
fn ToAgree(
    agreement: Agreement,
    on_agreed: EventHandler<()>,
    on_look: EventHandler<()>,
) -> Element {
    let api = use_api();
    let mut trouble = use_signal(|| None::<Failed>);
    let version = agreement.version;
    let agree = move |()| {
        spawn(async move {
            match api.post("/api/agreement", &Agree { version }).await {
                Ok(()) => on_agreed.call(()),
                Err(failed) => trouble.set(Some(failed)),
            }
        });
    };
    let again = agreement.agreed.is_some();
    rsx! {
        section {
            h1 { if again { "What you agree to has changed" } else { "Before you start" } }
            if again {
                p { "{agreement.changed} Read it and agree to keep adding to your lists." }
            } else {
                p { "Read what you agree to by using Cued." }
            }
            ul { class: "cued-points",
                for point in &agreement.points {
                    li { "{point}" }
                }
            }
            p {
                a { href: "/privacy", "What Cued keeps, and why" }
            }
            if let Some(failed) = trouble() {
                Trouble { failed, on_retry: agree }
            }
            div { class: "cued-actions",
                button { class: "cued-button cued-main", onclick: move |_| agree(()), "I agree" }
                if again {
                    button { class: "cued-button", onclick: move |_| on_look.call(()), "Just look for now" }
                }
            }
            p { class: "cued-quiet",
                if again {
                    "You can still see, download and delete everything without agreeing."
                } else {
                    "If you don't agree, sign out. Cued has kept nothing about you."
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{html, text};

    fn page(agreed: Option<u32>) -> Element {
        let agreement = Agreement {
            version: 2,
            changed: "Point 2 is new.".into(),
            points: vec!["You are 18 or older.".into(), "It is free.".into()],
            agreed,
        };
        rsx! { ToAgree { agreement, on_agreed: |()| (), on_look: |()| () } }
    }

    #[test]
    fn cued_015_the_first_visit_shows_every_point_before_anything_is_kept() {
        let words = text(&html(|| page(None)));
        for said in ["Before you start", "18 or older", "It is free", "I agree"] {
            assert!(words.contains(said), "{said}: {words}");
        }
        assert!(!words.contains("Just look"), "{words}");
    }

    #[test]
    fn a_changed_agreement_says_what_changed_and_lets_them_look() {
        let words = text(&html(|| page(Some(1))));
        for said in ["has changed", "Point 2 is new.", "Just look for now"] {
            assert!(words.contains(said), "{said}: {words}");
        }
    }
}
