//! What an invite link opens. It says what accepting shares before anyone
//! can accept (CUED-007).

use cued_wire::Link;
use dioxus::prelude::*;

use crate::Route;
use crate::api::{Failed, use_api};
use crate::pages::partner::WhatIsShared;
use crate::parts::{Trouble, Waiting};
use crate::sharing::use_ours;

#[component]
pub fn Invite(link: ReadSignal<String>) -> Element {
    let api = use_api();
    let mut works = use_resource(move || {
        let link = Link { secret: link() };
        async move {
            let checked: Result<serde_json::Value, Failed> =
                api.post_for("/api/partner/invite/check", &link).await;
            checked.map(|_| ())
        }
    });
    rsx! {
        h1 { "Share with a partner" }
        match &*works.read() {
            None => rsx! { Waiting {} },
            Some(Err(failed)) => rsx! {
                Trouble { failed: failed.clone(), on_retry: move |()| works.restart() }
            },
            Some(Ok(())) => rsx! { Accept { link } },
        }
    }
}

#[component]
fn Accept(link: ReadSignal<String>) -> Element {
    let api = use_api();
    let ours = use_ours();
    let mut busy = use_signal(|| false);
    let mut failed = use_signal(|| None::<Failed>);
    let accept = use_callback(move |()| {
        if *busy.peek() {
            return;
        }
        busy.set(true);
        let link = Link {
            secret: link.peek().clone(),
        };
        spawn(async move {
            match api.post("/api/partner", &link).await {
                Ok(()) => {
                    ours.refresh.call(());
                    // The used link is no page to come back to.
                    navigator().replace(Route::Partner {});
                }
                Err(why) => failed.set(Some(why)),
            }
            busy.set(false);
        });
    });
    rsx! {
        p { "Whoever sent you this link wants to share with you on Cued. Accept only if you know who it was." }
        WhatIsShared { they: "They" }
        if let Some(failed) = failed() {
            Trouble { failed, on_retry: move |()| accept.call(()) }
        }
        div { class: "cued-actions",
            button { class: "cued-button cued-main", onclick: move |_| accept.call(()), "Accept and share" }
            Link { class: "cued-button", to: Route::Watchlist {}, "Not now" }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{html, text};

    #[test]
    fn cued_007_accepting_says_first_what_they_will_see() {
        let page = html(|| {
            let link = use_signal(|| "0af3".to_owned());
            rsx! { Accept { link } }
        });
        let words = text(&page);
        assert!(
            words.contains("everything you marked as watched"),
            "{words}"
        );
        assert!(words.contains("Accept and share Not now"), "{words}");
        assert!(!page.contains("0af3"), "the secret is not on the page");
    }
}
