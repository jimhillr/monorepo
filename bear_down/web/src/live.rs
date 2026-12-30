//! Live scores on the page (BEAR-015, phase 2 of
//! `docs/plans/2026-12-real-time.md`): reads the live Worker's
//! [`bear-down-live/1`](../../docs/live-format.md) file and decides what each
//! game card may say, following the plan's trust rules. Pure logic, tested
//! natively; `main.rs` does the fetching and the timer.

use bear_down_core::kickoff::ms_label;
pub use bear_down_core::kickoff::rfc3339_ms;
use bear_down_core::live_words;
use serde::{Deserialize, Serialize};

/// The live Worker's (`bear_down/live`) scoreboard on Bear Down's API host
/// (cost decision 0005, point 9). `public/_headers` allows this origin in
/// `connect-src`; a test keeps the two in step. It is for a site pass only (cost decision 0005). The old open
/// address, `/live/scoreboard.json`, is closed (`LEGACY_OPEN` off).
pub const LIVE_URL: &str = "https://api.bear-down.jimhillr.com/v1/live/scoreboard.json";
/// The same file, pushed after every poll of the source (`live_socket.rs`).
pub const SOCKET_URL: &str = "wss://api.bear-down.jimhillr.com/v1/live/socket";
/// The scores in one answer for a page that has just opened, with the pass
/// that works here if it has one (`public/first-score.js`), and the pass for
/// one whose network changed (`sitepass.rs`).
pub const FIRST_URL: &str = "https://api.bear-down.jimhillr.com/v1/live/first";
/// Where the page trades a Turnstile token for a site pass.
pub const PASS_URL: &str = "https://api.bear-down.jimhillr.com/v1/pass";
/// The site the Turnstile widget and the pass are for.
pub const SITE_HOST: &str = "bear-down.jimhillr.com";
/// The `jimhillr-bear-down` widget's public sitekey, made by Infra Mint
/// (`infra/docs/secrets.toml`, `bear-down-turnstile`).
pub const TURNSTILE_SITEKEY: &str = "0x4AAAAAAGuA2jodMc4VC_w8";
/// Ask for a new pass this long before the old one expires.
pub const PASS_MARGIN_SECONDS: f64 = 60.0;

/// Whether the page on `host` reads scores with a site pass: only on the
/// site itself, where the widget works. Elsewhere (a local build, a
/// preview) it asks without one, so it gets live scores only from a stub.
pub fn uses_pass(host: &str) -> bool {
    host == SITE_HOST && !TURNSTILE_SITEKEY.is_empty()
}

/// The most passes this browser keeps: a pass works only from the network
/// that got it, so a phone has one for home and one for the road. The Worker
/// looks at no more (`live/src/first.rs`).
pub const MOST_PASSES: usize = 3;

/// The `localStorage` key this browser keeps its passes under
/// (`sitepass.rs`).
pub const PASS_KEY: &str = "bear_down.pass";

/// A site pass from `POST /v1/pass`. The page keeps it in memory, and in
/// `localStorage` for its next visits.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Pass {
    pub pass: String,
    /// Seconds since 1970.
    pub expires_at: f64,
}

impl Pass {
    /// Reads the Worker's answer.
    pub fn parse(text: &str) -> Result<Pass, String> {
        let p: Pass =
            serde_json::from_str(text).map_err(|e| format!("site pass unreadable: {e}"))?;
        if p.is_one() {
            Ok(p)
        } else {
            Err("not a site pass".to_string())
        }
    }

    /// Whether it looks like a pass.
    pub fn is_one(&self) -> bool {
        self.pass.starts_with("v1.")
    }

    /// Whether it is good for another minute at `now_ms`.
    pub fn fresh(&self, now_ms: f64) -> bool {
        now_ms / 1000.0 + PASS_MARGIN_SECONDS < self.expires_at
    }
}

/// The passes this browser keeps, the one used last first.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(transparent)]
pub struct Passes(pub Vec<Pass>);

impl Passes {
    /// Reads what the browser keeps: a list, or the one pass an older page
    /// kept alone. Those no longer fresh at `now_ms` are left out.
    pub fn parse(text: &str, now_ms: f64) -> Self {
        let list: Vec<Pass> = serde_json::from_str(text)
            .or_else(|_| serde_json::from_str(text).map(|one| vec![one]))
            .unwrap_or_default();
        Self(
            list.into_iter()
                .filter(|p| p.is_one() && p.fresh(now_ms))
                .collect(),
        )
    }

    /// The list as [`Passes::parse`] reads it on a later visit.
    pub fn to_text(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    /// With `pass` first, as the one used last, and no more than
    /// [`MOST_PASSES`].
    pub fn with(mut self, pass: &Pass) -> Self {
        self.0.retain(|p| p.pass != pass.pass);
        self.0.insert(0, pass.clone());
        self.0.truncate(MOST_PASSES);
        self
    }

    pub fn without(mut self, pass: &str) -> Self {
        self.0.retain(|p| p.pass != pass);
        self
    }
}

/// Past this age a live score is marked **Delayed**.
pub const DELAYED_AFTER_SECONDS: f64 = 30.0;
/// Past this age live scores come down and the card says "In progress"
/// again: an old score shown as current is worse than none.
pub const TAKEN_DOWN_AFTER_SECONDS: f64 = 120.0;
/// The page never asks more often than this, whatever the file says.
const MIN_POLL_SECONDS: u32 = 15;
/// Nor less often than this, so a new game shows within the hour.
const MAX_POLL_SECONDS: u32 = 3600;

/// The file as a whole. Unknown fields are ignored.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Feed {
    pub format: String,
    pub state: String,
    pub source: String,
    #[serde(default)]
    pub fetched_at: String,
    pub next_poll_seconds: u32,
    /// Whether the page may have the file pushed: `on`, `try` or none.
    #[serde(default)]
    pub push: Option<String>,
    #[serde(default)]
    pub games: Vec<LiveGame>,
}

/// One game in the file.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct LiveGame {
    pub id: String,
    pub state: String,
    pub away: String,
    pub home: String,
    pub away_score: u16,
    pub home_score: u16,
    pub period: u8,
    #[serde(default)]
    pub clock: String,
    /// The team with the ball, empty when unknown.
    #[serde(default)]
    pub possession: String,
    #[serde(default)]
    pub final_check: String,
}

impl Feed {
    /// Parses the file; a file in another format is an error, so the page
    /// never guesses at a shape it doesn't know.
    pub fn parse(text: &str) -> Result<Feed, String> {
        let feed: Feed =
            serde_json::from_str(text).map_err(|e| format!("live scores unreadable: {e}"))?;
        if feed.is_known() {
            Ok(feed)
        } else {
            Err(format!("live scores in an unknown format: {}", feed.format))
        }
    }

    /// Whether it is in the format this page reads.
    pub fn is_known(&self) -> bool {
        self.format == "bear-down-live/1"
    }

    /// Seconds until the page asks again, within the page's own bounds.
    pub fn next_poll_seconds(&self) -> u32 {
        self.next_poll_seconds
            .clamp(MIN_POLL_SECONDS, MAX_POLL_SECONDS)
    }

    /// Whether this page should open a socket for the file; `trying` if it
    /// was opened with `?push=on`.
    pub fn pushes(&self, trying: bool) -> bool {
        match self.push.as_deref() {
            Some("on") => true,
            Some("try") => trying,
            _ => false,
        }
    }

    /// How old the scores are, in seconds, at `now_ms`; `None` if they were
    /// never fetched. A clock a little ahead of ours reads as 0.
    pub fn age_seconds(&self, now_ms: f64) -> Option<f64> {
        let fetched = rfc3339_ms(&self.fetched_at)?;
        Some(((now_ms - fetched) / 1000.0).max(0.0))
    }

    /// Whether scores may be shown at all: the Worker has a source and is
    /// not paused. `stale` is no reason to hide them: the Worker says it
    /// after a single failed poll, when the scores can be 15 seconds old,
    /// so a score being played goes by its age alone.
    fn has_scores(&self) -> bool {
        matches!(self.state.as_str(), "live" | "idle" | "stale")
    }

    /// The line under the games: where the scores come from and how old
    /// they are, or why there are none. `None` when nothing live is shown.
    pub fn status(&self, now_ms: f64) -> Option<FeedStatus> {
        match self.state.as_str() {
            "paused" => {
                return Some(FeedStatus {
                    text: format!(
                        "Live scores are paused until {}.",
                        ms_label(next_utc_day(now_ms))
                    ),
                    delayed: false,
                });
            }
            "no_source" => return None,
            _ => {}
        }
        let age = self.age_seconds(now_ms)?;
        let any_on = self.games.iter().any(LiveGame::is_on);
        if !any_on {
            return None;
        }
        if age > TAKEN_DOWN_AFTER_SECONDS {
            return Some(FeedStatus {
                text: format!(
                    "Live scores from {} are more than 2 minutes old, so they are hidden until they catch up.",
                    source_name(&self.source)
                ),
                delayed: true,
            });
        }
        Some(FeedStatus {
            text: format!(
                "Live scores updated {}, from {}.",
                ago(age),
                source_name(&self.source)
            ),
            delayed: age > DELAYED_AFTER_SECONDS,
        })
    }

    /// [`Feed::status`] while the asks since fail with `code`: once the scores
    /// are too old to show it says why they don't come, not that they will
    /// catch up. A fan whose browser fails the visitor check has the first
    /// score and then this (cost decision 0007).
    pub fn status_or_why(&self, now_ms: f64, code: Option<&str>) -> Option<FeedStatus> {
        let status = self.status(now_ms)?;
        let hidden = self.has_scores()
            && self
                .age_seconds(now_ms)
                .is_some_and(|age| age > TAKEN_DOWN_AFTER_SECONDS);
        Some(match code.filter(|_| hidden) {
            Some(code) => FeedStatus {
                text: not_reaching(code),
                delayed: false,
            },
            None => status,
        })
    }

    /// What a game card may say about the game with this nflverse id.
    pub fn score(&self, id: &str, now_ms: f64) -> Option<Score> {
        if !self.has_scores() {
            return None;
        }
        let game = self.games.iter().find(|g| g.id == id)?;
        let detail = live_words::detail(&game.state, game.period, &game.clock, &game.final_check)?;
        let line = live_words::line(&game.away, game.away_score, &game.home, game.home_score);
        // A score being played must be fresh (the plan's trust rules); a
        // final doesn't age.
        let on = game.is_on();
        let mut delayed = false;
        if on {
            let age = self.age_seconds(now_ms)?;
            if age > TAKEN_DOWN_AFTER_SECONDS {
                return None;
            }
            delayed = age > DELAYED_AFTER_SECONDS;
        }
        Some(Score {
            line,
            detail,
            on,
            delayed,
        })
    }

    /// Whether any game in the file is being played, so the page keeps a
    /// clock ticking for the age it shows.
    pub fn any_on(&self) -> bool {
        self.games.iter().any(LiveGame::is_on)
    }
}

impl LiveGame {
    pub fn is_on(&self) -> bool {
        matches!(self.state.as_str(), "in_progress" | "halftime")
    }
}

/// What the file says about the scores as a whole.
#[derive(Clone, Debug, PartialEq)]
pub struct FeedStatus {
    pub text: String,
    /// Older than 30 seconds: the page says **Delayed**.
    pub delayed: bool,
}

fn not_reaching(code: &str) -> String {
    format!("Live scores aren't reaching this page. We keep trying. (Code: {code})")
}

/// The line for a page that has no live score for a game that is on by the
/// clock: `on` are those games' ids. `None` when every one has its score.
/// `code` is why the asks fail ([`crate::live_poll::Miss::code`]). After the
/// page's first seconds it always says something: silence left a fan, and us, unable to tell a page still
/// loading from one that is broken (2026-12-25).
pub fn no_score(
    feed: Option<&Feed>,
    code: Option<&str>,
    on: &[&str],
    now_ms: f64,
) -> Option<String> {
    let missing = on
        .iter()
        .find(|id| feed.is_none_or(|f| f.score(id, now_ms).is_none()))?;
    if let Some(code) = code {
        return Some(not_reaching(code));
    }
    // A deploy with no score source has only the kickoff clock, by design.
    if feed.is_some_and(|f| f.state == "no_source") {
        return None;
    }
    let Some(feed) = feed else {
        return Some("Getting live scores…".to_string());
    };
    let state = feed
        .games
        .iter()
        .find(|g| g.id == **missing)
        .map_or("not listed", |g| g.state.as_str());
    Some(format!(
        "The live scores don't show this game as started yet. (Code: {state})"
    ))
}

/// What a game card shows.
#[derive(Clone, Debug, PartialEq)]
pub struct Score {
    /// "Lions 17, Vikings 14".
    pub line: String,
    /// "Q3 4:12", "Halftime", "Final" or "Final, being checked".
    pub detail: String,
    /// Being played now (not final).
    pub on: bool,
    /// Older than 30 seconds.
    pub delayed: bool,
}

/// A source's name as the page writes it.
pub fn source_name(source: &str) -> &str {
    match source {
        "balldontlie" => "BALLDONTLIE",
        "fixture" => "made-up test data",
        other => other,
    }
}

/// "8 seconds ago", "1 minute ago".
pub fn ago(age: f64) -> String {
    // Whole seconds of a non-negative age; truncation is what we want.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let secs = age.max(0.0).floor() as u64;
    match secs {
        0..=4 => "just now".to_string(),
        5..=59 => format!("{secs} seconds ago"),
        60..=119 => "1 minute ago".to_string(),
        _ => format!("{} minutes ago", secs / 60),
    }
}

/// When the day's limit of live requests starts over: the next midnight
/// UTC after `now_ms` (`live/src/budget.rs`).
fn next_utc_day(now_ms: f64) -> f64 {
    const DAY_MS: f64 = 86_400_000.0;
    ((now_ms / DAY_MS).floor() + 1.0) * DAY_MS
}

#[cfg(test)]
mod tests {
    use super::*;

    const FETCHED: &str = "2026-12-13T19:42:10Z";

    fn now_plus(seconds: f64) -> f64 {
        rfc3339_ms(FETCHED).unwrap() + seconds * 1000.0
    }

    fn fixture() -> Feed {
        Feed::parse(include_str!("../../live/fixtures/sunday-in-progress.json")).unwrap()
    }

    #[test]
    fn reads_the_workers_fixture() {
        let feed = fixture();
        assert_eq!(feed.state, "live");
        assert!(feed.any_on());
        assert_eq!(feed.next_poll_seconds(), 15);
    }

    #[test]
    fn a_fresh_game_shows_score_quarter_and_clock() {
        let score = fixture().score("2026_15_DET_MIN", now_plus(8.0)).unwrap();
        assert_eq!(score.line, "Lions 17, Vikings 14");
        assert_eq!(score.detail, "Q3 4:12");
        assert!(score.on);
        assert!(!score.delayed);
        let status = fixture().status(now_plus(8.0)).unwrap();
        assert_eq!(
            status.text,
            "Live scores updated 8 seconds ago, from made-up test data."
        );
        assert!(!status.delayed);
    }

    #[test]
    fn past_30_seconds_it_says_delayed() {
        let score = fixture().score("2026_15_DET_MIN", now_plus(45.0)).unwrap();
        assert!(score.delayed);
        assert!(fixture().status(now_plus(45.0)).unwrap().delayed);
    }

    #[test]
    fn past_2_minutes_live_scores_come_down_but_finals_stay() {
        let feed = fixture();
        assert_eq!(feed.score("2026_15_DET_MIN", now_plus(121.0)), None);
        assert_eq!(feed.score("2026_15_TB_ATL", now_plus(121.0)), None);
        let fin = feed.score("2026_15_JAX_HOU", now_plus(121.0)).unwrap();
        assert_eq!(fin.detail, "Final");
        assert!(!fin.on);
        assert!(
            feed.status(now_plus(121.0))
                .unwrap()
                .text
                .contains("hidden")
        );
    }

    #[test]
    fn halftime_and_disputed_finals_say_so() {
        let mut feed = fixture();
        assert_eq!(
            feed.score("2026_15_TB_ATL", now_plus(1.0)).unwrap().detail,
            "Halftime"
        );
        for g in &mut feed.games {
            if g.id == "2026_15_JAX_HOU" {
                g.final_check = "disputed".to_string();
            }
        }
        assert_eq!(
            feed.score("2026_15_JAX_HOU", now_plus(1.0)).unwrap().detail,
            "Final, being checked"
        );
    }

    #[test]
    fn one_failed_poll_hides_nothing_until_the_scores_are_2_minutes_old() {
        let mut feed = fixture();
        feed.state = "stale".to_string();
        let shown = |age| {
            feed.score("2026_15_DET_MIN", now_plus(age))
                .map(|s| (s.line, s.delayed))
        };
        let line = "Lions 17, Vikings 14".to_string();
        assert_eq!(shown(16.0), Some((line.clone(), false)));
        assert_eq!(shown(45.0), Some((line, true)));
        assert_eq!(shown(121.0), None);
        let says = |age, words| {
            feed.status(now_plus(age))
                .is_some_and(|s| s.text.contains(words))
        };
        assert!(says(16.0, "updated 16 seconds ago"));
        assert!(says(121.0, "hidden"));
        assert!(feed.score("2026_15_JAX_HOU", now_plus(121.0)).is_some());
    }

    #[test]
    fn scores_that_stop_coming_say_why_once_they_are_hidden() {
        let feed = fixture();
        let says = |age, code| feed.status_or_why(now_plus(age), code).unwrap();
        for age in [16.0, 45.0] {
            let status = feed.status(now_plus(age));
            assert_eq!(
                feed.status_or_why(now_plus(age), Some("check 300030")),
                status
            );
        }
        assert!(says(45.0, Some("check 300030")).delayed);
        assert!(says(121.0, None).text.contains("hidden until"));
        assert_eq!(
            says(121.0, Some("check 300030")).text,
            "Live scores aren't reaching this page. We keep trying. (Code: check 300030)"
        );
        let paused = Feed {
            state: "paused".to_string(),
            ..feed.clone()
        };
        let line = paused.status_or_why(now_plus(121.0), Some("scores 503"));
        assert!(line.unwrap().text.contains("paused until"));
    }

    #[test]
    fn paused_and_no_source_show_no_scores() {
        let mut feed = fixture();
        feed.state = "paused".to_string();
        assert_eq!(feed.score("2026_15_JAX_HOU", now_plus(1.0)), None);
        assert_eq!(
            feed.status(now_plus(1.0)).unwrap().text,
            "Live scores are paused until Sun, Dec 13 · 7:00 PM ET."
        );
        feed.state = "no_source".to_string();
        assert_eq!(feed.score("2026_15_JAX_HOU", now_plus(1.0)), None);
        assert_eq!(feed.status(now_plus(1.0)), None);
    }

    #[test]
    fn scheduled_games_and_unknown_formats_show_nothing() {
        let feed = fixture();
        assert!(
            feed.games
                .iter()
                .filter(|g| g.state == "scheduled")
                .all(|g| feed.score(&g.id, now_plus(1.0)).is_none())
        );
        assert!(Feed::parse(r#"{"format":"bear-down-live/2","state":"live","source":"x","next_poll_seconds":15}"#).is_err());
    }

    #[test]
    fn polls_within_bounds() {
        let mut feed = fixture();
        feed.next_poll_seconds = 1;
        assert_eq!(feed.next_poll_seconds(), 15);
        feed.next_poll_seconds = 86_400;
        assert_eq!(feed.next_poll_seconds(), 3600);
    }

    #[test]
    fn push_is_for_every_page_or_only_those_that_try_it() {
        let mut feed = fixture();
        assert!(!feed.pushes(true), "no offer, as from an older Worker");
        for (offer, page, trying) in [
            ("on", true, true),
            ("try", false, true),
            ("later", false, false),
        ] {
            feed.push = Some(offer.to_string());
            assert_eq!(feed.pushes(false), page, "{offer}");
            assert_eq!(feed.pushes(true), trying, "{offer}");
        }
    }

    /// Cloudflare Pages sends `public/_headers`; its CSP must let the page
    /// read the live Worker, or every score is silently blocked.
    #[test]
    fn the_pages_csp_allows_reading_the_live_worker() {
        let headers = include_str!("../public/_headers");
        let connect = headers
            .lines()
            .find_map(|line| line.trim().strip_prefix("Content-Security-Policy:"))
            .and_then(|csp| {
                csp.split(';')
                    .map(str::trim)
                    .find_map(|d| d.strip_prefix("connect-src "))
            })
            .expect("_headers has a connect-src");
        let origin = LIVE_URL.strip_suffix("/v1/live/scoreboard.json").unwrap();
        assert!(connect.split(' ').any(|s| s == origin), "{connect}");
        // `https:` in a CSP does not cover `wss:`.
        let socket = SOCKET_URL.strip_suffix("/v1/live/socket").unwrap();
        assert!(connect.split(' ').any(|s| s == socket), "{connect}");
    }

    #[test]
    fn only_the_site_itself_uses_a_pass() {
        assert!(uses_pass(SITE_HOST));
        assert!(!uses_pass("localhost"));
        assert!(!uses_pass("jimhillr-bear-down.pages.dev"));
    }

    #[test]
    fn a_pass_is_renewed_a_minute_before_it_expires() -> Result<(), String> {
        let p = Pass::parse(r#"{"pass":"v1.a.b","expires_at":1000}"#)?;
        assert!(p.fresh(939_000.0));
        assert!(!p.fresh(940_000.0));
        assert!(Pass::parse(r#"{"error":"pass_unavailable"}"#).is_err());
        assert!(Pass::parse(r#"{"pass":"x","expires_at":1}"#).is_err());
        Ok(())
    }

    #[test]
    fn a_kept_pass_reads_back_the_same_and_is_used_only_while_fresh() -> Result<(), String> {
        let p = Pass::parse(r#"{"pass":"v1.a.b","expires_at":1000}"#)?;
        let left = Passes::default().with(&p).to_text();
        assert_eq!(Passes::parse(&left, 939_000.0).0, [p]);
        assert!(Passes::parse(&left, 940_000.0).0.is_empty());
        for bad in ["", r#"[{"pass":"x","expires_at":1000}]"#] {
            assert!(Passes::parse(bad, 0.0).0.is_empty(), "{bad}");
        }
        // An older page kept one alone.
        let one = r#"{"pass":"v1.a.b","expires_at":1000}"#;
        assert_eq!(Passes::parse(one, 0.0).0.len(), 1);
        Ok(())
    }

    /// Home Wi-Fi, mobile data and back: each network's pass stays.
    #[test]
    fn keeps_a_pass_for_each_of_the_last_few_networks() {
        let pass = |name: &str| Pass {
            pass: format!("v1.{name}"),
            expires_at: 1000.0,
        };
        let names = |passes: &Passes| {
            let all: Vec<String> = passes.0.iter().map(|p| p.pass.clone()).collect();
            all.join(" ")
        };
        let two = Passes::default().with(&pass("home")).with(&pass("road"));
        assert_eq!(names(&two), "v1.road v1.home");
        let back = two.with(&pass("home"));
        assert_eq!(names(&back), "v1.home v1.road");
        let full = back.with(&pass("work")).with(&pass("cafe"));
        assert_eq!(names(&full), "v1.cafe v1.work v1.home");
        assert_eq!(names(&full.without("v1.work")), "v1.cafe v1.home");
    }

    /// The Turnstile script and its frame load under the CSP.
    #[test]
    fn the_pages_csp_allows_turnstile() {
        let headers = include_str!("../public/_headers");
        let csp = headers
            .lines()
            .find_map(|line| line.trim().strip_prefix("Content-Security-Policy:"))
            .unwrap_or_default();
        for directive in ["script-src", "frame-src"] {
            let d = csp
                .split(';')
                .map(str::trim)
                .find(|d| d.starts_with(directive))
                .unwrap_or_default();
            assert!(
                d.split(' ')
                    .any(|s| s == "https://challenges.cloudflare.com"),
                "{directive}: {d}"
            );
        }
    }

    #[test]
    fn a_page_with_no_score_for_a_game_on_always_says_why() {
        const ON: &[&str] = &["2026_15_DET_MIN"];
        let now = now_plus(1.0);
        let line = |feed: Option<&Feed>, code| no_score(feed, code, ON, now).unwrap_or_default();
        assert_eq!(line(None, None), "Getting live scores…");
        assert_eq!(
            line(None, Some("check 300030")),
            "Live scores aren't reaching this page. We keep trying. (Code: check 300030)"
        );
        let mut feed = fixture();
        assert_eq!(no_score(Some(&feed), None, ON, now), None);
        for g in &mut feed.games {
            g.state = "scheduled".to_string();
        }
        assert_eq!(
            line(Some(&feed), None),
            "The live scores don't show this game as started yet. (Code: scheduled)"
        );
        feed.games.clear();
        assert!(line(Some(&feed), None).ends_with("(Code: not listed)"));
        // Nothing is on by the clock, so there is nothing to explain.
        assert_eq!(no_score(None, Some("offline"), &[], now), None);
    }
}
