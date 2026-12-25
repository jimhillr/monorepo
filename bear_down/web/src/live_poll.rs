//! When the page asks for live scores (BEAR-015): at once when it opens,
//! quickly again if that first ask fails, and only once it has a first
//! answer at the pace the file names (15 seconds while a game is on). A tab
//! that opens hidden, or comes back after a while, asks the moment it is
//! seen. [`Pace`] is pure and tested natively; `main.rs` does the reading.

use std::cell::RefCell;

use js_sys::{Array, Function, Promise};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;

/// Waits before asking again, in seconds, while there is no first answer.
/// The third outlasts the 10 seconds the network rule blocks an address
/// that sent too many requests (`infra`, `rate_limit.rs`), which reads here
/// as any failed ask. With the odds that is within the 6 calls a minute one
/// pass gets (`bear_down/live/src/gate.rs`).
const EAGER_RETRY_SECONDS: [u32; 3] = [1, 3, 15];
/// The first failed ask after an answer waits this long, for the same
/// reason: the scores on screen are Delayed by then, not yet hidden.
const FIRST_RETRY_SECONDS: u32 = 15;
/// Any other failed ask waits this long.
const RETRY_SECONDS: u32 = 60;
/// How often a hidden or offline page looks again, should the browser never
/// say that it is back.
const HIDDEN_SECONDS: u32 = 15;

/// Why an ask got no scores.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Miss {
    /// The Worker refused the pass (403).
    Refused,
    /// The Worker said we ask too often (429).
    SlowDown,
    Other(String),
}

impl Miss {
    /// Why, in a few words a fan can read out.
    pub fn code(&self) -> &str {
        match self {
            Self::Refused => "pass refused",
            Self::SlowDown => "slow down",
            Self::Other(why) => why,
        }
    }
}

/// How long to wait after each ask.
#[derive(Debug, Default)]
pub struct Pace {
    /// Whether the page has had an answer yet.
    answered: bool,
    /// Eager retries used.
    eager: usize,
    /// Asks failed since the last answer.
    missed: bool,
}

impl Pace {
    /// The pace of a page that opened with the scores the tab kept
    /// (`kept.rs`): it has had its first answer.
    pub fn resumed() -> Self {
        Self {
            answered: true,
            ..Self::default()
        }
    }

    /// Seconds to wait after an ask that was answered with a poll hint, or
    /// missed. A "slow down" is never met with a quick retry.
    pub fn after(&mut self, ask: &Result<u32, Miss>) -> u32 {
        match ask {
            Ok(hint) => {
                self.answered = true;
                self.missed = false;
                *hint
            }
            Err(Miss::SlowDown) => {
                self.eager = EAGER_RETRY_SECONDS.len();
                self.missed = true;
                RETRY_SECONDS
            }
            Err(_) if self.answered => {
                if std::mem::replace(&mut self.missed, true) {
                    RETRY_SECONDS
                } else {
                    FIRST_RETRY_SECONDS
                }
            }
            Err(_) => {
                let wait = EAGER_RETRY_SECONDS.get(self.eager).copied();
                self.eager += 1;
                wait.unwrap_or(RETRY_SECONDS)
            }
        }
    }
}

thread_local! {
    /// Ends the current [`rest`] or [`until_seen`] when the page comes back.
    static WAKE: RefCell<Option<Function>> = const { RefCell::new(None) };
}

/// Ends the current wait to look again: a [`rest`] goes on until its clock
/// is over, a [`poked`] returns.
pub fn poke() {
    if let Some(resolve) = WAKE.with(|w| w.borrow_mut().take()) {
        let _ = resolve.call1(&JsValue::NULL, &JsValue::FALSE);
    }
}

/// Whether the tab is visible and the browser online.
pub fn seen() -> bool {
    let Some(window) = web_sys::window() else {
        return false;
    };
    let visible = window.document().is_some_and(|d| !d.hidden());
    visible && window.navigator().on_line()
}

/// Whether the page is on screen but the browser says it is offline, which
/// stops the asks.
pub fn offline() -> bool {
    web_sys::window()
        .is_some_and(|w| !w.navigator().on_line() && w.document().is_some_and(|d| !d.hidden()))
}

/// Listens, for the page's life, for the tab being shown and the browser
/// coming back online. Call it once.
pub fn listen() {
    let Some(window) = web_sys::window() else {
        return;
    };
    let wake = Closure::<dyn FnMut()>::new(|| {
        if seen() {
            poke();
        }
    })
    .into_js_value();
    let wake: &Function = wake.unchecked_ref();
    if let Some(document) = window.document() {
        let _ = document.add_event_listener_with_callback("visibilitychange", wake);
    }
    let _ = window.add_event_listener_with_callback("online", wake);
}

/// Resolves to `true` after `seconds`.
fn timer(seconds: u32) -> Promise {
    let ms = i32::try_from(seconds.saturating_mul(1000)).unwrap_or(i32::MAX);
    Promise::new(&mut |resolve, _| {
        if let Some(window) = web_sys::window() {
            let args = Array::of1(&JsValue::TRUE);
            let _ = window.set_timeout_with_callback_and_timeout_and_arguments(&resolve, ms, &args);
        }
    })
}

/// Waits for `timer` or for the page to come back; `true` if it was the timer.
async fn timer_or_wake(timer: &Promise) -> bool {
    let wake = Promise::new(&mut |resolve, _| WAKE.with(|w| *w.borrow_mut() = Some(resolve)));
    JsFuture::from(Promise::race(&Array::of2(timer, &wake)))
        .await
        .is_ok_and(|v| v.is_truthy())
}

/// Waits for a [`poke`], or `seconds` at most.
pub async fn poked(seconds: u32) {
    timer_or_wake(&timer(seconds)).await;
}

/// Waits until the page is visible and online, returning at once if it is.
pub async fn until_seen() {
    while !seen() {
        timer_or_wake(&timer(HIDDEN_SECONDS)).await;
    }
}

/// Waits `seconds`. A phone stops a page's timers while it sleeps, so when
/// the page comes back the wait ends if the clock says it is over.
pub async fn rest(seconds: u32) {
    let until = js_sys::Date::now() + f64::from(seconds) * 1000.0;
    let timer = timer(seconds);
    while !timer_or_wake(&timer).await {
        if js_sys::Date::now() >= until {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn failed() -> Result<u32, Miss> {
        Err(Miss::Other("no network".to_string()))
    }

    #[test]
    fn the_first_answer_starts_the_files_own_pace() {
        let mut pace = Pace::default();
        assert_eq!(pace.after(&Ok(15)), 15);
        assert_eq!(pace.after(&Ok(3600)), 3600);
    }

    #[test]
    fn a_missed_first_ask_is_tried_again_quickly_but_only_three_times() {
        let mut pace = Pace::default();
        assert_eq!(pace.after(&failed()), 1);
        assert_eq!(pace.after(&Err(Miss::Refused)), 3);
        assert_eq!(pace.after(&failed()), 15);
        assert_eq!(pace.after(&failed()), 60);
        assert_eq!(pace.after(&Ok(15)), 15);
    }

    #[test]
    fn after_an_answer_one_miss_is_tried_again_soon_then_each_minute() {
        let mut pace = Pace::default();
        assert_eq!(pace.after(&Ok(15)), 15);
        for mut pace in [pace, Pace::resumed()] {
            assert_eq!(pace.after(&failed()), 15);
            assert_eq!(pace.after(&failed()), 60);
            assert_eq!(pace.after(&Ok(15)), 15);
            assert_eq!(pace.after(&failed()), 15);
            assert_eq!(pace.after(&Err(Miss::SlowDown)), 60);
        }
    }

    #[test]
    fn slow_down_is_never_met_with_a_quick_retry() {
        let mut pace = Pace::default();
        assert_eq!(pace.after(&Err(Miss::SlowDown)), 60);
        assert_eq!(pace.after(&failed()), 60);
    }

    /// The page shows these to a fan, so they are never empty.
    #[test]
    fn every_miss_has_a_code_to_read_out() {
        assert_eq!(Miss::Refused.code(), "pass refused");
        assert_eq!(Miss::SlowDown.code(), "slow down");
        assert_eq!(Miss::Other("check 300030".into()).code(), "check 300030");
    }
}
