//! The odds API on the page (Bear Down decision 0019 point 6). The page
//! shows the build's copy of the guide (`rooting.json` or
//! `teams/<team>.json`, and the prerender in `index.html`) at first paint,
//! then reads `GET /v1/odds/<team>.json` from the live Worker with its site
//! pass and swaps in the API's guide when its inputs key is newer, so a
//! final can reach fans without a deploy. When the API doesn't answer the
//! page keeps the copy and says how old it is. [`choose`] and [`stale_note`]
//! are pure and tested natively; [`fetch`] does the reading.

use crate::data::{Rooting, timestamp};
use crate::live::{self, rfc3339_ms};
use crate::sitepass;

/// The odds routes on the live Worker; `public/_headers` already allows
/// its origin in `connect-src`.
const ODDS_URL: &str = "https://bear-down-live.jimhillr.com/v1/odds/";

/// `GET /v1/odds/<team>.json` for `team`.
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
                guide: Ok(api.clone()),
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

/// "Couldn't check for newer odds. These are from 2026-12-14 13:05 UTC,
/// 3 hours ago." at `now_ms`.
pub fn stale_note(generated_at: &str, now_ms: f64) -> String {
    let when = timestamp(generated_at);
    match rfc3339_ms(generated_at).map(|at| (now_ms - at) / 1000.0) {
        Some(age) => format!(
            "Couldn't check for newer odds. These are from {when}, {}.",
            age_words(age)
        ),
        None => format!("Couldn't check for newer odds. These are from {when}."),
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

/// Reads `team`'s current guide from the odds API with the site pass. Only
/// on the Bear Down site itself, where the pass works (`live::uses_pass`);
/// elsewhere, and when the API has no current odds (404), `Ok(None)`. After
/// a 403 the pass is dropped so the next read gets a new one.
pub async fn fetch(team: String) -> Result<Option<Rooting>, String> {
    let host = web_sys::window()
        .and_then(|w| w.location().hostname().ok())
        .unwrap_or_default();
    if !live::uses_pass(&host) {
        return Ok(None);
    }
    let pass = sitepass::pass().await?;
    let (status, text) = read(&url(&team), &pass).await?;
    match status {
        200 => Rooting::parse(&text).map(Some),
        404 => Ok(None),
        403 => {
            sitepass::forget();
            Err("The odds API refused the site pass.".to_string())
        }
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
            "https://bear-down-live.jimhillr.com/v1/odds/CHI.json"
        );
    }

    #[test]
    fn odds_origin_is_allowed_by_the_csp() {
        let headers = include_str!("../public/_headers");
        let origin = ODDS_URL.trim_end_matches("/v1/odds/");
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
            "Couldn't check for newer odds. These are from 2026-12-14 13:05 UTC, 3 hours ago."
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
}
