//! Which answer a request asks for. Plain Rust, so the routing is tested.

use bear_down_core::Team;

use crate::pages::{self, Section};
use crate::staff::{self, Page};

/// A route the Worker answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route<'a> {
    /// `GET /live/scoreboard.json`, the `bear-down-live/1` file, open only
    /// while `LEGACY_OPEN` is `true` (the move to the site pass).
    Scoreboard,
    /// `GET /v1/live/scoreboard.json`: the same file, for a valid site pass
    /// only (cost decision 0005).
    PassedScoreboard,
    /// `GET /v1/odds/<team>.json`: the current computation's rooting guide for
    /// `team`, for a valid site pass only (`bear_down` decision 0019 point 4).
    OddsCurrent {
        team: Team,
    },
    /// `GET /v1/odds/<team>/<inputs>.json`: a past computation's rooting guide
    /// for `team`, for a valid site pass only (`bear_down` decision 0019 point 4).
    OddsAt {
        team: Team,
        inputs: &'a str,
    },
    /// `GET /v1/site/odds/<team>.json`: the rooting guide our own page shows,
    /// for a valid site pass only: the newest provisional computation while
    /// nflverse lacks a final both live sources agree on, else the current
    /// one (fast-guide-refresh step 4). Site-only forever, never monetized,
    /// because a provisional final comes from BALLDONTLIE (decision 0019
    /// point 5).
    SiteOdds {
        team: Team,
    },
    /// `GET /v1/live/socket`: the same file pushed after every poll, over a
    /// WebSocket, for a valid site pass only (`src/push.rs`).
    Socket,
    /// `POST /v1/pass`: a Turnstile token in, a 12-hour site pass out.
    Pass,
    /// `POST /v1/live/first`: kept passes or a Turnstile token in, a pass
    /// and the scores out (`src/first.rs`).
    First,
    /// `/api/feedback` on the site's own host: the shared feedback form
    /// (`src/fans.rs`), which checks the method itself.
    Feedback,
    /// `/api/exposure` on the site's own host: an A/B exposure, sent only
    /// with consent (`src/fans.rs`).
    Exposure,
    /// `/api/visit` on the site's own host: a page opened
    /// (`src/visits.rs`), which checks the method itself.
    Visit,
    /// `GET /api/traffic` on the site's own host: how many visitors and
    /// visits, for the admin only (`src/visits.rs`, `src/staff.rs`).
    Traffic,
    /// `GET /api/injuries` on the site's own host: the injuries page's
    /// report when the Worker has read one since the deploy
    /// (`src/injuries.rs`).
    Injuries,
    /// `GET /api/standings` on the site's own host: the standings page's
    /// content as of the last final (`src/standings.rs`).
    Standings,
    /// `GET /api/stats` or `/api/stats/<team>`, and the same for `matchups`, on
    /// the site's own host: that page's content as the Worker last asked for
    /// it (`src/pages.rs`).
    Page {
        section: Section,
        team: Option<Team>,
    },
    /// `GET /api/results` on the site's own host: `/results.json` as of the
    /// last final (`src/standings.rs`).
    Results,
    /// The admin's pages on the site's own host, for a signed-in account
    /// (`src/staff.rs`), which checks the method itself.
    Staff(Page),
    /// `GET /v1/flags`: which flags are on for the caller (`src/staff.rs`).
    CallerFlags,
    /// `/livez`, `/readyz`, `/healthz`, `/startupz`.
    Health,
    /// `/infoz`: what the Worker is, live or degraded, and the current odds
    /// key; cacheable.
    Info,
    /// `GET /api/problems` on the site's own host: what is wrong, for the
    /// admin (`src/watch.rs`).
    Problems,
    /// `/version.json` (deploy/AGENTS.md).
    Version,
    /// A CORS preflight for the scoreboard, odds or pass routes.
    Preflight,
    MethodNotAllowed,
    NotFound,
}

/// Parses `/v1/odds/<team>.json`, `/v1/odds/<team>/<inputs>.json` or
/// `/v1/site/odds/<team>.json`.
fn parse_odds_path(path: &str) -> Option<Route<'_>> {
    if let Some(team_str) = path
        .strip_prefix("/v1/site/odds/")
        .and_then(|rest| rest.strip_suffix(".json"))
    {
        return Team::from_abbr(team_str).map(|team| Route::SiteOdds { team });
    }
    let rest = path.strip_prefix("/v1/odds/")?;
    if let Some(team_str) = rest.strip_suffix(".json")
        && !team_str.contains('/')
    {
        return Team::from_abbr(team_str).map(|team| Route::OddsCurrent { team });
    }
    let (team_str, tail) = rest.split_once('/')?;
    if tail.contains('/') {
        return None;
    }
    let inputs = tail.strip_suffix(".json")?;
    if !is_valid_inputs_key(inputs) {
        return None;
    }
    Team::from_abbr(team_str).map(|team| Route::OddsAt { team, inputs })
}

/// An inputs key is 32 lowercase hex digits in production; accept short
/// ASCII alphanumeric keys in tests while refusing empty or huge strings.
fn is_valid_inputs_key(inputs: &str) -> bool {
    !inputs.is_empty() && inputs.len() <= 64 && inputs.bytes().all(|b| b.is_ascii_alphanumeric())
}

/// Picks the route for a method and path. `HEAD` reads like `GET`.
#[must_use]
pub fn route<'a>(method: &str, path: &'a str) -> Route<'a> {
    if let Some(odds_route) = parse_odds_path(path) {
        return match method {
            "GET" | "HEAD" => odds_route,
            "OPTIONS" => Route::Preflight,
            _ => Route::MethodNotAllowed,
        };
    }
    match path {
        feedback_worker::PATH => return Route::Feedback,
        "/api/exposure" => return Route::Exposure,
        crate::visits::PATH => return Route::Visit,
        _ => {}
    }
    if let Some((section, team)) = path.strip_prefix("/api").and_then(pages::at) {
        return match method {
            "GET" | "HEAD" => Route::Page { section, team },
            _ => Route::MethodNotAllowed,
        };
    }
    if let Some(page) = Page::at(path) {
        return Route::Staff(page);
    }
    let known = matches!(
        path,
        crate::injuries::PATH
            | crate::standings::PATH
            | crate::standings::RESULTS_PATH
            | crate::visits::TRAFFIC_PATH
            | "/live/scoreboard.json"
            | "/v1/live/scoreboard.json"
            | "/v1/live/socket"
            | crate::first::PATH
            | "/v1/pass"
            | staff::CALLER_FLAGS_PATH
            | "/livez"
            | "/readyz"
            | "/healthz"
            | "/startupz"
            | "/infoz"
            | crate::watch::PATH
            | "/version.json"
    );
    match (method, path) {
        (
            "OPTIONS",
            "/live/scoreboard.json"
            | "/v1/live/scoreboard.json"
            | crate::first::PATH
            | "/v1/pass"
            | staff::CALLER_FLAGS_PATH,
        ) => Route::Preflight,
        ("GET" | "HEAD", "/v1/live/scoreboard.json") => Route::PassedScoreboard,
        ("GET", "/v1/live/socket") => Route::Socket,
        ("POST", crate::first::PATH) => Route::First,
        ("POST", "/v1/pass") => Route::Pass,
        ("GET", staff::CALLER_FLAGS_PATH) => Route::CallerFlags,
        ("GET" | "HEAD", "/live/scoreboard.json") => Route::Scoreboard,
        ("GET" | "HEAD", crate::injuries::PATH) => Route::Injuries,
        ("GET" | "HEAD", crate::standings::PATH) => Route::Standings,
        ("GET" | "HEAD", crate::standings::RESULTS_PATH) => Route::Results,
        ("GET", crate::visits::TRAFFIC_PATH) => Route::Traffic,
        ("GET" | "HEAD", "/livez" | "/readyz" | "/healthz" | "/startupz") => Route::Health,
        ("GET", crate::watch::PATH) => Route::Problems,
        ("GET" | "HEAD", "/infoz") => Route::Info,
        ("GET" | "HEAD", "/version.json") => Route::Version,
        _ if known => Route::MethodNotAllowed,
        _ => Route::NotFound,
    }
}

/// Headers on every answer (security rule 3). The scoreboard is data, never
/// a page, so nothing may run or frame it.
pub const SECURITY_HEADERS: [(&str, &str); 5] = [
    (
        "Content-Security-Policy",
        "default-src 'none'; frame-ancestors 'none'",
    ),
    ("X-Content-Type-Options", "nosniff"),
    ("Referrer-Policy", "no-referrer"),
    ("X-Frame-Options", "DENY"),
    ("Strict-Transport-Security", "max-age=31536000"),
];

/// The `Access-Control-Allow-Origin` for a request's `Origin`: only the
/// page's own origin may read the file from a browser.
#[must_use]
pub fn allow_origin<'a>(origin: Option<&str>, allowed: &'a str) -> Option<&'a str> {
    origin.filter(|o| *o == allowed).map(|_| allowed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn routes() {
        assert_eq!(route("GET", "/live/scoreboard.json"), Route::Scoreboard);
        assert_eq!(route("HEAD", "/live/scoreboard.json"), Route::Scoreboard);
        assert_eq!(route("OPTIONS", "/live/scoreboard.json"), Route::Preflight);
        assert_eq!(
            route("POST", "/live/scoreboard.json"),
            Route::MethodNotAllowed
        );
        for health in ["/livez", "/readyz", "/healthz", "/startupz"] {
            assert_eq!(route("GET", health), Route::Health);
        }
        assert_eq!(route("GET", "/infoz"), Route::Info);
        assert_eq!(route("GET", "/api/infoz"), Route::NotFound);
        assert_eq!(route("GET", "/api/problems"), Route::Problems);
        assert_eq!(route("POST", "/api/problems"), Route::MethodNotAllowed);
        assert_eq!(route("GET", "/version.json"), Route::Version);
        assert_eq!(
            route("GET", "/v1/live/scoreboard.json"),
            Route::PassedScoreboard
        );
        // The one-day recording of real replies is gone (2026-12-26).
        assert_eq!(route("GET", "/v1/live/samples.json"), Route::NotFound);
        assert_eq!(route("GET", "/v1/live/socket"), Route::Socket);
        assert_eq!(route("POST", "/v1/live/socket"), Route::MethodNotAllowed);
        assert_eq!(route("POST", "/v1/live/first"), Route::First);
        assert_eq!(route("GET", "/v1/live/first"), Route::MethodNotAllowed);
        assert_eq!(route("OPTIONS", "/v1/live/first"), Route::Preflight);
        assert_eq!(route("POST", "/v1/pass"), Route::Pass);
        assert_eq!(route("GET", "/v1/pass"), Route::MethodNotAllowed);
        assert_eq!(route("OPTIONS", "/v1/pass"), Route::Preflight);
        for method in ["POST", "GET", "OPTIONS"] {
            assert_eq!(route(method, "/api/feedback"), Route::Feedback);
            assert_eq!(route(method, "/api/exposure"), Route::Exposure);
            assert_eq!(route(method, "/api/visit"), Route::Visit);
        }
        assert_eq!(route("GET", "/api/injuries"), Route::Injuries);
        assert_eq!(route("POST", "/api/injuries"), Route::MethodNotAllowed);
        assert_eq!(route("GET", "/api/standings"), Route::Standings);
        assert_eq!(route("GET", "/api/results"), Route::Results);
        assert_eq!(route("POST", "/api/standings"), Route::MethodNotAllowed);
        let bears = Route::Page {
            section: Section::Stats,
            team: Some(Team::BEARS),
        };
        assert_eq!(route("GET", "/api/stats/CHI"), bears);
        let league = Route::Page {
            section: Section::Matchups,
            team: None,
        };
        assert_eq!(route("HEAD", "/api/matchups"), league);
        assert_eq!(route("POST", "/api/stats"), Route::MethodNotAllowed);
        assert_eq!(route("GET", "/api/stats/NOPE"), Route::NotFound);
        assert_eq!(route("GET", "/stats"), Route::NotFound);
        assert_eq!(route("GET", "/api/traffic"), Route::Traffic);
        assert_eq!(route("POST", "/api/traffic"), Route::MethodNotAllowed);
        assert_eq!(route("POST", "/api/other"), Route::NotFound);
        for method in ["GET", "POST"] {
            assert_eq!(route(method, "/api/me"), Route::Staff(Page::Me));
            assert_eq!(route(method, "/api/flags"), Route::Staff(Page::Flags));
        }
        assert_eq!(route("GET", "/v1/flags"), Route::CallerFlags);
        assert_eq!(route("OPTIONS", "/v1/flags"), Route::Preflight);
        assert_eq!(route("POST", "/v1/flags"), Route::MethodNotAllowed);
        // The record is never served: the site's build reads it from D1.
        assert_eq!(route("GET", "/v1/record/entries.jsonl"), Route::NotFound);
        assert_eq!(route("GET", "/"), Route::NotFound);
        assert_eq!(route("GET", "/live/scoreboard.json/x"), Route::NotFound);
    }

    #[test]
    fn odds_routes() {
        assert_eq!(
            route("GET", "/v1/odds/CHI.json"),
            Route::OddsCurrent { team: Team::BEARS }
        );
        assert_eq!(
            route("HEAD", "/v1/odds/CHI.json"),
            Route::OddsCurrent { team: Team::BEARS }
        );
        assert_eq!(route("OPTIONS", "/v1/odds/CHI.json"), Route::Preflight);
        assert_eq!(route("POST", "/v1/odds/CHI.json"), Route::MethodNotAllowed);
        let inputs = "aaaa0000aaaa0000";
        assert_eq!(
            route("GET", &format!("/v1/odds/CHI/{inputs}.json")),
            Route::OddsAt {
                team: Team::BEARS,
                inputs,
            }
        );
        assert_eq!(
            route("HEAD", &format!("/v1/odds/CHI/{inputs}.json")),
            Route::OddsAt {
                team: Team::BEARS,
                inputs,
            }
        );
        assert_eq!(
            route("OPTIONS", &format!("/v1/odds/CHI/{inputs}.json")),
            Route::Preflight
        );
        assert_eq!(
            route("DELETE", &format!("/v1/odds/CHI/{inputs}.json")),
            Route::MethodNotAllowed
        );
        // Unknown teams, bad keys and extra segments are 404.
        assert_eq!(route("GET", "/v1/odds/NOPE.json"), Route::NotFound);
        assert_eq!(route("GET", "/v1/odds/CHI/.json"), Route::NotFound);
        assert_eq!(route("GET", "/v1/odds/CHI/bad key.json"), Route::NotFound);
        assert_eq!(route("GET", "/v1/odds/CHI/a/b.json"), Route::NotFound);
        assert_eq!(route("GET", "/v1/odds/CHI"), Route::NotFound);
    }

    #[test]
    fn the_site_odds_route() {
        let site = Route::SiteOdds { team: Team::BEARS };
        assert_eq!(route("GET", "/v1/site/odds/CHI.json"), site);
        assert_eq!(route("HEAD", "/v1/site/odds/CHI.json"), site);
        assert_eq!(route("OPTIONS", "/v1/site/odds/CHI.json"), Route::Preflight);
        assert_eq!(
            route("POST", "/v1/site/odds/CHI.json"),
            Route::MethodNotAllowed
        );
        assert_eq!(route("GET", "/v1/site/odds/NOPE.json"), Route::NotFound);
        assert_eq!(route("GET", "/v1/site/odds/CHI/x.json"), Route::NotFound);
        assert_eq!(route("GET", "/v1/site/odds/CHI"), Route::NotFound);
    }

    #[test]
    fn only_the_page_may_read_it_from_a_browser() {
        let page = "https://bear-down.jimhillr.com";
        assert_eq!(allow_origin(Some(page), page), Some(page));
        assert_eq!(allow_origin(Some("https://evil.example"), page), None);
        assert_eq!(allow_origin(None, page), None);
    }
}
