//! The first live score is asked for before the app is here
//! (`public/first-score.js`, PERF-304), and the app takes over the answer:
//! [`take`] gives it once, to the first read of the scores, and
//! [`settled`] lets anything else that wants a pass wait for the one it
//! may bring, so the visitor check never runs twice. An answer that brings
//! none (cost decision 0007) leaves the check to the app, now that the score
//! is on screen.

use js_sys::{Promise, Reflect};
use serde::Deserialize;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;

use crate::live::{Feed, Pass};
use crate::live_poll::Miss;
use crate::sitepass;

/// Where `first-score.js` leaves what it asked for, on `window`.
const EARLY: &str = "bearDownFirst";

/// The Worker's answer (`bear_down/live/src/first.rs`). Its words for the
/// cards are for the script; the app words the scores itself.
#[derive(Debug, Deserialize)]
struct First {
    /// None when it was answered without one: the browser had no pass for
    /// this network.
    #[serde(default)]
    pass: Option<Pass>,
    scores: Feed,
}

fn get(target: &JsValue, name: &str) -> JsValue {
    Reflect::get(target, &name.into()).unwrap_or(JsValue::UNDEFINED)
}

/// What the script asked for, unless [`take`] has had it.
fn early() -> Option<JsValue> {
    let early = get(web_sys::window()?.as_ref(), EARLY);
    early.is_object().then_some(early)
}

async fn answer(early: &JsValue) -> Option<JsValue> {
    let promise: Promise = get(early, "answer").dyn_into().ok()?;
    JsFuture::from(promise).await.ok()
}

/// Waits until the script has its answer, if it asked, and says why when it
/// got no pass. Asking at once again would run the check twice.
pub async fn settled() -> Result<(), Miss> {
    let Some(early) = early() else {
        return Ok(());
    };
    let Some(answer) = answer(&early).await else {
        return Ok(());
    };
    match get(&answer, "code").as_string() {
        Some(code) => Err(Miss::Other(code)),
        None => Ok(()),
    }
}

/// What the script waits for now, such as "check"; `None` when it isn't.
pub fn waits() -> Option<String> {
    get(&early()?, "waits").as_string()
}

/// The script's answer, once: the scores or why there are none. `None` when
/// it didn't ask, or left it to the app: with no game on, or with a kept
/// pass that has no calls left this minute, which the app replaces.
pub async fn take() -> Option<Result<Feed, Miss>> {
    let early = early()?;
    let answer = answer(&early).await;
    if let Some(window) = web_sys::window() {
        let _ = Reflect::set(&window, &EARLY.into(), &JsValue::UNDEFINED);
    }
    let answer = answer?;
    if get(&answer, "later").is_truthy() {
        return None;
    }
    let status = get(&answer, "status").as_f64().unwrap_or_default();
    if status == 429.0 && !get(&answer, "minted").is_truthy() {
        return None;
    }
    let text = get(&answer, "text").as_string().unwrap_or_default();
    let code = get(&answer, "code").as_string();
    Some(understand(status, &text, code).map(|first| {
        if let Some(pass) = first.pass {
            sitepass::use_now(pass);
        }
        first.scores
    }))
}

fn understand(status: f64, text: &str, code: Option<String>) -> Result<First, Miss> {
    let unreadable = || Miss::Other("scores unreadable".to_string());
    match status {
        200.0 => {
            let first: First = serde_json::from_str(text).map_err(|_| unreadable())?;
            if first.scores.is_known() && first.pass.as_ref().is_none_or(Pass::is_one) {
                Ok(first)
            } else {
                Err(unreadable())
            }
        }
        403.0 => Err(Miss::Refused),
        429.0 => Err(Miss::SlowDown),
        0.0 => Err(Miss::Other(code.unwrap_or_else(|| "scores".to_string()))),
        other => Err(Miss::Other(format!("scores {other}"))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::live;

    const SCRIPT: &str = include_str!("../public/first-score.js");

    fn text(format: &str) -> String {
        let scores = include_str!("../../live/fixtures/sunday-in-progress.json")
            .replace("bear-down-live/1", format);
        format!(r#"{{"pass":{{"pass":"v1.a.b","expires_at":5}},"cards":{{}},"scores":{scores}}}"#)
    }

    #[test]
    fn an_answer_may_bring_no_pass_but_never_a_bad_one() {
        let answered = text("bear-down-live/1");
        let without = answered.replace(r#""pass":{"pass":"v1.a.b","expires_at":5},"#, "");
        let first = understand(200.0, &without, None);
        assert!(first.is_ok_and(|first| first.pass.is_none() && first.scores.any_on()));
        let bad = answered.replace("v1.a.b", "x");
        assert!(understand(200.0, &bad, None).is_err());
    }

    #[test]
    fn reads_the_answer_or_why_there_is_none() {
        let good = understand(200.0, &text("bear-down-live/1"), None);
        assert!(good.is_ok_and(|first| first.scores.any_on()));
        let why = |status, text: &str, code: Option<&str>| {
            understand(status, text, code.map(str::to_owned))
                .map(|_| ())
                .unwrap_err()
        };
        let unreadable = Miss::Other("scores unreadable".into());
        assert_eq!(why(200.0, "<html>", None), unreadable);
        assert_eq!(why(200.0, &text("other/9"), None), unreadable);
        assert_eq!(why(403.0, "", None), Miss::Refused);
        assert_eq!(why(429.0, "", None), Miss::SlowDown);
        assert_eq!(why(503.0, "", None), Miss::Other("scores 503".into()));
        assert_eq!(
            why(0.0, "", Some("check 300030")),
            Miss::Other("check 300030".into())
        );
    }

    /// The script can't share the app's constants, so this keeps them alike.
    #[test]
    fn the_script_has_the_apps_addresses_keys_and_limits() {
        for (name, value) in [
            ("PATH", "\"/v1/live/first\"".to_string()),
            ("CHECK", format!("\"{}\"", sitepass::SCRIPT)),
            ("SITEKEY", format!("\"{}\"", live::TURNSTILE_SITEKEY)),
            ("PASSES", format!("\"{}\"", live::PASS_KEY)),
            ("KEPT", format!("\"{}\"", crate::kept::SCORES_KEY)),
            ("MOST_PASSES", live::MOST_PASSES.to_string()),
            ("MARGIN_SECONDS", live::PASS_MARGIN_SECONDS.to_string()),
            ("ANSWER_MS", sitepass::ANSWER_TIMEOUT_MS.to_string()),
            ("CHECK_MS", sitepass::TOKEN_TIMEOUT_MS.to_string()),
            ("DELAYED_SECONDS", live::DELAYED_AFTER_SECONDS.to_string()),
        ] {
            let line = format!("  var {name} = {value};\n");
            assert!(SCRIPT.contains(&line), "first-score.js should have {line}");
        }
        assert!(SCRIPT.contains(&format!("window.{EARLY} = ")));
    }

    /// The page runs the script first, and nothing waits for it.
    #[test]
    fn the_page_runs_it_at_once() {
        let index = include_str!("../index.html");
        let tag = r#"<script src="/first-score.js" async fetchpriority="high"></script>"#;
        let at = index.find(tag).expect("index.html runs first-score.js");
        assert!(at < index.find("<link rel=\"preload\"").unwrap_or_default());
        // It reads where the site and our API are from the links above it.
        let above = &index[..at];
        let api = live::FIRST_URL.strip_suffix("/v1/live/first").unwrap();
        for link in [
            format!(
                r#"<link rel="canonical" href="https://{}/">"#,
                live::SITE_HOST
            ),
            format!(r#"<link rel="preconnect" href="{api}" crossorigin>"#),
        ] {
            assert!(above.contains(&link), "{link} comes before the script");
        }
        assert_eq!(index.matches(r#"rel="preconnect""#).count(), 2);
    }
}
