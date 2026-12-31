//! What Blue Eel's website says about its own use (sparkhill decision
//! 0010, `../../blue_eel_manage_worker/src/usage.rs`), to its own server
//! and nobody else:
//!
//! - **A visit**: one yes or no, whether this page load starts one. No ID,
//!   no cookie, nothing kept in the browser.
//! - **A crash**, on a signed-in adult's page only: the page's name, the
//!   line of code it stopped at and the version. Never what the error said,
//!   which could quote something typed.
//!
//! **A learner's session sends neither** ([`counts`], [`reports`]): the page
//! waits until it has read whether one is running, and looks again before
//! each send. A browser that sends Do Not Track or Global Privacy Control,
//! or where somebody pressed **Don't count this browser** on Privacy
//! ([`NOT_COUNTED`]), sends neither, and the native app has none of this (decision 0009 item
//! 12): only the browser's build calls `use_usage`.

use crate::Route;
use crate::learner_session::Phase;

/// Where a page says it opened, on the page's own origin.
pub const VISIT_PATH: &str = "/api/visit";
/// Where it says it broke.
pub const CRASH_PATH: &str = "/api/crash";

/// The `localStorage` key that keeps **Don't count this browser**.
pub const NOT_COUNTED: &str = "blueeel.not_counted";

/// Whether a visit may be counted: Blue Eel has read what is kept on the
/// device (`started`), and no learner's session is running, paused by a
/// grown-up or about to start.
#[must_use]
pub fn counts(started: bool, phase: &Phase) -> bool {
    started && matches!(phase, Phase::Off | Phase::Choosing { .. })
}

/// Whether a crash may be reported: an adult is signed in on this page load
/// and no learner's session is running.
#[must_use]
pub fn reports(started: bool, phase: &Phase, signed_in: bool) -> bool {
    signed_in && started && matches!(phase, Phase::Choosing { .. })
}

/// The page's name in a report: the first word of its address, so an
/// invitation's code or a private link's secret is never in it.
#[must_use]
pub fn page_name(route: &Route) -> String {
    if matches!(route, Route::NotFound { .. }) {
        return "other".to_owned();
    }
    let address = route.to_string();
    let first = address
        .trim_start_matches('/')
        .split(['/', '#', '?'])
        .next()
        .unwrap_or_default();
    if first.is_empty() { "home" } else { first }.to_owned()
}

/// A line of code, without the folders of the machine that built it: from
/// `src/` for Blue Eel's own, from its crate's folder for a library's.
#[must_use]
pub fn place(file: &str, line: u32) -> String {
    let file = file.replace('\\', "/");
    let short = file.rfind("/src/").map_or(file.as_str(), |src| {
        let before = &file[..src];
        &file[before.rfind('/').map_or(0, |slash| slash + 1)..]
    });
    format!("{short}:{line}")
}

/// What a crash sends.
#[must_use]
pub fn crash_body(page: &str, place: &str) -> String {
    serde_json::json!({ "page": page, "place": place, "version": crate::VERSION }).to_string()
}

#[cfg(target_arch = "wasm32")]
pub use web::use_usage;

#[cfg(target_arch = "wasm32")]
mod web {
    use std::cell::RefCell;

    use dioxus::document::eval;
    use dioxus::prelude::*;
    use telemetry_visits::page;

    use super::{
        CRASH_PATH, NOT_COUNTED, VISIT_PATH, counts, crash_body, page_name, place, reports,
    };
    use crate::Route;
    use crate::components::learner_session::SessionState;
    use crate::device::{call, tell};

    thread_local! {
        /// The open page's name while a crash on it may be reported.
        static REPORTED: RefCell<Option<String>> = const { RefCell::new(None) };
    }

    /// Reports a crash at `place`, if one may be: one a page load, since
    /// what follows the first is usually the same one.
    fn report(place: &str) {
        let page = REPORTED.with(|page| page.try_borrow_mut().ok().and_then(|mut p| p.take()));
        if let Some(page) = page {
            tell(
                "usage.send",
                (NOT_COUNTED, CRASH_PATH, crash_body(&page, place)),
            );
        }
    }

    /// Counts this page load and each return to it, and reports a crash on
    /// a signed-in adult's page. Call it once, in the shell.
    pub fn use_usage(session: SessionState, route: &Route) {
        let may = reports(
            (session.started)(),
            &(session.phase)(),
            (session.account)().is_some(),
        );
        // While the shell draws, before the page under it does.
        REPORTED.with(|page| {
            if let Ok(mut page) = page.try_borrow_mut() {
                *page = may.then(|| page_name(route));
            }
        });
        use_hook(|| {
            let before = std::panic::take_hook();
            std::panic::set_hook(Box::new(move |panic| {
                // Where, never what: the message stays in the console.
                if let Some(at) = panic.location() {
                    report(&place(at.file(), at.line()));
                }
                before(panic);
            }));
        });
        use_future(|| async {
            let error = eval(&call("usage.error", ())).join::<String>().await;
            if let Ok(error) = error {
                report(&format!("js:{error}"));
            }
        });
        let send = move |starts: bool| {
            if counts(*session.started.peek(), &session.phase.peek()) {
                tell("usage.send", (NOT_COUNTED, VISIT_PATH, page::body(starts)));
            }
        };
        // Once Blue Eel knows whether a learner's session is running.
        use_resource(move || async move {
            if !(session.started)() {
                return;
            }
            let opened = eval(&call("usage.opened", ()))
                .join::<String>()
                .await
                .unwrap_or_default();
            send(page::starts("", "", &opened));
            // Away for half an hour and back is another visit.
            while eval(&call("usage.back", page::AWAY_MS))
                .join::<String>()
                .await
                .is_ok()
            {
                send(true);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::learner_session::{Page, Session};

    fn choosing() -> Phase {
        Phase::Choosing {
            token: "t".into(),
            page: Page::default(),
        }
    }

    fn session() -> Session {
        Session {
            learner: "l1".into(),
            nickname: "Ava".into(),
            avatar: "fox".into(),
            ends_at: 10,
            shares: false,
            drawings: false,
            educator: false,
        }
    }

    #[test]
    fn a_learners_session_sends_nothing() {
        for token in [None, Some("t".to_owned())] {
            let phase = Phase::Locked {
                session: session(),
                token,
            };
            assert!(!counts(true, &phase));
            assert!(!reports(true, &phase, true));
        }
        // Nor while a grown-up has paused it.
        let paused = Phase::Unlocked {
            session: session(),
            token: "t".into(),
        };
        assert!(!counts(true, &paused) && !reports(true, &paused, true));
    }

    #[test]
    fn nothing_is_sent_before_blue_eel_knows_whether_a_session_runs() {
        assert!(!counts(false, &Phase::Off));
        assert!(!reports(false, &choosing(), true));
        assert!(counts(true, &Phase::Off));
        assert!(counts(true, &choosing()));
    }

    #[test]
    fn only_a_signed_in_adults_crash_is_reported() {
        assert!(!reports(true, &Phase::Off, false));
        assert!(!reports(true, &Phase::Off, true));
        assert!(!reports(true, &choosing(), false));
        assert!(reports(true, &choosing(), true));
    }

    #[test]
    fn a_page_is_named_without_what_its_address_holds() {
        for (address, name) in [
            ("/", "home"),
            ("/letter?name=Ava", "letter"),
            ("/agent-access#K7QF-92MP", "agent-access"),
            ("/support/0123abcd", "support"),
            ("/ava/smith", "other"),
        ] {
            let route: Route = address.parse().expect("a route");
            assert_eq!(page_name(&route), name, "{address}");
        }
    }

    #[test]
    fn the_worker_takes_every_page_and_what_is_sent() {
        let crash = include_str!("../../blue_eel_manage_worker/src/usage/crash.rs");
        let segments = include_str!("main.rs")
            .lines()
            .filter_map(|line| line.trim().strip_prefix("#[route(\"/"))
            .filter_map(|rest| rest.split(['"', '/', '#']).next())
            .filter(|first| !first.is_empty() && !first.starts_with(':'));
        let mut pages = 0;
        for page in segments {
            assert!(crash.contains(&format!("\"{page}\"")), "no page {page}");
            pages += 1;
        }
        assert!(pages > 30, "found only {pages} routes in main.rs");
        for field in ["page", "place", "version"] {
            assert!(crash.contains(&format!("pub {field}: String")));
        }
        let usage = include_str!("../../blue_eel_manage_worker/src/usage.rs");
        for path in [VISIT_PATH, CRASH_PATH] {
            assert!(usage.contains(&format!("\"{path}\"")));
        }
    }

    #[test]
    fn a_place_is_a_line_of_code_and_no_folder_of_a_builders() {
        for (file, short) in [
            ("src/state.rs", "src/state.rs:7"),
            (
                "/home/pat/m/sparkhill/tracing/src/letters.rs",
                "tracing/src/letters.rs:7",
            ),
            (
                "/home/pat/.cargo/registry/src/index.crates.io-1/dioxus-core-0.7.10/src/arena.rs",
                "dioxus-core-0.7.10/src/arena.rs:7",
            ),
        ] {
            assert_eq!(place(file, 7), short);
        }
        assert_eq!(
            crash_body("letter", "src/state.rs:7"),
            format!(
                r#"{{"page":"letter","place":"src/state.rs:7","version":"{}"}}"#,
                crate::VERSION
            )
        );
    }
}
