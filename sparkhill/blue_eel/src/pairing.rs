//! Pairing this device with a learner a guardian added (sparkhill decision
//! 0006 item 4). A guardian makes a one-time code in the management app
//! and shows it as a QR code of a pairing link, `#pair=v1;<code>`
//! (`sparkhill_tracing::pair_link`). Opened here, the pair prompt
//! (`components/pair_prompt.rs`) asks which learner on this device it is
//! for and sends the code once, with that learner's key: the same key
//! decision 0005's sharing made (`share.rs`), or a new random one. The
//! Worker keeps only the key's SHA-256 and answers the learner's nickname
//! and picture, which the device keeps to show them to tap.
//!
//! Nothing is sent until the adult taps Pair, and the Worker refuses every
//! pairing while guardian sign-up is switched off (`GUARDIAN_SIGN_UP`).

use crate::progress::js_string;
use crate::share::{MANAGE_ORIGIN, storage_key};

pub use sparkhill_tracing::avatars::avatar;
pub use sparkhill_tracing::pair_link::parse;

/// The Worker's route for pairing a device.
pub const PAIR_PATH: &str = "/api/learner/pair";

/// `localStorage` key for the learner `learner` on this device is paired
/// to: the Worker's answer, `{"nickname": "...", "avatar": "..."}`.
#[must_use]
pub fn paired_key(learner: &str) -> String {
    format!("blueeel.paired.{learner}")
}

/// The learner a device is paired to, as the Worker answers it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct Paired {
    pub nickname: String,
    pub avatar: String,
}

/// JavaScript that pairs `learner` on this device with `code` and returns
/// `{"status": 200, "body": "..."}` as a string. It makes the learner's
/// key if there is none yet, and keeps it, and the answer, only once the
/// Worker paired them.
#[must_use]
pub fn pair_js(learner: &str, code: &str) -> String {
    let store = js_string(&storage_key(learner));
    let paired = js_string(&paired_key(learner));
    let url = js_string(&format!("{MANAGE_ORIGIN}{PAIR_PATH}"));
    let body = js_string(&serde_json::json!({ "code": code }).to_string());
    format!(
        r"let saved = null;
try {{ saved = JSON.parse(localStorage.getItem({store}) || 'null'); }} catch (e) {{}}
if (!saved || !saved.key) {{
  const bytes = new Uint8Array(32);
  crypto.getRandomValues(bytes);
  saved = {{key: Array.from(bytes, b => b.toString(16).padStart(2, '0')).join(''), on: false}};
}}
try {{
  const response = await fetch({url}, {{
    method: 'POST',
    headers: {{'authorization': 'Learner ' + saved.key, 'content-type': 'application/json'}},
    body: {body},
    credentials: 'omit',
    referrerPolicy: 'no-referrer',
  }});
  const text = await response.text();
  if (response.status === 200) {{
    try {{ localStorage.setItem({store}, JSON.stringify(saved)); localStorage.setItem({paired}, text); }} catch (e) {{}}
  }}
  return JSON.stringify({{status: response.status, body: text}});
}} catch (e) {{
  return JSON.stringify({{status: -1, body: ''}});
}}"
    )
}

/// What [`pair_js`] returned: the learner, or a sentence for the adult.
///
/// # Errors
///
/// The sentence the prompt shows.
pub fn read(answer: &str) -> Result<Paired, String> {
    #[derive(serde::Deserialize)]
    struct Answer {
        status: i64,
        body: String,
    }
    let unexpected = || "Blue Eel couldn't pair this device. Try again in a minute.".to_owned();
    let Ok(answer) = serde_json::from_str::<Answer>(answer) else {
        return Err(unexpected());
    };
    match answer.status {
        200 => serde_json::from_str::<Paired>(&answer.body).map_err(|_| unexpected()),
        -1 => Err("Blue Eel couldn't reach its server. Check the connection, then open the link again.".to_owned()),
        503 => Err("Pairing isn't open yet.".to_owned()),
        404 => Err("That code isn't right or has expired. Ask the guardian for a new one; each code works once, for 10 minutes.".to_owned()),
        409 => Err("This device is paired to another learner. Their guardian unpairs it first, in the management app.".to_owned()),
        400 => Err("That learner already has 5 paired devices. Their guardian unpairs one first.".to_owned()),
        _ => Err(unexpected()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WIRE: &str = include_str!("../../blue_eel_manage_worker/tests/guardians-wire.json");

    fn answer(status: i64, body: &str) -> String {
        serde_json::json!({ "status": status, "body": body }).to_string()
    }

    #[test]
    fn the_worker_s_answer_reads_as_the_learner_and_their_picture() {
        #[derive(serde::Deserialize)]
        struct Wire {
            paired: serde_json::Value,
        }
        let wire: Wire = serde_json::from_str(WIRE).unwrap_or_else(|e| panic!("{e}"));
        let paired = read(&answer(200, &wire.paired.to_string()));
        let paired = paired.unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(paired.nickname, "Robin");
        assert_eq!(avatar(&paired.avatar).map(|a| a.label), Some("Otter"));
    }

    #[test]
    fn each_refusal_says_what_to_do() {
        assert_eq!(
            read(&answer(
                503,
                r#"{"error":"guardian accounts aren't open yet"}"#
            )),
            Err("Pairing isn't open yet.".to_owned())
        );
        for status in [-1, 400, 404, 409, 500] {
            let words = read(&answer(status, "")).err().unwrap_or_default();
            assert!(words.ends_with('.'), "{status}: {words}");
        }
        assert!(read("not json").is_err());
    }

    #[test]
    fn the_script_sends_only_the_code_with_the_learner_s_key() {
        let js = pair_js("Robin", "K7M2QX9PWR");
        assert!(js.contains("https://manage.blue-eel.jimhillr.com/api/learner/pair"));
        assert!(js.contains("'Learner ' + saved.key"));
        assert!(js.contains(r#"{\"code\":\"K7M2QX9PWR\"}"#), "{js}");
        assert!(js.contains("\"blueeel.share.Robin\""));
        assert!(js.contains("\"blueeel.paired.Robin\""));
        assert!(js.contains("credentials: 'omit'"));
        // A name that would break out of the string stays inside it.
        let odd = pair_js("Ro\"bin", "K7M2QX9PWR");
        assert!(odd.contains(r#""blueeel.share.Ro\"bin""#));
    }

    #[test]
    fn only_a_pairing_link_is_read() {
        assert_eq!(parse("#pair=v1;K7M2QX9PWR").as_deref(), Some("K7M2QX9PWR"));
        assert_eq!(parse("#setup=v1;tracing-check=points"), None);
    }
}
