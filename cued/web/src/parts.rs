//! Pieces more than one page uses.

use cued_wire::{Add, Card, Mark, Marked, Standing, Together};
use design_system_dioxus::{Icon, IconName, SIGN_IN_LABEL};
use dioxus::prelude::*;

use crate::Route;
use crate::api::{Api, Failed, use_api};
use crate::session::use_sign;
use crate::words;

/// What a page asked the Worker for, once it is here.
#[component]
pub fn Waiting() -> Element {
    rsx! { p { class: "cued-quiet", role: "status", "Loading…" } }
}

/// Why it didn't come, and what to do about it.
#[component]
pub fn Trouble(failed: Failed, on_retry: EventHandler<()>) -> Element {
    let sign = use_sign();
    match failed {
        Failed::SignedOut => rsx! {
            div { class: "cued-trouble", role: "alert",
                p { "Your sign-in has ended. Sign in again to see your lists." }
                button { class: "cued-button cued-main", onclick: move |_| sign.sign_in.call(()), {SIGN_IN_LABEL} }
            }
        },
        Failed::Said(words) => rsx! {
            div { class: "cued-trouble", role: "alert",
                p { "{words}" }
                button { class: "cued-button", onclick: move |_| on_retry.call(()), "Try again" }
            }
        },
    }
}

/// One title in a list: its name, which opens it, a line about it, and
/// buttons.
#[component]
pub fn Row(card: Card, line: String, #[props(default)] children: Element) -> Element {
    rsx! {
        li { class: "cued-row",
            div { class: "cued-row-words",
                Link { class: "cued-row-title", to: Route::Title { id: card.id }, "{card.title}" }
                p { class: "cued-quiet", "{line}" }
            }
            div { class: "cued-row-buttons", {children} }
        }
    }
}

/// What two partners said about watching a title together.
#[component]
pub fn TogetherNote(together: Together) -> Element {
    rsx! {
        if together.only {
            span { class: "cued-chip", "Together only" }
        }
        if let Some(on) = together.went_ahead {
            span { class: "cued-chip", "Your partner went ahead on {words::day(on)}" }
        }
    }
}

/// Something that is ticked, or not.
#[component]
pub fn Tick(
    label: String,
    ticked: bool,
    #[props(default)] disabled: bool,
    on_tap: EventHandler<bool>,
    children: Element,
) -> Element {
    rsx! {
        button {
            class: "cued-tick",
            role: "checkbox",
            aria_checked: "{ticked}",
            aria_label: "{label}",
            disabled,
            onclick: move |_| on_tap.call(!ticked),
            span { class: "cued-box", aria_hidden: "true",
                if ticked {
                    Icon { name: IconName::Check }
                }
            }
            {children}
        }
    }
}

/// What the last tap did, and what went wrong with it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Said {
    pub words: String,
    pub failed: bool,
    /// Takes the tap back.
    pub undo: Option<Mark>,
    /// Nothing is recorded yet: the title is together-only. This goes
    /// ahead, and then says these words.
    pub ask: Option<(Mark, String)>,
}

const TOGETHER_ONLY: &str = "You and your partner keep this to watch together. Mark it as watched anyway? Your partner will see that you did.";

/// Sends what a person tapped, one tap at a time, then `after` it. While
/// one is on its way another does nothing.
#[derive(Clone, Copy, PartialEq)]
pub struct Tap {
    api: Api,
    busy: Signal<bool>,
    said: Signal<Said>,
    after: Callback<()>,
}

pub fn use_tap(after: impl FnMut(()) + 'static) -> Tap {
    Tap {
        api: use_api(),
        busy: use_signal(|| false),
        said: use_signal(Said::default),
        after: use_callback(after),
    }
}

impl Tap {
    /// Sends something and says `words` once it is done.
    pub fn send<F>(self, words: String, call: F)
    where
        F: Future<Output = Result<(), Failed>> + 'static,
    {
        self.send_mark(words, None, async { call.await.map(|()| Marked::Done) });
    }

    fn send_mark<F>(mut self, words: String, mark: Option<Mark>, call: F)
    where
        F: Future<Output = Result<Marked, Failed>> + 'static,
    {
        if *self.busy.peek() {
            return;
        }
        self.busy.set(true);
        spawn(async move {
            let said = match call.await {
                Ok(Marked::Done) => Said {
                    words,
                    undo: mark.filter(|mark| mark.watched).map(|mark| Mark {
                        watched: false,
                        go_ahead: false,
                        ..mark
                    }),
                    ..Said::default()
                },
                Ok(Marked::TogetherOnly) => Said {
                    words: TOGETHER_ONLY.into(),
                    ask: mark.map(|mark| {
                        let go_ahead = true;
                        (Mark { go_ahead, ..mark }, words)
                    }),
                    ..Said::default()
                },
                Err(failed) => Said {
                    words: match failed {
                        Failed::SignedOut => "Your sign-in has ended. Sign in again.".into(),
                        Failed::Said(words) => words,
                    },
                    failed: true,
                    ..Said::default()
                },
            };
            self.said.set(said);
            self.busy.set(false);
            self.after.call(());
        });
    }

    pub fn add(self, card: &Card) {
        let add = Add { id: card.id };
        let words = format!("On your watchlist: {}.", card.title);
        let call = async move { self.api.post("/api/watchlist", &add).await };
        self.send(words, call);
    }

    pub fn remove(self, card: &Card) {
        let path = format!("/api/watchlist/{}", card.id);
        let words = format!("Off your watchlist: {}.", card.title);
        let call = async move { self.api.delete(&path).await };
        self.send(words, call);
    }

    /// `words` says what the mark does.
    pub fn mark(self, mark: Mark, words: String) {
        let call = async move { self.api.post_for("/api/watched", &mark).await };
        self.send_mark(words, Some(mark), call);
    }
}

/// What the last tap did, read out as it changes. It floats over the foot of
/// the screen, so the ticks under a thumb never move.
#[component]
pub fn Outcome(tap: Tap) -> Element {
    let said = tap.said.read().clone();
    let mut shown = tap.said;
    if let Some((mark, words)) = said.ask {
        return rsx! {
            div {
                class: "cued-said cued-ask",
                role: "alertdialog",
                aria_labelledby: "cued-ask",
                p { id: "cued-ask", "{said.words}" }
                button {
                    class: "cued-button",
                    // So a keyboard or a screen reader starts at the answer
                    // that changes nothing.
                    onmounted: move |button| async move {
                        let _ = button.set_focus(true).await;
                    },
                    onclick: move |_| shown.set(Said::default()),
                    "Cancel"
                }
                button {
                    class: "cued-button",
                    onclick: move |_| tap.mark(mark, words.clone()),
                    "Mark it anyway"
                }
            }
        };
    }
    rsx! {
        div {
            class: if said.failed { "cued-said cued-said-failed" } else { "cued-said" },
            role: "status",
            if !said.words.is_empty() {
                p { "{said.words}" }
                if let Some(undo) = said.undo {
                    button {
                        class: "cued-button",
                        onclick: move |_| tap.mark(undo, "Undone.".into()),
                        "Undo"
                    }
                }
                button {
                    class: "cued-button",
                    aria_label: "Close this message",
                    onclick: move |_| shown.set(Said::default()),
                    "Close"
                }
            }
        }
    }
}

/// Adds a title they haven't added yet, or says where it already is.
#[component]
pub fn AddButton(card: Card, standing: Standing, tap: Tap) -> Element {
    match standing {
        Standing::Neither => {}
        Standing::Listed => return rsx! { span { class: "cued-chip", "On your list" } },
        Standing::Watched => return rsx! { span { class: "cued-chip", "Watched" } },
    }
    let label = format!(
        "Add {} ({}) to your watchlist",
        card.title,
        words::kind_and_year(&card)
    );
    rsx! {
        button {
            class: "cued-button",
            aria_label: "{label}",
            onclick: move |_| tap.add(&card),
            "Add"
        }
    }
}
