//! What the page reports about itself waits for the scores (PERF-304).
//! Every count the page sends (`visits.rs`, exposures) goes through
//! [`send`], which holds it until the page has had its first answer about
//! the scores, [`LONGEST_MS`] have passed, or the fan leaves. So a slow or
//! dead telemetry route never takes the connection, or the phone's time,
//! that the first score needs.

use std::cell::RefCell;

use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};

/// Held no longer than this, so a page with no scores is still counted.
const LONGEST_MS: u32 = 10_000;

/// Counts held back, until the page is open for them.
#[derive(Debug, Default)]
struct Held {
    open: bool,
    waiting: Vec<(&'static str, String)>,
}

impl Held {
    /// The count to send now, or `None` when it was held.
    fn take(&mut self, path: &'static str, body: String) -> Option<(&'static str, String)> {
        if self.open {
            return Some((path, body));
        }
        self.waiting.push((path, body));
        None
    }

    /// Holds nothing from now on, and gives what was held, in order.
    fn open(&mut self) -> Vec<(&'static str, String)> {
        self.open = true;
        std::mem::take(&mut self.waiting)
    }
}

thread_local! {
    static HELD: RefCell<Held> = RefCell::new(Held::default());
}

/// Posts `body` to `path` once nothing more important is waiting.
pub fn send(path: &'static str, body: String) {
    if let Some((path, body)) = HELD.with(|h| h.borrow_mut().take(path, body)) {
        crate::post(path, &body);
    }
}

/// The first answer about the scores is in: sends what was held.
pub fn open() {
    for (path, body) in HELD.with(|h| h.borrow_mut().open()) {
        crate::post(path, &body);
    }
}

/// Sends what is held if the fan leaves first, or after [`LONGEST_MS`]. Call
/// it once.
pub async fn open_in_time() {
    if let Some(window) = web_sys::window() {
        let leave = Closure::<dyn FnMut()>::new(open).into_js_value();
        let leave: &JsValue = &leave;
        let _ = window.add_event_listener_with_callback("pagehide", leave.unchecked_ref());
    }
    crate::sleep_ms(LONGEST_MS).await;
    open();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_wait_until_the_page_is_open_for_them_and_none_is_lost() {
        let mut held = Held::default();
        assert_eq!(held.take("/api/visit", "1".into()), None);
        assert_eq!(held.take("/api/exposure", "2".into()), None);
        assert_eq!(
            held.open(),
            [("/api/visit", "1".into()), ("/api/exposure", "2".into())]
        );
        assert_eq!(
            held.take("/api/visit", "3".into()),
            Some(("/api/visit", "3".into()))
        );
        assert!(held.open().is_empty());
    }

    /// Only this file posts a count.
    #[test]
    fn every_count_goes_through_here() {
        for (file, source) in [
            ("visits.rs", include_str!("visits.rs")),
            ("main.rs", include_str!("main.rs")),
        ] {
            let direct = source
                .lines()
                .filter(|line| !line.contains("fn post("))
                .filter(|line| line.contains(" post(") || line.contains("::post("))
                .count();
            assert_eq!(direct, 0, "{file} posts past quiet::send");
        }
    }
}
