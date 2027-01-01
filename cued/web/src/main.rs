//! Cued in the browser ([MVP plan](../../docs/plans/2026-12-mvp.md)).
//!
//! The Worker (`../worker`) decides everything; the pages show what it
//! answers and send what you tap. Each page is a function of that answer
//! alone, so `cargo test` renders it without a browser.

mod api;
mod frame;
mod pages;
mod parts;
mod session;
mod sharing;
#[cfg(test)]
mod testing;
mod words;

use dioxus::prelude::*;

const APP_CSS: Asset = asset!(
    "/assets/cued.css",
    AssetOptions::css().with_static_head(true)
);

/// What the page may load and call: its own files, its own Worker and the
/// sign-in page's server. No inline styles or scripts, and no pictures from
/// a title source, which would tell it who looked at what (CUED-009).
const CONTENT_SECURITY_POLICY: &str = "default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; connect-src 'self' https://account.jimhillr.com; img-src 'self'; style-src 'self'; font-src 'self'; base-uri 'self'; form-action 'self'";

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    session::provide();
    rsx! {
        if cfg!(target_arch = "wasm32") {
            document::Meta {
                http_equiv: "Content-Security-Policy",
                content: CONTENT_SECURITY_POLICY,
            }
        }
        design_system_dioxus::Stylesheets {}
        document::Stylesheet { href: APP_CSS }
        Router::<Route> {}
    }
}

// dioxus 0.7.10's Routable derive generates code that rustc 1.100 flags as
// unreachable. The allow has to cover the generated impls, so the enum sits
// in its own module.
mod route {
    #![allow(unreachable_code)]
    use cued_wire::TitleId;
    use dioxus::prelude::*;

    use crate::frame::{Frame, Personal};
    use crate::pages::{
        Account, Help, Inbox, Invite, NotFound, Partner, Privacy, Support, Title, UpNext, Watched,
        Watchlist,
    };

    #[derive(Clone, Routable, Debug, PartialEq)]
    #[rustfmt::skip]
    pub enum Route {
        #[layout(Frame)]
            #[layout(Personal)]
                #[route("/")]
                Watchlist {},
                #[route("/up-next")]
                UpNext {},
                #[route("/watched")]
                Watched {},
                #[route("/partner")]
                Partner {},
                #[route("/invite#:link")]
                Invite { link: String },
                #[route("/account")]
                Account {},
                #[route("/titles/:id")]
                Title { id: TitleId },
                #[route("/inbox")]
                Inbox {},
            #[end_layout]
            #[route("/help#:section")]
            Help { section: String },
            #[route("/support/:id#:secret")]
            Support { id: String, secret: String },
            #[route("/privacy")]
            Privacy {},
            #[route("/:..path")]
            NotFound { path: Vec<String> },
    }
}
use route::Route;

/// Where to put someone back after signing in: the page they pressed Sign in
/// on. `None` for the first page, where the redirect already lands.
#[cfg_attr(not(any(target_arch = "wasm32", test)), allow(dead_code))]
fn return_route(path: &str) -> Option<Route> {
    // What is after `#` stays: it is an invite link's secret.
    let (path, fragment) = path.split_once('#').unwrap_or((path, ""));
    let path = path.split('?').next().unwrap_or("/");
    let route = format!("{path}#{fragment}").parse::<Route>().ok()?;
    (route != Route::Watchlist {}).then_some(route)
}

#[cfg(test)]
mod tests {
    use cued_core::ShowId;
    use cued_wire::TitleId;

    use super::*;

    const HEADERS: &str = include_str!("../public/_headers");

    #[test]
    fn the_header_policy_is_the_pages_plus_frame_ancestors() {
        let policy = HEADERS
            .lines()
            .find_map(|line| line.trim().strip_prefix("Content-Security-Policy: "));
        let expected = format!("{CONTENT_SECURITY_POLICY}; frame-ancestors 'none'");
        assert_eq!(policy, Some(expected.as_str()));
    }

    /// CUED-009: no ads, no tracking and no title source is reachable.
    #[test]
    fn the_page_reaches_only_its_own_server_and_the_sign_in() {
        let hosts = CONTENT_SECURITY_POLICY.matches("https://").count();
        assert_eq!(hosts, 1);
        assert!(CONTENT_SECURITY_POLICY.contains(session::AUTH0_DOMAIN));
        assert!(!CONTENT_SECURITY_POLICY.contains("unsafe-inline"));
    }

    #[test]
    fn signing_in_goes_back_to_the_page_it_started_on() {
        let id = TitleId::Show(ShowId(2913));
        for (path, route) in [
            ("/up-next", Some(Route::UpNext {})),
            ("/titles/show-2913?x=1#top", Some(Route::Title { id })),
            (
                "/invite?x=1#0af3",
                Some(Route::Invite {
                    link: "0af3".into(),
                }),
            ),
            (
                "/support/ab12#cd34",
                Some(Route::Support {
                    id: "ab12".into(),
                    secret: "cd34".into(),
                }),
            ),
            ("/", None),
            ("/?code=abc", None),
        ] {
            assert_eq!(return_route(path), route, "{path}");
        }
    }

    #[test]
    fn an_address_that_is_no_title_is_not_found() {
        let route = "/titles/book-7".parse::<Route>().ok();
        assert!(matches!(route, Some(Route::NotFound { .. })), "{route:?}");
    }
}
