//! Pushed live scores (BEAR-015, cost decision 0006 point 5). When the live
//! file offers push, the page opens one WebSocket to the live Worker, which
//! sends the file after each poll of its source. Asking for the file
//! (`live_poll.rs`) stays the fallback: a socket that fails costs a fan
//! nothing, since the page goes back to asking at once.
//!
//! [`Line`] decides when to open one and is pure, tested natively;
//! [`watch`] holds the socket. The page never sends anything on it.

use std::cell::RefCell;
use std::rc::Rc;

use js_sys::Array;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};

use crate::live::{self, Feed};
use crate::live_poll::{self, Miss};

/// The subprotocol the Worker answers with (`bear_down/live/src/push.rs`);
/// the site pass is offered beside it.
const PROTOCOL: &str = "bear-down-live.1";
/// A socket that fails this often in a row leaves the page asking.
const FAILURES: u8 = 2;
/// How long the page then asks before it tries a socket again.
const FALLBACK_MS: f64 = 30.0 * 60_000.0;
/// The least and the most a page waits before it opens a socket again,
/// picked at random, so a deploy that drops every fan's socket at once
/// isn't met by all of them in the same second.
const REOPEN_MS: (f64, f64) = (1_000.0, 10_000.0);
/// The same after a socket that never brought a file. The page asks for the
/// file meanwhile.
const RETRY_MS: (f64, f64) = (10_000.0, 20_000.0);
/// The first file comes as the socket opens; without it by now, it failed.
const FIRST_FILE_MS: f64 = 10_000.0;
/// A file comes about every 15 seconds; past this the socket is dead, as
/// when a phone changes network without closing it.
const SILENT_MS: f64 = 45_000.0;
/// A tab hidden this long closes its socket. A glance at another tab
/// doesn't, so it spends none of the client's connects for the hour.
const HIDDEN_MS: f64 = 30_000.0;
/// How often [`watch`] looks at the clock, in seconds.
const LOOK_SECONDS: u32 = 5;

/// How a socket ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// The last file offered no more push: nothing is on. Ask again in this
    /// many seconds, as that file says.
    Done(u32),
    /// The tab was hidden or the browser went offline.
    Hidden,
    /// It closed, went silent or never opened; `served` if it brought a file.
    Dropped { served: bool },
}

/// What the page does next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Next {
    /// Ask for the file now.
    Ask,
    /// Wait this many seconds first.
    Wait(u32),
}

/// When the page may open a socket.
#[derive(Debug, Default)]
pub struct Line {
    /// The latest file offers push to this page.
    offered: bool,
    /// Sockets in a row that brought no file.
    failures: u8,
    /// Not before this time, in milliseconds since 1970.
    not_before: f64,
}

/// A point of `range` picked by `random`, 0 to 1.
fn pick((least, most): (f64, f64), random: f64) -> f64 {
    least + (most - least) * random.clamp(0.0, 1.0)
}

impl Line {
    /// The page asked for the file and it does, or doesn't, offer push.
    pub fn on_file(&mut self, offered: bool) {
        self.offered = offered;
    }

    /// Whether to open a socket at `now_ms` rather than ask.
    pub fn due(&self, now_ms: f64) -> bool {
        self.offered && now_ms >= self.not_before
    }

    /// A socket ended at `now_ms`; `random` is from 0 to 1.
    pub fn after(&mut self, end: End, now_ms: f64, random: f64) -> Next {
        match end {
            End::Done(seconds) => {
                self.offered = false;
                self.failures = 0;
                Next::Wait(seconds)
            }
            End::Hidden => {
                // Much may have changed by the time it is seen again.
                self.offered = false;
                Next::Ask
            }
            End::Dropped { served: true } => {
                self.failures = 0;
                // Whole seconds from 1 to 10.
                #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                let seconds = (pick(REOPEN_MS, random) / 1000.0).ceil() as u32;
                Next::Wait(seconds)
            }
            End::Dropped { served: false } => {
                self.failures += 1;
                let wait = if self.failures >= FAILURES {
                    self.failures = 0;
                    FALLBACK_MS
                } else {
                    pick(RETRY_MS, random)
                };
                self.not_before = now_ms + wait;
                Next::Ask
            }
        }
    }
}

/// Whether this page tries push while the file only offers it to pages that
/// ask (`?push=on`), so it can be proven on the live site before every fan
/// gets it.
pub fn trying() -> bool {
    web_sys::window()
        .and_then(|w| w.location().search().ok())
        .is_some_and(|q| asks_for_push(&q))
}

fn asks_for_push(query: &str) -> bool {
    query
        .trim_start_matches('?')
        .split('&')
        .any(|p| p == "push=on")
}

/// What the socket's handlers leave for [`watch`].
#[derive(Default)]
struct Inbox {
    files: Vec<String>,
    closed: bool,
}

/// An open socket. Dropping it takes its handlers off and closes it.
struct Socket {
    ws: web_sys::WebSocket,
    inbox: Rc<RefCell<Inbox>>,
    _on_file: Closure<dyn FnMut(web_sys::MessageEvent)>,
    _on_end: Closure<dyn FnMut()>,
}

impl Socket {
    fn open(url: &str, pass: Option<&str>) -> Result<Self, JsValue> {
        let protocols = Array::of1(&PROTOCOL.into());
        if let Some(pass) = pass {
            protocols.push(&pass.into());
        }
        let ws = web_sys::WebSocket::new_with_str_sequence(url, &protocols)?;
        let inbox = Rc::new(RefCell::new(Inbox::default()));
        let files = inbox.clone();
        let on_file = Closure::new(move |e: web_sys::MessageEvent| {
            files.borrow_mut().files.extend(e.data().as_string());
            live_poll::poke();
        });
        let ended = inbox.clone();
        let on_end = Closure::new(move || {
            ended.borrow_mut().closed = true;
            live_poll::poke();
        });
        ws.set_onmessage(Some(on_file.as_ref().unchecked_ref()));
        ws.set_onclose(Some(on_end.as_ref().unchecked_ref()));
        ws.set_onerror(Some(on_end.as_ref().unchecked_ref()));
        Ok(Self {
            ws,
            inbox,
            _on_file: on_file,
            _on_end: on_end,
        })
    }
}

impl Drop for Socket {
    fn drop(&mut self) {
        self.ws.set_onmessage(None);
        self.ws.set_onclose(None);
        self.ws.set_onerror(None);
        let _ = self.ws.close();
    }
}

/// Opens a socket and hands each file to `show` until the socket ends. The
/// caller has just asked for the file, or had a socket until now, so `pass`
/// is one the Worker takes.
pub async fn watch(pass: Result<Option<String>, Miss>, mut show: impl FnMut(Feed)) -> End {
    let mut served = false;
    let Ok(pass) = pass else {
        return End::Dropped { served };
    };
    let Ok(socket) = Socket::open(live::SOCKET_URL, pass.as_deref()) else {
        return End::Dropped { served };
    };
    let trying = trying();
    let mut heard = js_sys::Date::now();
    let mut seen = heard;
    loop {
        live_poll::poked(LOOK_SECONDS).await;
        let now = js_sys::Date::now();
        let (files, closed) = {
            let mut inbox = socket.inbox.borrow_mut();
            (std::mem::take(&mut inbox.files), inbox.closed)
        };
        for text in files {
            let Ok(feed) = Feed::parse(&text) else {
                return End::Dropped { served: false };
            };
            (served, heard) = (true, now);
            let done = (!feed.pushes(trying)).then(|| feed.next_poll_seconds());
            show(feed);
            if let Some(seconds) = done {
                return End::Done(seconds);
            }
        }
        // Hidden for long, or back from it: a phone runs nothing while it
        // sleeps, so this may be the first look since.
        let away = now - seen >= HIDDEN_MS;
        let here = live_poll::seen();
        if here {
            seen = now;
        }
        if away || (closed && !here) {
            return End::Hidden;
        }
        let quiet = if served { SILENT_MS } else { FIRST_FILE_MS };
        if closed || now - heard >= quiet {
            return End::Dropped { served };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: f64 = 1_798_398_000_000.0;
    const SERVED: End = End::Dropped { served: true };
    const FAILED: End = End::Dropped { served: false };

    fn offered() -> Line {
        let mut line = Line::default();
        line.on_file(true);
        line
    }

    #[test]
    fn a_page_opens_a_socket_only_when_the_file_offers_push() {
        assert!(!Line::default().due(NOW));
        assert!(offered().due(NOW));
        let mut line = offered();
        line.on_file(false);
        assert!(!line.due(NOW));
    }

    /// A deploy drops every socket in the same second: the pages come back
    /// spread over ten seconds, not together, and still by socket.
    #[test]
    fn a_deploy_that_drops_every_socket_is_met_by_a_spread_of_pages() {
        let mut per_second = [0; 11];
        for page in 0..1_000 {
            let mut line = offered();
            let Next::Wait(s) = line.after(SERVED, NOW, f64::from(page) / 1_000.0) else {
                panic!("asked at once");
            };
            per_second[s as usize] += 1;
            assert!(line.due(NOW + f64::from(s) * 1_000.0));
        }
        assert_eq!(per_second[0], 0);
        assert!(per_second.iter().all(|n| *n <= 120), "{per_second:?}");
    }

    #[test]
    fn a_socket_that_fails_twice_leaves_the_page_asking_for_half_an_hour() {
        let mut line = offered();
        assert_eq!(line.after(FAILED, NOW, 0.5), Next::Ask);
        assert!(!line.due(NOW + 14_999.0), "it asks meanwhile");
        let again = NOW + 15_000.0;
        assert!(line.due(again));
        assert_eq!(line.after(FAILED, again, 0.5), Next::Ask);
        assert!(!line.due(again + FALLBACK_MS - 1.0));
        assert!(line.due(again + FALLBACK_MS));
    }

    #[test]
    fn a_file_in_between_forgives_a_failure() {
        let mut line = offered();
        line.after(FAILED, NOW, 0.0);
        line.after(SERVED, NOW + 60_000.0, 0.0);
        line.after(FAILED, NOW + 120_000.0, 0.0);
        assert!(line.due(NOW + 130_000.0));
    }

    #[test]
    fn once_nothing_is_on_the_page_waits_as_the_file_says() {
        let mut line = offered();
        assert_eq!(line.after(End::Done(3_600), NOW, 0.5), Next::Wait(3_600));
        assert!(!line.due(NOW + 3_600_000.0), "it asks first");
    }

    #[test]
    fn a_tab_that_was_hidden_asks_before_it_opens_a_socket() {
        let mut line = offered();
        assert_eq!(line.after(End::Hidden, NOW, 0.5), Next::Ask);
        assert!(!line.due(NOW));
    }

    #[test]
    fn only_push_on_asks_for_push() {
        assert!(asks_for_push("?push=on"));
        assert!(asks_for_push("?arm=a&push=on"));
        for q in ["", "?push=off", "?push=", "?xpush=on"] {
            assert!(!asks_for_push(q), "{q}");
        }
    }
}
