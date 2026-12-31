//! The grown-up check: a short question a young child can't answer, asked
//! in the native app before sign-in, a grown-ups' page, a page whose form
//! sends something, or a link out (sparkhill decision 0009, "What differs,
//! and why"). Apple's Kids category asks for one
//! ([guideline 1.3](https://developer.apple.com/app-store/review/guidelines/#kids-category),
//! [its examples](https://developer.apple.com/app-store/kids-apps/): a sum, a
//! question to answer). The website has none.
//!
//! **It is not consent**, and says nothing about who answered: that stays
//! with sign-in and decision 0006. No answer is kept anywhere.
//!
//! **It asks once per visit.** Answered for a page, it stays answered while
//! they are on the grown-ups' pages, in memory only, and is forgotten once
//! a page a learner practices on opens. Someone who has just signed in
//! isn't asked either: a password says more than a sum. Answered for a sign-in
//! or a link on any other page, it counts for that one press.
//!
//! It is one dialog, [`GrownUpCheck`], which the shell draws. The question
//! is written in words and answered by typing, so it needs no hearing, no
//! color and no aim, and a screen reader says each new one.

use super::links::Window;
use crate::Route;
use crate::components::focus_trap;
use dioxus::prelude::*;
use std::hash::{BuildHasher, RandomState};
use tokio::sync::oneshot;

/// Has the window remember what has focus, and give it back (`run.js`).
const KEEP_FOCUS: &str = "window.blueEelFocus.keep();";
const GIVE_FOCUS_BACK: &str = "window.blueEelFocus.giveBack();";

/// Who a page is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum For {
    /// A learner: the practice, and the way into it and out of it.
    Learners,
    /// Anyone: it only says something, or changes this device's practice.
    Anyone,
    /// A grown-up: about an account, or its form sends something.
    GrownUps,
}

/// Who `route` is for. A page nobody listed here, such as a new one, is for
/// grown-ups: asked once too often, never once too little.
fn who(route: &Route) -> For {
    match route {
        Route::Home {}
        | Route::Letter {}
        | Route::Word {}
        | Route::Capital {}
        | Route::Congratulations {} => For::Learners,
        Route::PracticeSettings {}
        | Route::Help { .. }
        | Route::Privacy {}
        | Route::Money {}
        | Route::NotFound { .. } => For::Anyone,
        _ => For::GrownUps,
    }
}

/// The app's grown-up check, for as long as it is open.
#[derive(Clone, Copy)]
pub struct Check {
    /// Whether a grown-up answered, or signed in, on this visit to the
    /// grown-ups' pages.
    passed: Signal<bool>,
    /// The sign-in or link waiting for an answer.
    waiting: Signal<Option<oneshot::Sender<bool>>>,
}

impl Check {
    fn new() -> Self {
        Self {
            passed: Signal::new_in_scope(false, ScopeId::ROOT),
            waiting: Signal::new_in_scope(None, ScopeId::ROOT),
        }
    }

    /// Asks before a sign-in or a link, and says whether to go on. One
    /// still waiting gives way to this one, and doesn't.
    pub async fn passes(mut self) -> bool {
        if *self.passed.peek() {
            return true;
        }
        let (answer, answered) = oneshot::channel();
        self.waiting.set(Some(answer));
        answered.await.unwrap_or(false)
    }

    /// The app is loaded again: `signed_in` when a sign-in did it. Nothing
    /// asked before still waits.
    pub fn starts_again(mut self, signed_in: bool) {
        self.waiting.set(None);
        self.passed.set(signed_in);
    }

    /// Answers no for a press that waits, and says whether one did.
    pub fn gives_up(mut self) -> bool {
        let press = self.waiting.write().take();
        press.is_some_and(|press| press.send(false).is_ok())
    }

    /// Answers what waits, a press or the page `asked_by_page`.
    fn answer(mut self, yes: bool, asked_by_page: bool) {
        let press = self.waiting.write().take();
        if let Some(press) = press {
            // Nobody listens any more once the app is loaded again.
            let _ = press.send(yes);
        } else if yes {
            self.passed.set(true);
        } else if asked_by_page {
            let nav = navigator();
            if nav.can_go_back() {
                nav.go_back();
            } else {
                nav.replace(Route::Home {});
            }
        }
    }
}

/// The app's check, made once.
pub fn use_check() -> Check {
    use_hook(|| provide_context(Check::new()))
}

/// Whether the page `route` waits for the check, called once by the shell.
/// Never where only the shell is drawn, with no app around it: a test.
/// `in_the_way` is when something else has the page's place.
pub fn use_page_waits(route: Route, in_the_way: bool) -> bool {
    let check = try_use_context::<Check>();
    // The page before, on this load of the app. The start page a load
    // opens isn't someone going back to practice.
    let mut before = use_hook(|| CopyValue::new(None::<Route>));
    let waits =
        !in_the_way && who(&route) == For::GrownUps && check.is_some_and(|check| !(check.passed)());
    use_effect(use_reactive!(|route| {
        let moved = before
            .replace(Some(route.clone()))
            .is_some_and(|b| b != route);
        if moved
            && who(&route) == For::Learners
            && let Some(mut check) = check
        {
            check.passed.set(false);
        }
    }));
    waits
}

/// One question: two numbers to multiply.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Sum(u64, u64);

impl Sum {
    /// A new one, never `last`. Each number is 6 to 9: the times tables
    /// learned last, and never answered by counting.
    fn new(last: Option<Sum>) -> Sum {
        loop {
            let random = RandomState::new().hash_one(0);
            let sum = Sum(6 + random % 4, 6 + (random >> 8) % 4);
            if Some(sum) != last {
                return sum;
            }
        }
    }

    fn is(self, answer: &str) -> bool {
        answer.trim().parse() == Ok(self.0 * self.1)
    }
}

/// The dialog, while a press or the page (`page_waits`) waits for it. The
/// shell draws it, over everything else.
#[component]
pub fn GrownUpCheck(page_waits: bool) -> Element {
    let Some(check) = try_use_context::<Check>() else {
        return rsx! {};
    };
    let pressed = check.waiting.read().is_some();
    if !page_waits && !pressed {
        return rsx! {};
    }
    rsx! {
        Asking { on_answer: move |yes| check.answer(yes, page_waits) }
    }
}

/// The question itself. Drawn anew each time, so nothing of the last one
/// is left.
#[component]
fn Asking(on_answer: EventHandler<bool>) -> Element {
    let mut sum = use_signal(|| Sum::new(None));
    let mut missed = use_signal(|| false);
    let mut typed = use_signal(String::new);
    // None where a page is drawn with no window: a test.
    let window = try_use_context::<Window>();
    let give_back = window.clone();
    use_drop(move || {
        if let Some(window) = give_back {
            window.0.eval(GIVE_FOCUS_BACK.to_owned());
        }
    });
    let Sum(a, b) = sum();
    rsx! {
        div { class: "drawer-backdrop setup-backdrop" }
        div {
            role: "dialog",
            aria_modal: "true",
            aria_labelledby: "grown-up-check-title",
            aria_describedby: "grown-up-check-why",
            "data-trap": "grown-up-check",
            class: "setup-prompt grown-up-check",
            tabindex: "-1",
            onkeydown: move |e| focus_trap::on_key(&e, "grown-up-check", || on_answer.call(false)),
            h2 { id: "grown-up-check-title", class: "eel-title eel-title-5 eel-end-8",
                // For a child who can't read yet.
                span { aria_hidden: "true", "👪 " }
                "Ask a grown-up"
            }
            p { id: "grown-up-check-why", class: "eel-plain eel-end-12",
                "This part of Blue Eel is for grown-ups. Answer the question to go on."
            }
            form {
                class: "eel-stack eel-gap-14",
                onsubmit: move |e: FormEvent| {
                    e.prevent_default();
                    if sum().is(&typed()) {
                        on_answer.call(true);
                    } else {
                        missed.set(true);
                        sum.set(Sum::new(Some(sum())));
                        typed.set(String::new());
                    }
                },
                // Names the field, and is said again when it changes.
                p { id: "grown-up-check-question", class: "eel-plain eel-strong", role: "status",
                    if missed() {
                        "That isn't it. Try this one. "
                    }
                    "What is {a} times {b}?"
                }
                input {
                    r#type: "text",
                    name: "grown-up-check",
                    inputmode: "numeric",
                    autocomplete: "off",
                    maxlength: 4,
                    aria_labelledby: "grown-up-check-question",
                    value: "{typed}",
                    class: "eel-input eel-input-2 eel-input-wide",
                    oninput: move |e| typed.set(e.value()),
                    onmounted: move |e| {
                        let window = window.clone();
                        async move {
                            if let Some(window) = window {
                                let _ = window.0.eval(KEEP_FOCUS.to_owned()).await;
                            }
                            let _ = e.set_focus(true).await;
                        }
                    },
                }
                div { class: "eel-row eel-gap-10",
                    button {
                        r#type: "submit",
                        class: "eel-button-edge eel-button-edge-2 eel-button-edge-filled",
                        "Go on"
                    }
                    button {
                        r#type: "button",
                        class: "eel-button-edge eel-button-edge-2",
                        onclick: move |_| on_answer.call(false),
                        "Go back"
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_learner_never_meets_it_and_everything_that_sends_does() {
        let who = |path: &str| who(&path.parse::<Route>().unwrap());
        for path in ["/", "/letter", "/word", "/capital", "/congratulations"] {
            assert_eq!(who(path), For::Learners, "{path}");
        }
        // SPRK-035: these need no connection and no grown-up.
        for path in ["/settings", "/help", "/privacy", "/money", "/nope"] {
            assert_eq!(who(path), For::Anyone, "{path}");
        }
        for path in [
            "/sign-in",
            "/grown-ups",
            "/learners",
            "/join",
            "/ask",
            "/send-feedback",
            "/support/0123abcd",
            "/questions",
            "/agent-access#K7QF-92MP",
        ] {
            assert_eq!(who(path), For::GrownUps, "{path}");
        }
    }

    #[test]
    fn a_miss_brings_a_different_question() {
        let mut last = Sum::new(None);
        for _ in 0..200 {
            let next = Sum::new(Some(last));
            assert_ne!(next, last);
            assert!((6..=9).contains(&next.0) && (6..=9).contains(&next.1));
            last = next;
        }
    }

    #[test]
    fn only_the_right_number_is_an_answer() {
        for right in ["56", " 56 ", "056"] {
            assert!(Sum(7, 8).is(right), "{right:?}");
        }
        for wrong in ["", "15", "78", "7 8", "-56", "fifty-six"] {
            assert!(!Sum(7, 8).is(wrong), "{wrong:?}");
        }
    }
}
