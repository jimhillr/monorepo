//! Pushed scores ([cost decision 0006](../../../cost/docs/decisions/0006-site-only-apis-bounded-per-client.md)
//! point 5): the page opens one WebSocket, `GET /v1/live/socket`, and the
//! `Scoreboard` object sends the `bear-down-live/1` file after every poll of
//! the source, so a visit costs a few requests instead of 240 an hour.
//! Polling stays as the fallback. Plain Rust, so the rules are tested; the
//! sockets themselves are in `glue/push.rs`.
//!
//! Sockets are open only while a game is in its window
//! ([`crate::schedule::live`]), when the object polls every 15 seconds or
//! so. Once nothing is on, the object sends the last file, which no longer
//! offers push, and closes them all; the page goes back to asking when that
//! file says. So the hour a socket may live is always checked in time.

use serde::{Deserialize, Serialize};

use crate::format::Game;
use crate::schedule;

/// The WebSocket subprotocol the page offers and the Worker answers with.
/// The page's site pass comes beside it, since a browser can't set
/// `Authorization` on a WebSocket; the answer never repeats the pass.
pub const PROTOCOL: &str = "bear-down-live.1";
/// Sockets open at once, for everyone. A Durable Object holds 32,768.
pub const MAX_SOCKETS: usize = 20_000;
/// Sockets one client may have open at once.
pub const SOCKETS_PER_CLIENT: usize = 6;
/// Sockets one client may open in an hour. The page opens one an hour, and
/// one more each time its tab comes back.
pub const CONNECTS_PER_HOUR: u32 = 30;
/// A socket closes after this long, in seconds, so the pass is checked
/// again.
pub const SOCKET_SECONDS: u64 = 3_600;

/// Close codes. The page treats every close alike, except that a file that
/// no longer offers push came first when nothing is on.
pub const CLOSE_DONE: u16 = 1000;
/// The client broke the one rule: a page sends nothing.
pub const CLOSE_SPOKE: u16 = 1008;

/// Who is told to use the socket: the `LIVE_PUSH` var.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// The socket answers 404 and every page polls.
    Off,
    /// The socket works, but only a page opened with `?push=on` uses it, so
    /// push can be tried on the live site while every fan still polls.
    Try,
    /// Every page uses it.
    On,
}

impl Mode {
    /// The mode a var names. Anything unknown is off, so a typo leaves
    /// every page polling.
    #[must_use]
    pub fn named(var: &str) -> Self {
        match var {
            "on" => Self::On,
            "try" => Self::Try,
            _ => Self::Off,
        }
    }
}

/// What the file says about push, in its `push` field; none when the page
/// should poll.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Offer {
    Try,
    On,
}

/// The file's `push` field at `now`: only in a game window, and only when
/// the switch allows it.
#[must_use]
pub fn offer(mode: Mode, games: &[Game], now: u64) -> Option<Offer> {
    let offer = match mode {
        Mode::Off => return None,
        Mode::Try => Offer::Try,
        Mode::On => Offer::On,
    };
    schedule::live(games, now).then_some(offer)
}

/// The site pass in a `Sec-WebSocket-Protocol` header that also offers
/// [`PROTOCOL`]: `bear-down-live.1, v1.<payload>.<tag>`.
#[must_use]
pub fn offered_pass(header: Option<&str>) -> Option<&str> {
    let mut offers = header?.split(',').map(str::trim);
    if offers.next()? != PROTOCOL {
        return None;
    }
    let pass = offers.next().filter(|p| !p.is_empty())?;
    offers.next().is_none().then_some(pass)
}

/// Whether one more socket fits, with `all` open and `clients` of them this
/// client's.
#[must_use]
pub fn room(all: usize, clients: usize) -> bool {
    all < MAX_SOCKETS && clients < SOCKETS_PER_CLIENT
}

/// Whether a socket opened at `opened_at` has had its hour. One that can't
/// say when it was opened has.
#[must_use]
pub fn expired(opened_at: Option<u64>, now: u64) -> bool {
    opened_at.is_none_or(|at| now >= at + SOCKET_SECONDS)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::{Fixture, Source};
    use crate::time;

    fn games() -> Vec<Game> {
        Fixture
            .parse(Fixture.built_in())
            .unwrap_or_else(|e| panic!("{e}"))
    }

    fn now() -> u64 {
        time::parse("2026-12-13T19:42:10Z").unwrap_or_default()
    }

    #[test]
    fn only_a_known_mode_turns_push_on() {
        assert_eq!(Mode::named("on"), Mode::On);
        assert_eq!(Mode::named("try"), Mode::Try);
        for v in ["", "off", "ON", "true", "on "] {
            assert_eq!(Mode::named(v), Mode::Off, "{v}");
        }
    }

    #[test]
    fn the_file_offers_push_only_while_games_are_on() {
        assert_eq!(offer(Mode::On, &games(), now()), Some(Offer::On));
        assert_eq!(offer(Mode::Try, &games(), now()), Some(Offer::Try));
        assert_eq!(offer(Mode::Off, &games(), now()), None);
        assert_eq!(offer(Mode::On, &[], now()), None);
    }

    #[test]
    fn the_pass_comes_beside_our_protocol_and_nothing_else() {
        assert_eq!(
            offered_pass(Some("bear-down-live.1, v1.a.b")),
            Some("v1.a.b")
        );
        assert_eq!(
            offered_pass(Some("bear-down-live.1,v1.a.b")),
            Some("v1.a.b")
        );
        for bad in [
            None,
            Some(""),
            Some("v1.a.b"),
            Some("bear-down-live.1"),
            Some("bear-down-live.1, "),
            Some("v1.a.b, bear-down-live.1"),
            Some("bear-down-live.1, v1.a.b, v1.c.d"),
        ] {
            assert_eq!(offered_pass(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn six_sockets_a_client_and_twenty_thousand_in_all() {
        assert!(room(0, 0));
        assert!(room(MAX_SOCKETS - 1, SOCKETS_PER_CLIENT - 1));
        assert!(!room(6, SOCKETS_PER_CLIENT));
        assert!(!room(MAX_SOCKETS, 0));
    }

    #[test]
    fn a_socket_has_an_hour() {
        assert!(!expired(Some(100), 100 + SOCKET_SECONDS - 1));
        assert!(expired(Some(100), 100 + SOCKET_SECONDS));
        assert!(expired(None, 100));
    }

    /// `accept()` would bill the object's time for as long as any fan is
    /// connected; the hibernating accept doesn't (cost decision 0006's
    /// plan, "Can a connection stay open for an hour").
    #[test]
    fn sockets_are_accepted_only_so_the_object_can_sleep() {
        let glue = include_str!("glue/push.rs");
        assert!(glue.contains(".accept_websocket_with_tags("));
        assert!(!glue.contains(".accept()"));
        // Bare, so the macro binds the alarm and the socket handlers both.
        assert!(include_str!("glue.rs").contains("#[durable_object]\npub struct Scoreboard"));
    }
}
