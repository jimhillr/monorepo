//! Sharing one learner's practice with a Blue Eel expert (sparkhill
//! decision 0005). Off until an adult shares from the settings panel.
//!
//! Learners have no account, so the first time an adult shares, this
//! device makes a random key for the learner (32 bytes from
//! `crypto.getRandomValues`) and keeps it in `localStorage` with the
//! learner's other data, under [`storage_key`]. The management app's
//! Worker keeps only the key's SHA-256; the learner's name never leaves
//! the device. While at least one expert is on the list, Blue Eel sends
//! each finished tracing to the Worker ([`send_tracing_js`]): which letter
//! or word, whether the check passed it, and the drawing. Nothing else,
//! and nothing from before the adult shared.
//!
//! The calls go to [`MANAGE_ORIGIN`] only, which the Content Security
//! Policy names in `connect-src` (`../blue_eel_cloudflare/_headers`).

use crate::progress::js_string;

/// Where Blue Eel's API Worker answers (the old management app's host,
/// until the API moves to its own: `../issues/blue-eel-one-app-4-retire-manage-host.md`).
pub const MANAGE_ORIGIN: &str = "https://manage.blue-eel.jimhillr.com";

/// The Worker's route for sharing and stopping.
pub const GRANTS_PATH: &str = "/api/learner/grants";

/// The Worker's route for one finished tracing.
pub const TRACINGS_PATH: &str = "/api/learner/tracings";

/// `localStorage` key for `learner`'s sharing: `{"key": "<64 hex>", "on":
/// true}` once an adult has shared.
#[must_use]
pub fn storage_key(learner: &str) -> String {
    format!("blueeel.share.{learner}")
}

/// What the plain list says, item by item (decision 0002 item 11). The
/// settings panel shows it above the Share button, and the user guide and
/// privacy page say the same.
pub const WHAT_IS_SHARED: [(&str, &str); 4] = [
    (
        "What is shared",
        "From now on, for each letter and word this learner finishes: which one it was, whether Blue Eel's check passed it, and the drawing (the newest 3 of each are kept).",
    ),
    (
        "Who sees it",
        "Only the experts you add here, and only while Blue Eel has appointed them as experts. They see a code, never a name.",
    ),
    (
        "Never shared",
        "This learner's name, anything typed, and any practice from before you share.",
    ),
    (
        "How long",
        "Until you remove the expert. When the last expert is removed, or you tap Stop sharing, everything shared is deleted.",
    ),
];

/// JavaScript that calls [`GRANTS_PATH`] for `learner` and returns
/// `{"status": 200, "body": "..."}` as a string. `action` is the JSON to
/// `POST`, or `None` to read the list. A grant makes the learner's key if
/// there is none yet; reading or removing without a key answers 0 with
/// no request, since nothing was ever shared. After each answer the
/// stored `on` says whether any expert is on the list.
#[must_use]
pub fn grants_js(learner: &str, action: Option<&str>) -> String {
    let store = js_string(&storage_key(learner));
    let url = js_string(&format!("{MANAGE_ORIGIN}{GRANTS_PATH}"));
    let (method, body, may_create) = match action {
        Some(json) => (
            "POST",
            js_string(json),
            json.contains(r#""action":"grant""#),
        ),
        None => ("GET", "null".to_owned(), false),
    };
    format!(
        r#"let saved = null;
try {{ saved = JSON.parse(localStorage.getItem({store}) || 'null'); }} catch (e) {{}}
if (!saved || !saved.key) {{
  if (!{may_create}) return JSON.stringify({{status: 0, body: ''}});
  const bytes = new Uint8Array(32);
  crypto.getRandomValues(bytes);
  saved = {{key: Array.from(bytes, b => b.toString(16).padStart(2, '0')).join(''), on: false}};
}}
try {{
  const response = await fetch({url}, {{
    method: '{method}',
    headers: {{'authorization': 'Learner ' + saved.key, 'content-type': 'application/json'}},
    body: {body},
    credentials: 'omit',
    referrerPolicy: 'no-referrer',
  }});
  const text = await response.text();
  if (response.status === 200) {{
    try {{ saved.on = JSON.parse(text).experts.length > 0; }} catch (e) {{}}
    try {{ localStorage.setItem({store}, JSON.stringify(saved)); }} catch (e) {{}}
  }}
  return JSON.stringify({{status: response.status, body: text}});
}} catch (e) {{
  return JSON.stringify({{status: -1, body: ''}});
}}"#
    )
}

/// One finished tracing, as the Worker takes it. `recording` is the
/// canvas's recording JSON; only its guide lines and points are sent.
/// `None` when there is nothing to send (the recording doesn't parse).
#[must_use]
pub fn tracing_json(
    level: &str,
    expression: &str,
    passed: bool,
    technique: &str,
    lettering: &str,
    recording: &str,
) -> Option<String> {
    let recording: serde_json::Value = serde_json::from_str(recording).ok()?;
    let boundary = recording.get("boundary")?;
    let path = recording.get("path")?.as_array()?;
    if path.is_empty() {
        return None;
    }
    let keep = |v: &serde_json::Value, fields: &[&str]| {
        let mut out = serde_json::Map::new();
        for field in fields {
            if let Some(value) = v.get(*field) {
                out.insert((*field).to_owned(), value.clone());
            }
        }
        serde_json::Value::Object(out)
    };
    let boundary = keep(
        boundary,
        &["capLine", "meanLine", "baseLine", "beardLine", "bottom"],
    );
    let path: Vec<_> = path
        .iter()
        .map(|p| keep(p, &["x", "y", "type", "t"]))
        .collect();
    serde_json::to_string(&serde_json::json!({
        "level": level,
        "expression": expression,
        "passed": passed,
        "technique": technique,
        "lettering": lettering,
        "recording": { "boundary": boundary, "path": path },
    }))
    .ok()
}

/// JavaScript that sends `tracing` (from [`tracing_json`]) for `learner`,
/// only if an adult shared this learner with at least one expert. It
/// doesn't wait for the answer; a 403 (nobody on the list any more)
/// turns sending off.
#[must_use]
pub fn send_tracing_js(learner: &str, tracing: &str) -> String {
    let store = js_string(&storage_key(learner));
    let url = js_string(&format!("{MANAGE_ORIGIN}{TRACINGS_PATH}"));
    let body = js_string(tracing);
    format!(
        r#"try {{
  const saved = JSON.parse(localStorage.getItem({store}) || 'null');
  if (saved && saved.key && saved.on) {{
    fetch({url}, {{
      method: 'POST',
      headers: {{'authorization': 'Learner ' + saved.key, 'content-type': 'application/json'}},
      body: {body},
      credentials: 'omit',
      referrerPolicy: 'no-referrer',
      keepalive: true,
    }}).then(r => {{
      if (r.status === 403) {{ saved.on = false; localStorage.setItem({store}, JSON.stringify(saved)); }}
    }}).catch(() => {{}});
  }}
}} catch (e) {{}}"#
    )
}

/// What the panel shows after a call.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Shared {
    /// The learner's code, as the expert sees it; empty before sharing.
    pub code: String,
    /// The experts' emails.
    pub experts: Vec<String>,
}

/// What [`grants_js`] returned: the list, or a sentence for the adult.
///
/// # Errors
///
/// The sentence the panel shows.
pub fn read(answer: &str) -> Result<Shared, String> {
    #[derive(serde::Deserialize)]
    struct Answer {
        status: i64,
        body: String,
    }
    #[derive(serde::Deserialize)]
    struct Body {
        code: String,
        experts: Vec<Expert>,
    }
    #[derive(serde::Deserialize)]
    struct Expert {
        email: String,
    }
    #[derive(serde::Deserialize)]
    struct Refusal {
        error: String,
    }
    let unexpected = || "Blue Eel couldn't reach the experts' server. Try again later.".to_owned();
    let Ok(answer) = serde_json::from_str::<Answer>(answer) else {
        return Err(unexpected());
    };
    match answer.status {
        0 => Ok(Shared::default()),
        200 => serde_json::from_str::<Body>(&answer.body)
            .map(|b| Shared {
                code: b.code,
                experts: b.experts.into_iter().map(|e| e.email).collect(),
            })
            .map_err(|_| unexpected()),
        400 | 403 | 404 | 429 | 503 => serde_json::from_str::<Refusal>(&answer.body)
            .map(|r| sentence(&r.error))
            .map_or_else(|_| Err(unexpected()), Err),
        _ => Err(unexpected()),
    }
}

/// `text` with a capital first letter and a full stop.
fn sentence(text: &str) -> String {
    let mut chars = text.chars();
    let mut out: String = chars
        .next()
        .map_or_else(String::new, |c| c.to_uppercase().collect());
    out.push_str(chars.as_str());
    if !out.ends_with('.') {
        out.push('.');
    }
    out
}

/// The `POST` body that shares with `email`.
#[must_use]
pub fn grant(email: &str, agreed: bool) -> String {
    serde_json::json!({ "action": "grant", "email": email, "agreed": agreed }).to_string()
}

/// The `POST` body that stops sharing with `email`.
#[must_use]
pub fn revoke(email: &str) -> String {
    serde_json::json!({ "action": "revoke", "email": email }).to_string()
}

/// The `POST` body that stops sharing with everyone.
pub const STOP: &str = r#"{"action":"stop"}"#;

#[cfg(test)]
mod tests {
    use super::*;

    const RECORDING: &str = r#"{"boundary":{"top":0,"capLine":10,"meanLine":40,"baseLine":70,"beardLine":100,"bottom":120},
        "path":[{"x":1,"y":2,"type":"start","t":0,"name":"Ada"},{"x":3,"y":4,"t":9}],"student":"Ada"}"#;

    #[test]
    fn a_tracing_sends_only_the_lines_and_the_points() {
        let json = tracing_json("letter", "a", true, "Tracing", "v2 (ideal)", RECORDING)
            .unwrap_or_default();
        assert!(!json.contains("Ada"), "{json}");
        assert!(!json.contains("top"));
        assert!(json.contains(r#""capLine":10"#) && json.contains(r#""type":"start""#));
        assert!(json.contains(r#""expression":"a""#) && json.contains(r#""passed":true"#));
        assert!(tracing_json("letter", "a", true, "T", "v2", "not json").is_none());
        assert!(
            tracing_json(
                "letter",
                "a",
                true,
                "T",
                "v2",
                r#"{"boundary":{},"path":[]}"#
            )
            .is_none()
        );
    }

    #[test]
    fn the_calls_go_only_to_the_management_origin_and_never_carry_the_name() {
        for js in [
            grants_js("Ada", None),
            grants_js("Ada", Some(&grant("ana@example.com", true))),
            send_tracing_js("Ada", "{}"),
        ] {
            assert!(js.contains("https://manage.blue-eel.jimhillr.com/api/learner/"));
            assert_eq!(js.matches("fetch(").count(), 1);
            assert!(js.contains("credentials: 'omit'"));
            // The name is only in the storage key, never in a request.
            assert!(!js.contains(r#"body: "Ada"#));
            assert!(js.contains(r#""blueeel.share.Ada""#));
        }
    }

    #[test]
    fn only_a_grant_makes_a_key_and_only_a_shared_learner_sends() {
        assert!(grants_js("Ada", Some(&grant("a@b.co", true))).contains("if (!true)"));
        assert!(grants_js("Ada", None).contains("if (!false)"));
        assert!(grants_js("Ada", Some(STOP)).contains("if (!false)"));
        assert!(grants_js("Ada", Some(&revoke("a@b.co"))).contains("if (!false)"));
        assert!(send_tracing_js("Ada", "{}").contains("saved.on"));
    }

    #[test]
    fn answers_become_the_list_or_a_sentence() {
        let ok = r#"{"status":200,"body":"{\"code\":\"ab12-cd34\",\"experts\":[{\"email\":\"ana@example.com\",\"granted_at\":1}]}"}"#;
        assert_eq!(
            read(ok),
            Ok(Shared {
                code: "ab12-cd34".into(),
                experts: vec!["ana@example.com".into()],
            })
        );
        assert_eq!(read(r#"{"status":0,"body":""}"#), Ok(Shared::default()));
        let refused = r#"{"status":404,"body":"{\"error\":\"that email isn't one of Blue Eel's domain experts\"}"}"#;
        assert_eq!(
            read(refused),
            Err("That email isn't one of Blue Eel's domain experts.".into())
        );
        assert!(read(r#"{"status":-1,"body":""}"#).is_err_and(|e| e.contains("couldn't reach")));
        assert!(read("nonsense").is_err());
        // The Worker's rate limit (threat SPK-T9) says to wait.
        let limited = r#"{"status":429,"body":"{\"error\":\"too many tries from this device; wait a minute and try again\"}"}"#;
        assert_eq!(
            read(limited),
            Err("Too many tries from this device; wait a minute and try again.".into())
        );
    }

    #[test]
    fn the_list_of_what_is_shared_says_what_never_leaves() {
        let all: String = WHAT_IS_SHARED.iter().map(|(_, words)| *words).collect();
        assert!(all.contains("drawing"));
        assert!(all.contains("name"));
        assert!(all.contains("deleted"));
    }
}
