//! The one invitation shape (sparkhill decision 0008 item 8), as Blue Eel
//! carries it: a link to `/join` with the code in its fragment, which the
//! browser never sends to a server, also drawn as a QR code and spaced as
//! a short code to type. The `/join` page (`pages/join.rs`) keeps the code
//! in this tab's `sessionStorage` while the person signs in, asks the
//! Worker what kind of invitation it is with no token
//! ([`super::wire::JOIN_PATH`]), and accepts it signed in.

use super::wire::{Invitation, InvitationKind, JOIN_PATH, JoinAsk};
use crate::progress::js_string;
use crate::share::API_ORIGIN;

pub use crate::experts::setup::{BLUE_EEL, qr_path};

/// `sessionStorage` key holding the code while its person signs in: this
/// tab only, gone when it closes or the invitation is answered.
pub const STORAGE_KEY: &str = "blueeel.invitation";

/// What the link's fragment starts with.
const FRAGMENT: &str = "#code=";

/// The link that opens the invitation with `code`.
#[must_use]
pub fn link(code: &str) -> String {
    format!("{BLUE_EEL}/join{FRAGMENT}{code}")
}

/// JavaScript that returns the code this page was opened with: from the
/// fragment, kept in `sessionStorage` and dropped from the address bar, or
/// the one kept before a sign-in. Empty when there is none.
#[must_use]
pub fn take_js() -> String {
    format!(
        r"let code = '';
if (location.hash.startsWith({fragment})) {{
  code = location.hash.slice({len});
  try {{ sessionStorage.setItem({key}, code); }} catch (e) {{}}
  history.replaceState(history.state, '', location.pathname);
}} else {{
  try {{ code = sessionStorage.getItem({key}) || ''; }} catch (e) {{}}
}}
return code;",
        fragment = js_string(FRAGMENT),
        len = FRAGMENT.len(),
        key = js_string(STORAGE_KEY),
    )
}

/// JavaScript that keeps a typed `code` for the sign-in.
#[must_use]
pub fn keep_js(code: &str) -> String {
    format!(
        "try {{ sessionStorage.setItem({}, {}); }} catch (e) {{}}",
        js_string(STORAGE_KEY),
        js_string(code)
    )
}

/// JavaScript that forgets the code once the invitation is answered.
#[must_use]
pub fn forget_js() -> String {
    format!(
        "try {{ sessionStorage.removeItem({}); }} catch (e) {{}}",
        js_string(STORAGE_KEY)
    )
}

/// JavaScript that asks the Worker what `code` opens: a `POST` with no
/// token, no cookie and no referrer. Returns `{status, body}`.
#[must_use]
pub fn preview_js(code: &str) -> String {
    let ask = serde_json::to_string(&JoinAsk {
        code: code.to_owned(),
    })
    .unwrap_or_default();
    format!(
        r"try {{
  const response = await fetch({url}, {{
    method: 'POST',
    headers: {{'content-type': 'application/json'}},
    body: {body},
    credentials: 'omit',
    referrerPolicy: 'no-referrer',
  }});
  return JSON.stringify({{status: response.status, body: await response.text()}});
}} catch (e) {{
  return JSON.stringify({{status: -1, body: ''}});
}}",
        url = js_string(&format!("{API_ORIGIN}{JOIN_PATH}")),
        body = js_string(&ask),
    )
}

/// What the Worker's `status` and `body` mean: the invitation, or a
/// sentence for the person holding the code.
pub fn read(status: i64, body: &str) -> Result<Invitation, String> {
    match status {
        200 => serde_json::from_str(body).map_err(|_| UNEXPECTED.to_owned()),
        404 => Err(
            "That code isn't right or has expired. Ask whoever sent it for a new one.".to_owned(),
        ),
        429 => Err("That's a lot of codes from here. Wait a minute and try again.".to_owned()),
        503 => Err("Invitations aren't open yet. Try again later.".to_owned()),
        -1 => Err(
            "Blue Eel couldn't reach its server. Check the connection and try again.".to_owned(),
        ),
        _ => Err(UNEXPECTED.to_owned()),
    }
}

const UNEXPECTED: &str = "Blue Eel's server didn't answer as expected. Try again in a minute.";

/// How `kind` is spelled in the learner notice's `[[invitation]]`.
#[must_use]
pub fn kind_name(kind: InvitationKind) -> &'static str {
    match kind {
        InvitationKind::SecondGuardian => "second_guardian",
        InvitationKind::FollowLearner => "follow_learner",
        InvitationKind::ShareLearner => "share_learner",
    }
}

/// When an invitation that ends at `expires_at` ends, said from `now`
/// (both seconds since the Unix epoch).
#[must_use]
pub fn ends(expires_at: u64, now: u64) -> String {
    const DAY: u64 = 24 * 60 * 60;
    let left = expires_at.saturating_sub(now);
    match left.div_ceil(DAY) {
        0 => "It has ended.".to_owned(),
        1 if left <= DAY / 2 => "It ends by itself later today.".to_owned(),
        1 => "It ends by itself tomorrow.".to_owned(),
        days => format!("It ends by itself in {days} days."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::guardian_mode::typed;

    #[test]
    fn a_link_carries_the_code_in_its_fragment_only() {
        let link = link("K7M2QX9PWR");
        assert_eq!(link, "https://blue-eel.jimhillr.com/join#code=K7M2QX9PWR");
        // Nothing a server would see: no query, and the path is just /join.
        assert!(!link.contains('?'));
        // The page reads what follows `#code=` and checks it as typed.
        let carried = link.split_once(FRAGMENT).map(|(_, c)| c);
        assert_eq!(carried.and_then(typed).as_deref(), Some("K7M2QX9PWR"));
    }

    #[test]
    fn the_scripts_keep_the_code_in_this_tab_and_ask_with_no_token() {
        let take = take_js();
        assert!(take.contains("sessionStorage.setItem(\"blueeel.invitation\""));
        assert!(take.contains("history.replaceState"));
        assert!(!take.contains("localStorage"));
        assert!(forget_js().contains("removeItem(\"blueeel.invitation\")"));
        let ask = preview_js("K7M2QX9PWR");
        assert!(ask.contains("https://api.blue-eel.jimhillr.com/api/join"));
        assert!(ask.contains("'POST'") && ask.contains("credentials: 'omit'"));
        assert!(!ask.contains("authorization"));
        assert!(ask.contains(r#"{\"code\":\"K7M2QX9PWR\"}"#), "{ask}");
    }

    #[test]
    fn the_answer_reads_as_an_invitation_or_words() {
        let ok = read(200, r#"{"kind":"second_guardian","expires_at":100}"#).unwrap();
        assert_eq!(ok.kind, InvitationKind::SecondGuardian);
        for status in [404, 429, 503, -1, 500] {
            let words = read(status, "").unwrap_err();
            assert!(words.ends_with('.'), "{words}");
        }
        assert!(read(404, "").unwrap_err().contains("new one"));
        assert!(read(200, "not json").is_err());
    }

    #[test]
    fn the_end_is_said_in_days() {
        const DAY: u64 = 24 * 60 * 60;
        assert_eq!(ends(14 * DAY, 0), "It ends by itself in 14 days.");
        assert_eq!(ends(13 * DAY + 1, 0), "It ends by itself in 14 days.");
        assert_eq!(ends(DAY, 0), "It ends by itself tomorrow.");
        assert_eq!(ends(3600, 0), "It ends by itself later today.");
        assert_eq!(ends(5, 10), "It has ended.");
    }
}
