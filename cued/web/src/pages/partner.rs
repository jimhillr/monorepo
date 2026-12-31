//! Your partner: a link to invite one, or their lists and suggestions.

use cued_core::suggestion::Answer;
use cued_wire::{Answered, Card, Invited, PartnerLists, Sent, TheirTitle};
use dioxus::prelude::*;

use crate::api::{origin, use_api};
use crate::parts::{AddButton, Outcome, Row, Tap, TogetherNote, Trouble, Waiting, use_tap};
use crate::sharing::use_ours;
use crate::words;

#[component]
pub fn Partner() -> Element {
    let ours = use_ours();
    rsx! {
        h1 { "Partner" }
        match &*ours.now.read() {
            None => rsx! { Waiting {} },
            Some(Err(failed)) => rsx! {
                Trouble { failed: failed.clone(), on_retry: move |()| ours.refresh.call(()) }
            },
            Some(Ok(sharing)) => match sharing.since {
                Some(since) => rsx! {
                    p { class: "cued-quiet", "You have shared since {words::day(since)}." }
                    Theirs {}
                },
                None => rsx! { Alone { ends_ms: sharing.invite_ends_ms } },
            },
        }
    }
}

/// What two people see of each other. It stands before a link is made and
/// again before one is accepted.
#[component]
pub fn WhatIsShared(they: String) -> Element {
    rsx! {
        section { class: "cued-shared",
            h2 { "What you share" }
            p { "{they} will see:" }
            ul { class: "cued-points",
                li { "your whole watchlist, and what you add later" }
                li { "everything you marked as watched, down to the episode, and the day" }
            }
            p { "You will see the same of theirs. Neither of you can change the other's lists, and either of you can end it at any time." }
        }
    }
}

#[component]
fn Alone(ends_ms: Option<u64>) -> Element {
    let api = use_api();
    let ours = use_ours();
    // The link just made. It isn't kept anywhere, so leaving the page loses
    // it.
    let mut made = use_signal(|| None::<Invited>);
    let tap = use_tap(move |()| ours.refresh.call(()));
    let make = move |_| {
        let call = async move {
            made.set(Some(api.post_for("/api/partner/invite", &()).await?));
            Ok(())
        };
        // The link itself says it is ready, and nothing may float over it.
        tap.send(String::new(), call);
    };
    let cancel = move |_| {
        let call = async move {
            api.delete("/api/partner/invite").await?;
            made.set(None);
            Ok(())
        };
        tap.send("The link no longer works.".into(), call);
    };
    rsx! {
        p { "Share your list with one other person, such as the one you watch with. You make a link and send it to them yourself. Cued never asks for their address." }
        WhatIsShared { they: "Whoever accepts your link" }
        Outcome { tap }
        section { class: "cued-invite",
            h2 { "Your invite link" }
            if let Some(ends_ms) = ends_ms {
                if let Some(link) = made() {
                    TheLink { secret: link.secret }
                    p { "It works once, until {words::moment(ends_ms)}. Send it only to the person you mean: whoever opens it first can accept." }
                } else {
                    p { "You have a link that works until {words::moment(ends_ms)}. Cued keeps no copy of it. If you no longer have it, make a new one, and the old one stops working." }
                }
                div { class: "cued-actions",
                    button { class: "cued-button", onclick: make, "Make a new link" }
                    button { class: "cued-button", onclick: cancel, "Cancel the link" }
                }
            } else {
                p { "It works once, for 7 days, and you can cancel it." }
                div { class: "cued-actions",
                    button { class: "cued-button cued-main", onclick: make, "Make an invite link" }
                }
            }
        }
    }
}

#[component]
fn TheLink(secret: String) -> Element {
    let link = format!("{}/invite#{secret}", origin());
    let mut copied = use_signal(|| None::<bool>);
    let text = link.clone();
    rsx! {
        div { class: "cued-search",
            label { r#for: "cued-link", "Send this link" }
            input {
                id: "cued-link",
                readonly: true,
                value: "{link}",
                onmounted: move |input| async move {
                    let _ = input.set_focus(true).await;
                },
            }
            button {
                class: "cued-button cued-main",
                onclick: move |_| {
                    let text = text.clone();
                    async move { copied.set(Some(copy(&text).await)) }
                },
                "Copy"
            }
        }
        p { class: "cued-quiet", role: "status",
            match copied() {
                None => "",
                Some(true) => "Copied.",
                Some(false) => "It couldn't be copied. Select the link and copy it yourself.",
            }
        }
    }
}

/// Copies `text`, and answers whether it could.
#[cfg(target_arch = "wasm32")]
async fn copy(text: &str) -> bool {
    let Some(window) = web_sys::window() else {
        return false;
    };
    let written = window.navigator().clipboard().write_text(text);
    wasm_bindgen_futures::JsFuture::from(written).await.is_ok()
}

#[cfg(not(target_arch = "wasm32"))]
#[expect(clippy::unused_async, reason = "as the browser's")]
async fn copy(_text: &str) -> bool {
    false
}

#[component]
fn Theirs() -> Element {
    let api = use_api();
    let ours = use_ours();
    // Asked for again when the count in the header changes.
    let waiting = use_memo(move || ours.waiting());
    let mut lists = use_resource(move || {
        waiting.read();
        async move { api.get::<PartnerLists>("/api/partner/lists").await }
    });
    let tap = use_tap(move |()| {
        lists.restart();
        ours.refresh.call(());
    });
    rsx! {
        Outcome { tap }
        match &*lists.read() {
            None => rsx! { Waiting {} },
            Some(Err(failed)) => rsx! {
                Trouble { failed: failed.clone(), on_retry: move |()| lists.restart() }
            },
            Some(Ok(lists)) => rsx! { Lists { lists: lists.clone(), tap } },
        }
        EndSharing {}
    }
}

#[component]
fn Lists(lists: PartnerLists, tap: Tap) -> Element {
    let PartnerLists {
        offered,
        sent,
        watchlist,
        watched,
    } = lists;
    rsx! {
        if !offered.is_empty() {
            section { aria_labelledby: "cued-offered",
                h2 { id: "cued-offered", "Suggested to you" }
                ul { class: "cued-rows",
                    for card in offered {
                        Row { key: "{card.id}", card: card.clone(), line: words::kind_and_year(&card),
                            Offer { card: card.clone(), tap }
                        }
                    }
                }
            }
        }
        section { aria_labelledby: "cued-theirs",
            h2 { id: "cued-theirs", "Their watchlist" }
            if watchlist.is_empty() {
                p { "Nothing is on it yet." }
            }
            ul { class: "cued-rows",
                for title in watchlist {
                    TheirRow { key: "{title.card.id}", line: words::their_progress(&title), title, tap }
                }
            }
        }
        if !sent.is_empty() {
            section { aria_labelledby: "cued-sent",
                h2 { id: "cued-sent", "You suggested" }
                ul { class: "cued-rows",
                    for Sent { card, state } in sent {
                        Row { key: "{card.id}", card: card.clone(), line: words::kind_and_year(&card),
                            span { class: "cued-chip", {words::suggestion(state)} }
                        }
                    }
                }
            }
        }
        section { aria_labelledby: "cued-seen",
            h2 { id: "cued-seen", "What they watched" }
            if watched.is_empty() {
                p { "Nothing yet." }
            }
            ul { class: "cued-rows",
                for title in watched {
                    TheirRow { key: "{title.card.id}", line: words::their_history(&title), title, tap }
                }
            }
        }
    }
}

#[component]
fn TheirRow(title: TheirTitle, line: String, tap: Tap) -> Element {
    rsx! {
        Row { card: title.card.clone(), line,
            TogetherNote { together: title.together }
            AddButton { card: title.card.clone(), standing: title.yours, tap }
        }
    }
}

/// Accept or reject what a partner suggests.
#[component]
pub fn Offer(card: Card, tap: Tap) -> Element {
    let api = use_api();
    let id = card.id;
    let title = card.title;
    let send = {
        let title = title.clone();
        move |answer, done: &str| {
            let body = Answered { id, answer };
            let call = async move { api.post("/api/partner/suggestions/answer", &body).await };
            tap.send(format!("{done}: {title}."), call);
        }
    };
    let reject = send.clone();
    rsx! {
        button {
            class: "cued-button cued-main",
            aria_label: "Accept {title}",
            onclick: move |_| send(Answer::Accept, "On your watchlist"),
            "Accept"
        }
        button {
            class: "cued-button",
            aria_label: "Reject {title}",
            onclick: move |_| reject(Answer::Reject, "Rejected"),
            "Reject"
        }
    }
}

#[component]
fn EndSharing() -> Element {
    let api = use_api();
    let ours = use_ours();
    // Its own, since their lists are not to be asked for again.
    let tap = use_tap(move |()| ours.refresh.call(()));
    let mut sure = use_signal(|| false);
    let end = move |_| {
        let call = async move { api.delete("/api/partner").await };
        tap.send("You no longer share.".into(), call);
    };
    rsx! {
        section { class: "cued-end",
            h2 { "End sharing" }
            Outcome { tap }
            if sure() {
                p { "You both stop seeing each other's lists at once. Suggestions and together-only marks between you are deleted. You each keep your own list and what you watched." }
                div { class: "cued-actions",
                    button { class: "cued-button", onclick: end, "End sharing now" }
                    button { class: "cued-button", onclick: move |_| sure.set(false), "Keep sharing" }
                }
            } else {
                p { "Either of you can end it, without asking the other." }
                div { class: "cued-actions",
                    button { class: "cued-button", onclick: move |_| sure.set(true), "End sharing" }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use cued_core::Day;
    use cued_core::suggestion::State;
    use cued_wire::{Progress, Standing, Together};

    use super::*;
    use crate::testing::{black_sails, casino_royale, html, text};

    #[component]
    fn Shown(lists: PartnerLists) -> Element {
        let tap = use_tap(|()| {});
        rsx! { Lists { lists, tap } }
    }

    fn theirs(card: Card, yours: Standing, together: Together) -> TheirTitle {
        let show = card == black_sails();
        TheirTitle {
            card,
            progress: show.then_some(Progress {
                watched: 8,
                released: 38,
            }),
            on: Day::new(2026, 12, 31).ok(),
            yours,
            together,
        }
    }

    #[test]
    fn cued_007_making_a_link_says_first_what_they_will_see() {
        let page = text(&html(|| rsx! { Alone { ends_ms: None } }));
        let seen = page.find("everything you marked as watched");
        assert!(
            seen.is_some() && seen < page.find("Make an invite link"),
            "{page}"
        );
        assert!(page.contains("works once, for 7 days"), "{page}");
        let open = text(&html(
            || rsx! { Alone { ends_ms: Some(1_798_697_600_000) } },
        ));
        assert!(open.contains("Make a new link Cancel the link"), "{open}");
    }

    #[test]
    fn cued_010_each_title_of_theirs_has_add_or_says_you_have_it() {
        let page = html(|| {
            let together = Together {
                only: true,
                went_ahead: Day::new(2026, 12, 31).ok(),
            };
            let lists = PartnerLists {
                watchlist: vec![
                    theirs(casino_royale(), Standing::Neither, Together::default()),
                    theirs(black_sails(), Standing::Listed, together),
                ],
                ..PartnerLists::default()
            };
            rsx! { Shown { lists } }
        });
        let words = text(&page);
        assert!(words.contains("Casino Royale Movie, 2006 Add"), "{words}");
        let show = "Black Sails Show, 2014. 8 of 38 episodes watched Together only Your partner went ahead on Dec 31, 2026 On your list";
        assert!(words.contains(show), "{words}");
        assert!(page.contains("Add Casino Royale (Movie, 2006) to your watchlist"));
    }

    #[test]
    fn cued_011_a_suggestion_has_accept_and_reject_and_its_sender_sees_how_it_stands() {
        let page = text(&html(|| {
            let lists = PartnerLists {
                offered: vec![casino_royale()],
                sent: vec![Sent {
                    card: black_sails(),
                    state: State::Rejected,
                }],
                ..PartnerLists::default()
            };
            rsx! { Shown { lists } }
        }));
        assert!(
            page.contains("Casino Royale Movie, 2006 Accept Reject"),
            "{page}"
        );
        assert!(page.contains("Black Sails Show, 2014 Rejected"), "{page}");
    }
}
