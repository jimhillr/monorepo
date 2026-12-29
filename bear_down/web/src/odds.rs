//! The odds API on the page (Bear Down decision 0019 point 6). The page
//! shows the build's copy of the guide (`rooting.json` or
//! `teams/<team>.json`, and the prerender in `index.html`) at first paint,
//! then reads `GET /v1/site/odds/<team>.json` from the live Worker with its
//! site pass and swaps in the API's guide when its inputs key is newer, so a
//! final can reach fans without a deploy. That site-only route may answer a
//! provisional guide, made on a final both live sources agree on before
//! nflverse has it, and [`provisional_note`] says so (fast-guide-refresh
//! step 4, decision 0019 point 5). When the API doesn't answer the page keeps
//! the copy and says how old it is. While the page stays open, a game going
//! final on the live feed asks the API again a few minutes later, and then
//! until the key changes ([`Refresh`]), so a tab left open through a Sunday
//! picks up each final. [`choose`], [`overlay`], [`Refresh`], [`stale_note`]
//! and [`provisional_note`] are pure and tested natively; [`fetch`] does the
//! reading.

use std::collections::BTreeSet;

use bear_down_core::kickoff::moment_label;

use crate::data::Rooting;
use crate::kept;
use crate::live::{self, Feed, rfc3339_ms};
use crate::live_poll::Miss;
use crate::sitepass;

/// The odds routes on the live Worker; `public/_headers` already allows
/// its origin in `connect-src`.
const ODDS_URL: &str = "https://api.bear-down.jimhillr.com/v1/site/odds/";

/// `GET /v1/site/odds/<team>.json` for `team`.
pub fn url(team: &str) -> String {
    format!("{ODDS_URL}{team}.json")
}

/// What the page shows for this week: the guide, or why there is none, and
/// a note when the API couldn't be read and the guide is the build's copy.
#[derive(Clone, Debug, PartialEq)]
pub struct Shown {
    pub guide: Result<Rooting, String>,
    /// The copy's `generated_at` when the API failed; [`stale_note`] words it.
    pub stale_since: Option<String>,
}

/// Whether `api` is a newer computation of the same team's guide than
/// `copy`: another inputs key, and computed no earlier.
pub fn newer(copy: &Rooting, api: &Rooting) -> bool {
    if api.team != copy.team || api.inputs.is_none() || api.inputs == copy.inputs {
        return false;
    }
    match (
        rfc3339_ms(&copy.generated_at),
        rfc3339_ms(&api.generated_at),
    ) {
        (Some(copy_at), Some(api_at)) => api_at >= copy_at,
        _ => false,
    }
}

/// Picks what to show from the build's copy (`None` while it loads) and the
/// API's answer (`None` while it loads, `Ok(None)` when the page doesn't
/// read the API or it has no current odds).
pub fn choose(
    copy: Option<&Result<Rooting, String>>,
    api: Option<&Result<Option<Rooting>, String>>,
) -> Option<Shown> {
    let fresh = match api {
        Some(Ok(Some(r))) => Some(r),
        _ => None,
    };
    let failed = matches!(api, Some(Err(_)));
    match copy {
        Some(Ok(copy)) => Some(match fresh {
            Some(api) if newer(copy, api) => Shown {
                guide: Ok(api.clone().with_proven_from(copy)),
                stale_since: None,
            },
            _ => Shown {
                guide: Ok(copy.clone()),
                stale_since: failed.then(|| copy.generated_at.clone()),
            },
        }),
        // The copy didn't load but the API did: show the API's.
        Some(Err(e)) => Some(Shown {
            guide: fresh.cloned().ok_or_else(|| e.clone()),
            stale_since: None,
        }),
        None => None,
    }
}

/// What the page shows once a re-read while it was open ([`Refresh`]) found
/// `refreshed`: that guide when it is newer than what `shown` has, with no
/// stale note (the API just answered), else `shown` as it is. Another
/// team's guide never replaces the picked team's ([`newer`]).
pub fn overlay(shown: Option<Shown>, refreshed: Option<&Rooting>) -> Option<Shown> {
    match (shown, refreshed) {
        (Some(Shown { guide: Ok(now), .. }), Some(r)) if newer(&now, r) => Some(Shown {
            guide: Ok(r.clone().with_proven_from(&now)),
            stale_since: None,
        }),
        (shown, _) => shown,
    }
}

/// The first re-read after a final: the computation the final starts takes
/// a minute or two (decision 0019 point 7), so asking at once would only
/// find the old key.
pub const FIRST_READ_AFTER_MS: f64 = 3.0 * 60_000.0;
/// Then again this often while the key hasn't changed, for a computation
/// that waits on nflverse (point 5).
pub const RETRY_EVERY_MS: f64 = 5.0 * 60_000.0;
/// Reads after one burst of finals before giving up until the next final:
/// 3, 8 and 13 minutes after it.
pub const READS_PER_BURST: u32 = 3;
/// Re-reads in one page load, whatever happens: a tab open through a whole
/// Sunday's three windows of finals stays near the per-fan budget of
/// decision 0019 (about 32 Worker requests a month).
pub const READS_PER_OPEN: u32 = 6;

/// When to read the odds API again while the page is open. It watches the
/// live feed for games going final; finals close together share one burst
/// of reads, which starts [`FIRST_READ_AFTER_MS`] after the latest of them
/// and ends when a read finds a newer key or after [`READS_PER_BURST`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Refresh {
    /// Games seen final; `None` until the first feed, whose finals the
    /// page's opening read already covers.
    finals: Option<BTreeSet<String>>,
    /// When the next read is due, if one is.
    due_ms: Option<f64>,
    /// Reads in this burst.
    burst: u32,
    /// Reads in this page load.
    total: u32,
}

impl Refresh {
    /// Takes in a feed read at `now_ms`; a game final for the first time
    /// (re)starts the burst.
    pub fn on_feed(&mut self, feed: &Feed, now_ms: f64) {
        let finals: BTreeSet<String> = feed
            .games
            .iter()
            .filter(|g| g.state == "final")
            .map(|g| g.id.clone())
            .collect();
        let Some(seen) = &mut self.finals else {
            self.finals = Some(finals);
            return;
        };
        let before = seen.len();
        seen.extend(finals);
        if seen.len() > before && self.total < READS_PER_OPEN {
            self.due_ms = Some(now_ms + FIRST_READ_AFTER_MS);
            self.burst = 0;
        }
    }

    /// Whether a read is due at `now_ms`.
    pub fn due(&self, now_ms: f64) -> bool {
        self.due_ms.is_some_and(|at| now_ms >= at)
    }

    /// Takes in a read at `now_ms` that did (`found`) or didn't find a newer
    /// key, or failed, and plans the next one.
    pub fn after_read(&mut self, found: bool, now_ms: f64) {
        self.burst += 1;
        self.total += 1;
        self.due_ms = (!found && self.burst < READS_PER_BURST && self.total < READS_PER_OPEN)
            .then_some(now_ms + RETRY_EVERY_MS);
    }
}

/// "Couldn't check for newer odds. These are from Mon, Dec 14 · 8:05 AM ET,
/// 3 hours ago." at `now_ms`.
pub fn stale_note(generated_at: &str, now_ms: f64) -> String {
    let when = moment_label(generated_at);
    match rfc3339_ms(generated_at).map(|at| (now_ms - at) / 1000.0) {
        Some(age) => format!(
            "Couldn't check for newer odds. These are from {when}, {}.",
            age_words(age)
        ),
        None => format!("Couldn't check for newer odds. These are from {when}."),
    }
}

/// What the page says under a provisional guide: these odds already count
/// a final from live scores that the official results (nflverse) don't
/// have yet. `None` for an ordinary guide.
pub fn provisional_note(guide: &Rooting) -> Option<String> {
    match guide.provisional.len() {
        0 => None,
        1 => Some(
            "These odds include a final score from live scores that the official results don't have yet."
                .to_string(),
        ),
        n => Some(format!(
            "These odds include {n} final scores from live scores that the official results don't have yet."
        )),
    }
}

/// `seconds` as "just now", "5 minutes ago", "3 hours ago" or "2 days ago".
fn age_words(seconds: f64) -> String {
    // Whole units; an age past u32::MAX seconds isn't a real page.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let whole = |unit: f64| (seconds.max(0.0) / unit).floor() as u32;
    let (n, unit) = match seconds {
        s if s < 60.0 => return "just now".to_string(),
        s if s < 3600.0 => (whole(60.0), "minute"),
        s if s < 86_400.0 => (whole(3600.0), "hour"),
        _ => (whole(86_400.0), "day"),
    };
    let s = if n == 1 { "" } else { "s" };
    format!("{n} {unit}{s} ago")
}

/// [`fetch`] as the page opens: what the API said moments ago, if this tab
/// asked then (`kept.rs`), so a reload doesn't ask each time.
pub async fn open(team: String) -> Result<Option<Rooting>, String> {
    match kept::odds(&team) {
        Some(answer) => understand(answer),
        None => fetch(team).await,
    }
}

/// Reads `team`'s current guide from the odds API with the site pass. Only
/// on the Bear Down site itself, where the pass works (`live::uses_pass`);
/// elsewhere, and when the API has no current odds (404), `Ok(None)`. After
/// a 403, which a pass gets once the fan's address changes, or a 429 on a
/// pass from the browser's storage ([`sitepass::replaces`]), it reads again at
/// once with a new pass, once.
pub async fn fetch(team: String) -> Result<Option<Rooting>, String> {
    let host = web_sys::window()
        .and_then(|w| w.location().hostname().ok())
        .unwrap_or_default();
    if !live::uses_pass(&host) {
        return Ok(None);
    }
    let answer = ask(&team).await;
    kept::keep_odds(&team, &answer);
    understand(answer)
}

/// The API's status and body for `team`, read again with a new pass where
/// one may help.
async fn ask(team: &str) -> Result<(u16, String), String> {
    let no_pass = |e| format!("no site pass: {e:?}");
    let mut pass = sitepass::pass().await.map_err(no_pass)?;
    let (mut status, mut text) = read(&url(team), &pass).await?;
    let miss = match status {
        403 => Some(Miss::Refused),
        429 => Some(Miss::SlowDown),
        _ => None,
    };
    if miss.is_some_and(|m| sitepass::replaces(&m, &pass)) {
        sitepass::forget(&pass);
        pass = sitepass::pass().await.map_err(no_pass)?;
        (status, text) = read(&url(team), &pass).await?;
    }
    if status == 403 {
        sitepass::forget(&pass);
    }
    Ok((status, text))
}

/// The guide in the API's answer, or why there is none.
fn understand(answer: Result<(u16, String), String>) -> Result<Option<Rooting>, String> {
    let (status, text) = answer?;
    match status {
        200 => Rooting::parse(&text).map(Some),
        404 => Ok(None),
        403 => Err("The odds API refused the site pass.".to_string()),
        other => Err(format!("The odds API answered {other}.")),
    }
}

/// One `GET` with the pass, answering the status and the body. The
/// browser's cache keeps the API's `ETag` and `max-age`. No cookies or
/// credentials.
async fn read(url: &str, pass: &str) -> Result<(u16, String), String> {
    use wasm_bindgen::JsCast;
    use wasm_bindgen_futures::JsFuture;

    let js = |e: wasm_bindgen::JsValue| format!("{e:?}");
    let window = web_sys::window().ok_or("no browser window")?;
    let init = web_sys::RequestInit::new();
    init.set_mode(web_sys::RequestMode::Cors);
    init.set_credentials(web_sys::RequestCredentials::Omit);
    let headers = js_sys::Object::new();
    js_sys::Reflect::set(
        &headers,
        &"Authorization".into(),
        &format!("Bearer {pass}").into(),
    )
    .map_err(js)?;
    init.set_headers(&headers);
    let response: web_sys::Response = JsFuture::from(window.fetch_with_str_and_init(url, &init))
        .await
        .map_err(js)?
        .dyn_into()
        .map_err(js)?;
    let text = JsFuture::from(response.text().map_err(js)?)
        .await
        .map_err(js)?
        .as_string()
        .unwrap_or_default();
    Ok((response.status(), text))
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;

    const COPY: &str = include_str!("../public/rooting.json");

    fn copy() -> Rooting {
        let mut r = Rooting::parse(COPY).expect("sample parses");
        r.generated_at = "2026-12-14T13:05:00Z".to_string();
        r.inputs = Some("a".repeat(32));
        r
    }

    fn api(inputs: &str, at: &str) -> Rooting {
        let mut r = copy();
        r.inputs = Some(inputs.to_string());
        r.generated_at = at.to_string();
        r
    }

    #[test]
    fn url_names_the_team() {
        assert_eq!(
            url("CHI"),
            "https://api.bear-down.jimhillr.com/v1/site/odds/CHI.json"
        );
    }

    #[test]
    fn odds_origin_is_allowed_by_the_csp() {
        let headers = include_str!("../public/_headers");
        let origin = ODDS_URL.trim_end_matches("/v1/site/odds/");
        assert!(headers.contains(origin), "connect-src lacks {origin}");
    }

    #[test]
    fn a_new_key_computed_later_is_newer() {
        let c = copy();
        assert!(newer(&c, &api(&"b".repeat(32), "2026-12-14T16:00:00Z")));
        // Same time, other key: the API's is the current one.
        assert!(newer(&c, &api(&"b".repeat(32), "2026-12-14T13:05:00Z")));
    }

    #[test]
    fn the_same_key_an_older_one_or_another_team_is_not_newer() {
        let c = copy();
        assert!(!newer(&c, &api(&"a".repeat(32), "2026-12-14T16:00:00Z")));
        assert!(!newer(&c, &api(&"b".repeat(32), "2026-12-13T16:00:00Z")));
        let mut other = api(&"b".repeat(32), "2026-12-14T16:00:00Z");
        other.team = "GB".to_string();
        assert!(!newer(&c, &other));
        let mut keyless = api("", "2026-12-14T16:00:00Z");
        keyless.inputs = None;
        assert!(!newer(&c, &keyless));
    }

    #[test]
    fn shows_the_copy_until_the_api_answers_newer() {
        let c = Ok(copy());
        let shown = choose(Some(&c), None).expect("copy shown");
        assert_eq!(shown.guide, c);
        assert_eq!(shown.stale_since, None);
        let fresh = api(&"b".repeat(32), "2026-12-14T16:00:00Z");
        let shown = choose(Some(&c), Some(&Ok(Some(fresh.clone())))).expect("shown");
        assert_eq!(shown.guide, Ok(fresh));
        assert_eq!(shown.stale_since, None);
        // The same computation: keep the copy, nothing to say.
        let same = choose(Some(&c), Some(&Ok(Some(copy())))).expect("shown");
        assert_eq!(same.guide, c);
        assert_eq!(same.stale_since, None);
        // Off the site, or no current odds: the copy, nothing to say.
        let none = choose(Some(&c), Some(&Ok(None))).expect("shown");
        assert_eq!(none.stale_since, None);
    }

    #[test]
    fn a_failed_api_keeps_the_copy_and_says_how_old() {
        let c = Ok(copy());
        let shown = choose(Some(&c), Some(&Err("503".to_string()))).expect("shown");
        assert_eq!(shown.guide, c);
        assert_eq!(shown.stale_since.as_deref(), Some("2026-12-14T13:05:00Z"));
    }

    #[test]
    fn the_api_stands_in_when_the_copy_fails() {
        let fresh = api(&"b".repeat(32), "2026-12-14T16:00:00Z");
        let failed: Result<Rooting, String> = Err("404".to_string());
        let shown = choose(Some(&failed), Some(&Ok(Some(fresh.clone())))).expect("shown");
        assert_eq!(shown.guide, Ok(fresh));
        let shown = choose(Some(&failed), None).expect("shown");
        assert_eq!(shown.guide, failed);
        assert_eq!(choose(None, None), None);
    }

    #[test]
    fn the_note_says_when_and_how_long_ago() {
        let at = "2026-12-14T13:05:00Z";
        let now = rfc3339_ms(at).expect("parses");
        assert_eq!(
            stale_note(at, now + 3.0 * 3_600_000.0),
            "Couldn't check for newer odds. These are from Mon, Dec 14 · 8:05 AM ET, 3 hours ago."
        );
        assert_eq!(age_words(10.0), "just now");
        assert_eq!(age_words(60.0), "1 minute ago");
        assert_eq!(age_words(150.0), "2 minutes ago");
        assert_eq!(age_words(86_400.0 * 2.5), "2 days ago");
        assert_eq!(
            stale_note("soon", now),
            "Couldn't check for newer odds. These are from soon."
        );
    }
    #[test]
    fn a_provisional_guide_says_so() {
        let mut guide = copy();
        assert_eq!(provisional_note(&guide), None);
        guide.provisional = vec!["2026_15_GB_CHI".to_string()];
        assert_eq!(
            provisional_note(&guide).as_deref(),
            Some(
                "These odds include a final score from live scores that the official results don't have yet."
            )
        );
        guide.provisional.push("2026_15_DAL_PHI".to_string());
        assert!(
            provisional_note(&guide).is_some_and(|note| note.contains("include 2 final scores"))
        );
    }

    /// A feed with `finals` final and one game still on.
    fn feed(finals: &[&str]) -> Feed {
        let game = |id: &str, state: &str| {
            format!(
                r#"{{"id":"{id}","state":"{state}","away":"SEA","home":"SF","away_score":1,"home_score":2,"period":4}}"#
            )
        };
        let mut games: Vec<String> = finals.iter().map(|id| game(id, "final")).collect();
        games.push(game("on", "in_progress"));
        Feed::parse(&format!(
            r#"{{"format":"bear-down-live/1","state":"live","source":"balldontlie","next_poll_seconds":15,"games":[{}]}}"#,
            games.join(",")
        ))
        .expect("feed parses")
    }

    const MIN: f64 = 60_000.0;

    #[test]
    fn a_newer_refresh_replaces_what_is_shown_and_its_note() {
        let shown = Shown {
            guide: Ok(copy()),
            stale_since: Some("2026-12-14T13:05:00Z".to_string()),
        };
        let fresh = api(&"b".repeat(32), "2026-12-14T16:00:00Z");
        assert_eq!(
            overlay(Some(shown.clone()), Some(&fresh)),
            Some(Shown {
                guide: Ok(fresh.clone()),
                stale_since: None
            })
        );
        // Nothing read, the same key, or another team's: as it was.
        assert_eq!(overlay(Some(shown.clone()), None), Some(shown.clone()));
        assert_eq!(
            overlay(Some(shown.clone()), Some(&copy())),
            Some(shown.clone())
        );
        let mut other = fresh.clone();
        other.team = "GB".to_string();
        assert_eq!(overlay(Some(shown.clone()), Some(&other)), Some(shown));
        assert_eq!(overlay(None, Some(&fresh)), None);
    }

    #[test]
    fn finals_on_the_first_feed_ask_nothing() {
        let mut r = Refresh::default();
        r.on_feed(&feed(&["a", "b"]), 0.0);
        assert!(!r.due(60.0 * MIN));
        r.on_feed(&feed(&["a", "b"]), MIN);
        assert!(!r.due(60.0 * MIN));
    }

    #[test]
    fn a_new_final_asks_a_few_minutes_later_then_until_the_key_changes() {
        let mut r = Refresh::default();
        r.on_feed(&feed(&[]), 0.0);
        r.on_feed(&feed(&["a"]), MIN);
        assert!(!r.due(3.9 * MIN));
        assert!(r.due(4.0 * MIN));
        r.after_read(false, 4.0 * MIN);
        assert!(!r.due(8.9 * MIN));
        assert!(r.due(9.0 * MIN));
        r.after_read(true, 9.0 * MIN);
        assert!(!r.due(600.0 * MIN));
        assert_eq!(r.total, 2);
    }

    #[test]
    fn a_burst_gives_up_after_three_reads() {
        let mut r = Refresh::default();
        r.on_feed(&feed(&[]), 0.0);
        r.on_feed(&feed(&["a"]), 0.0);
        let mut now = 0.0;
        for _ in 0..READS_PER_BURST {
            now += 5.0 * MIN;
            assert!(r.due(now));
            r.after_read(false, now);
        }
        assert!(!r.due(600.0 * MIN));
    }

    #[test]
    fn finals_close_together_share_one_burst() {
        let mut r = Refresh::default();
        r.on_feed(&feed(&[]), 0.0);
        r.on_feed(&feed(&["a"]), 0.0);
        // Another final before the first read moves the read after it.
        r.on_feed(&feed(&["a", "b"]), 2.0 * MIN);
        assert!(!r.due(3.0 * MIN));
        assert!(r.due(5.0 * MIN));
    }

    #[test]
    fn one_page_load_reads_at_most_six_times() {
        let mut r = Refresh::default();
        r.on_feed(&feed(&[]), 0.0);
        let mut now = 0.0;
        let mut finals: Vec<String> = Vec::new();
        for i in 0..20 {
            finals.push(format!("g{i}"));
            let ids: Vec<&str> = finals.iter().map(String::as_str).collect();
            r.on_feed(&feed(&ids), now);
            now += 10.0 * MIN;
            if r.due(now) {
                r.after_read(false, now);
            }
        }
        assert_eq!(r.total, READS_PER_OPEN);
        assert!(!r.due(now + 600.0 * MIN));
    }
}
