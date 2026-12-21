//! A guardian's timed learner session (sparkhill decision 0006 item 4, as
//! amended 2026-12-13). Jim: "A guardian should sign in and then approve
//! learners access for a set amount of time in which that session is
//! approved for that amount of time. Any guardian specific features are
//! disabled (maybe we have a button for renabling guardian features gated
//! on reentering a password), for the time allotted at which time the
//! whole session would end and log out automatically."
//!
//! 1. A grown-up taps **Sign in or create an account** (the one sign-in of
//!    sparkhill decision 0008 item 3) and signs in at Auth0 with their
//!    jimhillr account. Every sign-in asks for the password or passkey
//!    afresh (`prompt=login`, `max_age=0`), so an Auth0 session left on the
//!    tablet never signs anyone in quietly. The code comes back to `/` and
//!    is swapped for an access token with PKCE ([`boot_js`]); the token
//!    lives only in the app's memory. Blue Eel then asks the API Worker who
//!    the account is (`crate::account`), and a guardian is anyone whose
//!    account says so.
//! 2. On **Start a session** (`pages/start_session.rs`, sparkhill decision
//!    0007 item 4) they pick the learner, what to practice, the sequence,
//!    the technique and the length, tap Start, and Blue Eel asks
//!    the API Worker to start the session ([`call_js`]). The
//!    session (which learner, their picture, when it ends) is kept in
//!    `localStorage` under [`STORAGE_KEY`], so a reload or a new tab stays
//!    locked until it ends.
//! 3. While it runs, the learner sees only practice: no left bar, no
//!    settings or setup links, nothing else of a guardian's. The header's
//!    **Grown-up** button signs the guardian in again to turn them back on.
//! 4. When the time is up (or the guardian ends it), Blue Eel forgets the
//!    session and the token, and signs out at Auth0 ([`sign_out_js`]).
//!
//! While a session runs, the learner's practice (progress, place and
//! modes) is kept under their ID (`settings::learner`), so two learners
//! sharing a tablet never mix.
//!
//! The guardian's sign-in asks for a second factor (the tenant's MFA
//! Action) at every session start and unlock, and a session lasts at most
//! 60 minutes (Jim chose "Keep MFA, 60-minute cap", decision 0006 item 4
//! amended 2026-12-14). [`ON`] is on since 2026-12-14; the lawyer review
//! (HUM-EQXE) is pending, not blocking (Jim, 2026-12-14). With it off, Blue
//! Eel sends nothing anywhere: [`boot_js`] reads only this device's own
//! storage. Debug builds (`mise run dev`, the Playwright tests) can turn it
//! on with `localStorage["blueeel.dev.guardian"] = "on"`; release builds
//! never read that key.

use crate::progress::js_string;
use crate::share::API_ORIGIN;
use serde::{Deserialize, Serialize};

/// The switch, on since 2026-12-14 (a needs-human PR); the Worker's
/// `GUARDIAN_SIGN_UP` is on too. Off hides Guardian sign-in and
/// guardian mode in release builds.
pub const ON: bool = true;

/// The shared jimhillr Auth0 tenant on its own sign-in domain, as it writes
/// `iss` (trailing slash) for a sign-in through that domain, the same as every
/// jimhillr app's.
pub const AUTH0_DOMAIN: &str = "https://account.jimhillr.com/";

/// Blue Eel's own Auth0 single-page application, from the `infra` auth0
/// stack's `blue_eel_product` client (`ManagementApi::product_app`), made by
/// Infra Apply on 2026-12-14. A public client ID, not a secret.
pub const CLIENT_ID: &str = "n9xLJ1kQfqMVt7KJknTYv0FfMRf67qfE";

/// The API Worker's API, which the guardian's token is for.
pub const AUDIENCE: &str = "https://jimhillr-blue-eel-manage.pages.dev/api";

/// The Worker's route for learner sessions.
pub const SESSION_PATH: &str = "/api/learner/session";

/// `localStorage` key for the running session.
pub const STORAGE_KEY: &str = "blueeel.learner_session";

/// `sessionStorage` key for a sign-in on its way to Auth0 and back.
const PENDING_KEY: &str = "blueeel.guardian_sign_in";

/// The debug builds' switch, in `localStorage`.
const DEV_KEY: &str = "blueeel.dev.guardian";

/// `sessionStorage` key that says a learner session just ended in this
/// tab, so the landing page can say so after the sign-out comes back
/// (sparkhill decision 0008 item 10). A word, no personal data.
const ENDED_KEY: &str = "blueeel.session_ended";

/// The session as Blue Eel keeps it on the device: no token, no name the
/// guardian didn't give the learner.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Session {
    pub learner: String,
    pub nickname: String,
    pub avatar: String,
    /// Seconds since the Unix epoch.
    pub ends_at: u64,
}

/// One learner's picture to tap, as the Worker sends it.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Learner {
    pub id: String,
    pub nickname: String,
    pub avatar: String,
}

/// The Worker's answer to `GET` [`SESSION_PATH`].
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct Page {
    pub learners: Vec<Learner>,
    pub lengths: Vec<u16>,
}

/// What every sign-in asks Auth0 for: only who the person is. It is the
/// least any role needs (sparkhill decision 0008 item 3): the API Worker
/// reads the roles from Blue Eel's own records, and the verified email it
/// needs (a guardian's sign-up, an expert's request) comes in the access
/// token from the tenant's Action, whatever the scope. No ID token claims
/// are read, so no name or email is asked for here.
pub const SCOPE: &str = "openid";

/// `sessionStorage` key that says an adult was signed in on this tab. It
/// holds no token and no name, only `1`, so that after a reload Blue Eel
/// can say the person was signed out (decision 0008 item 10).
pub const SIGNED_IN_KEY: &str = "blueeel.signed_in";

/// The page to come back to after signing in: a path on this site, or
/// `/` for anything else, so a sign-in can never send someone off it.
#[must_use]
pub fn return_to(path: &str) -> String {
    let safe = path.starts_with('/')
        && !path.starts_with("//")
        && !path.contains('\\')
        && path.chars().all(|c| c.is_ascii_graphic());
    if safe {
        path.to_owned()
    } else {
        "/".to_owned()
    }
}

/// What [`boot_js`] found when the app opened.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct Boot {
    /// The session on this device, if any (it may have ended).
    pub stored: Option<Session>,
    /// An access token, on the page load that finished a sign-in.
    pub token: Option<String>,
    /// Why a sign-in didn't finish: `denied`, `state` or `failed`.
    pub error: Option<String>,
    /// The debug builds' switch.
    pub dev: bool,
    /// The page the sign-in that finished on this load began on, to go
    /// back to ([`return_to`] checks it again).
    #[serde(default)]
    pub back: Option<String>,
    /// An adult was signed in on this tab before this load, and no
    /// sign-in finished on it: the reload signed them out.
    #[serde(default)]
    pub reloaded: bool,
}

impl Boot {
    /// What [`boot_js`] returned; nothing found when it didn't parse.
    #[must_use]
    pub fn parse(answer: &str) -> Boot {
        serde_json::from_str(answer).unwrap_or_default()
    }
}

/// Where the app stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Phase {
    /// No session: the device works as it always has.
    Off,
    /// An adult is signed in on this page load with no session running
    /// (a guardian picks a learner and a length here). `page` is what the
    /// Worker last said about their learners.
    Choosing { token: String, page: Page },
    /// A learner is practicing; guardian features are hidden. The token,
    /// while this page load still has it.
    Locked {
        session: Session,
        token: Option<String>,
    },
    /// The guardian signed in again: guardian features are back.
    Unlocked { session: Session, token: String },
}

impl Phase {
    /// The running session, if any.
    #[must_use]
    pub fn session(&self) -> Option<&Session> {
        match self {
            Phase::Locked { session, .. } | Phase::Unlocked { session, .. } => Some(session),
            Phase::Off | Phase::Choosing { .. } => None,
        }
    }

    /// The adult's access token, while one is signed in on this page load
    /// (before a session, or a guardian with guardian features back on).
    #[must_use]
    pub fn guardian_token(&self) -> Option<&str> {
        match self {
            Phase::Choosing { token, .. } | Phase::Unlocked { token, .. } => Some(token),
            Phase::Off | Phase::Locked { .. } => None,
        }
    }

    /// Whether guardian features (settings, setup links) are hidden.
    #[must_use]
    pub fn locked(&self) -> bool {
        matches!(self, Phase::Locked { .. })
    }
}

/// What to do once [`boot_js`] has answered, at `now` (seconds).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Next {
    /// Nothing to ask anyone.
    Stay(Phase),
    /// The stored session's time is up: forget it and sign out.
    SignOut,
    /// An adult signed in with no session running: ask the Worker who the
    /// account is, then open `back` or the home of their role.
    Account { token: String, back: Option<String> },
    /// A guardian signed in again during a session: check it's theirs.
    Unlock { session: Session, token: String },
    /// Nobody is signed in, but an adult was before the page reloaded:
    /// say so (decision 0008 item 10).
    Reloaded,
}

/// The step after boot.
#[must_use]
pub fn next(boot: Boot, now: u64) -> Next {
    match (boot.stored, boot.token) {
        (Some(session), _) if session.ends_at <= now => Next::SignOut,
        // Any sign-in during a session is a Grown-up's: it unlocks only
        // for one of the learner's guardians, whatever else they are.
        (Some(session), Some(token)) => Next::Unlock { session, token },
        // A learner never sees a sign-in or a word about one.
        (Some(session), None) => Next::Stay(Phase::Locked {
            session,
            token: None,
        }),
        (None, Some(token)) => Next::Account {
            token,
            back: boot.back.map(|b| return_to(&b)),
        },
        (None, None) if boot.reloaded && boot.error.is_none() => Next::Reloaded,
        (None, None) => Next::Stay(Phase::Off),
    }
}

/// Whether the Guardian sign-in is offered: the switch, with the client
/// made, or a debug build's own switch.
#[must_use]
pub fn available(dev: bool) -> bool {
    (ON && !CLIENT_ID.is_empty()) || (cfg!(debug_assertions) && dev)
}

/// What a learner sees about the time left: whole minutes, rounded up.
#[must_use]
pub fn time_left(ends_at: u64, now: u64) -> String {
    let seconds = ends_at.saturating_sub(now);
    match seconds.div_ceil(60) {
        0 => "Time's up".to_owned(),
        1 => "1 minute left".to_owned(),
        minutes => format!("{minutes} minutes left"),
    }
}

/// The sentence for a sign-in that didn't finish.
#[must_use]
pub fn sign_in_problem(error: &str) -> &'static str {
    match error {
        "denied" => "Sign-in was cancelled. Nothing changed.",
        "state" => "That sign-in didn't match this tablet. Please try again.",
        _ => "Sign-in didn't work. Check the connection and try again.",
    }
}

/// The Worker's error sentence, or one of ours for its status.
#[must_use]
pub fn problem(status: i64, body: &str) -> String {
    #[derive(Deserialize)]
    struct Error {
        error: String,
    }
    match serde_json::from_str::<Error>(body) {
        Ok(e) if status > 0 => format!("Blue Eel couldn't do that: {}.", e.error),
        _ if status == 503 => "Signing in isn't open yet.".to_owned(),
        _ => "Blue Eel couldn't reach its server. Check the connection and try again.".to_owned(),
    }
}

/// A call's answer: `{"status": 200, "body": "..."}` from [`call_js`].
#[derive(Debug, Default, Deserialize)]
pub struct Answer {
    pub status: i64,
    pub body: String,
}

impl Answer {
    #[must_use]
    pub fn parse(answer: &str) -> Answer {
        serde_json::from_str(answer).unwrap_or(Answer {
            status: -1,
            body: String::new(),
        })
    }
}

/// The Auth0 authorize URL without the per-sign-in values ([`sign_in_js`]
/// adds `state`, `nonce` and `code_challenge`). `origin` is the page's.
/// Auth0's page offers both signing in and creating an account.
#[must_use]
pub fn authorize_base(origin: &str) -> String {
    let params = [
        ("response_type", "code"),
        ("client_id", CLIENT_ID),
        ("redirect_uri", &redirect_uri(origin)),
        ("audience", AUDIENCE),
        ("scope", SCOPE),
        ("code_challenge_method", "S256"),
        // Always ask for the password or passkey again (decision 0006 item 4).
        ("prompt", "login"),
        ("max_age", "0"),
    ];
    let query: Vec<String> = params
        .iter()
        .map(|(k, v)| format!("{k}={}", encode(v)))
        .collect();
    format!("{AUTH0_DOMAIN}authorize?{}", query.join("&"))
}

/// Auth0's logout URL, which comes back to `origin`.
#[must_use]
pub fn logout_url(origin: &str) -> String {
    format!(
        "{AUTH0_DOMAIN}oidc/logout?client_id={}&post_logout_redirect_uri={}",
        encode(CLIENT_ID),
        encode(origin.trim_end_matches('/'))
    )
}

/// The callback: always the site root, as Auth0 matches it exactly.
fn redirect_uri(origin: &str) -> String {
    format!("{}/", origin.trim_end_matches('/'))
}

/// Percent-encodes everything but the unreserved characters.
fn encode(value: &str) -> String {
    value
        .bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                char::from(b).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// JavaScript that reads the stored session and, on the page load that
/// comes back from Auth0, swaps the code for a token (PKCE) and takes the
/// code out of the address. Returns a [`Boot`] as JSON. Sends nothing
/// unless this tablet started a sign-in.
#[must_use]
pub fn boot_js() -> String {
    let token_url = js_string(&format!("{AUTH0_DOMAIN}oauth/token"));
    format!(
        r#"const out = {{stored: null, token: null, error: null, dev: false, back: null, reloaded: false}};
try {{ out.stored = JSON.parse(localStorage.getItem({store}) || 'null'); }} catch (e) {{}}
if ({debug}) {{ try {{ out.dev = localStorage.getItem({dev}) === 'on'; }} catch (e) {{}} }}
let pending = null;
let was = false;
try {{ pending = JSON.parse(sessionStorage.getItem({pending}) || 'null'); sessionStorage.removeItem({pending}); }} catch (e) {{}}
try {{ was = sessionStorage.getItem({signed_in}) === '1'; sessionStorage.removeItem({signed_in}); }} catch (e) {{}}
const params = new URLSearchParams(location.search);
const state = params.get('state');
if (pending && state) {{
  out.back = typeof pending.back === 'string' ? pending.back : null;
  const code = params.get('code');
  const error = params.get('error');
  for (const k of ['code', 'state', 'error', 'error_description']) params.delete(k);
  const rest = params.toString();
  history.replaceState(null, '', location.pathname + (rest ? '?' + rest : '') + location.hash);
  if (state !== pending.state) out.error = 'state';
  else if (error) out.error = error === 'access_denied' ? 'denied' : 'failed';
  else if (code) {{
    try {{
      const response = await fetch({token_url}, {{
        method: 'POST',
        headers: {{'content-type': 'application/json'}},
        body: JSON.stringify({{grant_type: 'authorization_code', client_id: {client}, code_verifier: pending.verifier, code, redirect_uri: location.origin + '/'}}),
        credentials: 'omit',
        referrerPolicy: 'no-referrer',
      }});
      const body = await response.json();
      if (response.ok && typeof body.access_token === 'string') out.token = body.access_token;
      else out.error = 'failed';
    }} catch (e) {{ out.error = 'failed'; }}
  }}
}}
if (out.token) {{ try {{ sessionStorage.setItem({signed_in}, '1'); }} catch (e) {{}} }}
else out.reloaded = was && !pending;
return JSON.stringify(out);"#,
        store = js_string(STORAGE_KEY),
        debug = cfg!(debug_assertions),
        dev = js_string(DEV_KEY),
        pending = js_string(PENDING_KEY),
        signed_in = js_string(SIGNED_IN_KEY),
        client = js_string(CLIENT_ID),
    )
}

/// JavaScript that sends the browser to Auth0 to sign an adult in, with a
/// fresh PKCE verifier, state and nonce kept in `sessionStorage`, with the
/// page to come back to (`back`, through [`return_to`]).
#[must_use]
pub fn sign_in_js(back: &str) -> String {
    format!(
        r#"const word = () => {{
  const bytes = new Uint8Array(32);
  crypto.getRandomValues(bytes);
  return btoa(String.fromCharCode(...bytes)).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
}};
const verifier = word();
const state = word();
const nonce = word();
const digest = new Uint8Array(await crypto.subtle.digest('SHA-256', new TextEncoder().encode(verifier)));
const challenge = btoa(String.fromCharCode(...digest)).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
try {{ sessionStorage.setItem({pending}, JSON.stringify({{state, verifier, back: {back}}})); }} catch (e) {{ return 'no-storage'; }}
const base = {base_path} + '&redirect_uri=' + encodeURIComponent(location.origin + '/');
location.assign(base + '&state=' + state + '&nonce=' + nonce + '&code_challenge=' + challenge);
return 'ok';"#,
        pending = js_string(PENDING_KEY),
        base_path = js_string(&authorize_base("").replace("&redirect_uri=%2F", "")),
        back = js_string(&return_to(back)),
    )
}

/// JavaScript that calls [`SESSION_PATH`] with the guardian's token:
/// `GET` with no `action`, else `POST` it. Returns an [`Answer`].
#[must_use]
pub fn call_js(token: &str, action: Option<&str>) -> String {
    call_path_js(SESSION_PATH, token, action)
}

/// JavaScript that calls the API Worker's `path` with the
/// guardian's token, as [`call_js`] does for sessions.
#[must_use]
pub fn call_path_js(path: &str, token: &str, action: Option<&str>) -> String {
    let (method, body) = match action {
        Some(json) => ("POST", js_string(json)),
        None => ("GET", "null".to_owned()),
    };
    format!(
        r#"try {{
  const response = await fetch({url}, {{
    method: '{method}',
    headers: {{'authorization': 'Bearer ' + {token}, 'content-type': 'application/json'}},
    body: {body},
    credentials: 'omit',
    referrerPolicy: 'no-referrer',
  }});
  return JSON.stringify({{status: response.status, body: await response.text()}});
}} catch (e) {{
  return JSON.stringify({{status: -1, body: ''}});
}}"#,
        url = js_string(&format!("{API_ORIGIN}{path}")),
        token = js_string(token),
    )
}

/// The `POST` body that starts a session.
#[must_use]
pub fn start_action(learner: &str, minutes: u16) -> String {
    serde_json::json!({ "action": "start", "learner": learner, "minutes": minutes }).to_string()
}

/// The `POST` body that ends one early.
#[must_use]
pub fn end_action(learner: &str) -> String {
    serde_json::json!({ "action": "end", "learner": learner }).to_string()
}

/// The `ends_at` the Worker answered a start with.
#[must_use]
pub fn started_until(body: &str) -> Option<u64> {
    #[derive(Deserialize)]
    struct Started {
        ends_at: u64,
    }
    serde_json::from_str::<Started>(body)
        .ok()
        .map(|s| s.ends_at)
}

/// The learners the Worker sent, if `body` is its page.
#[must_use]
pub fn page(body: &str) -> Option<Page> {
    serde_json::from_str(body).ok()
}

/// JavaScript that keeps `session` on the device.
#[must_use]
pub fn save_js(session: &Session) -> String {
    let json = serde_json::to_string(session).unwrap_or_default();
    format!(
        "try {{ localStorage.setItem({}, {}); }} catch (e) {{}}",
        js_string(STORAGE_KEY),
        js_string(&json)
    )
}

/// JavaScript that forgets the session and signs out at Auth0, which sends
/// the browser back to this site's start.
#[must_use]
pub fn sign_out_js() -> String {
    format!(
        "try {{ localStorage.removeItem({store}); sessionStorage.removeItem({pending}); sessionStorage.removeItem({signed_in}); }} catch (e) {{}}
location.assign({logout_base} + encodeURIComponent(location.origin));
return 'ok';",
        store = js_string(STORAGE_KEY),
        pending = js_string(PENDING_KEY),
        signed_in = js_string(SIGNED_IN_KEY),
        logout_base = js_string(logout_url("").trim_end_matches("%2F")),
    )
}

/// JavaScript that notes, for this tab only, that a learner session just
/// ended, before [`sign_out_js`] leaves for Auth0 and comes back.
#[must_use]
pub fn ended_js() -> String {
    format!(
        "try {{ sessionStorage.setItem({}, '1'); }} catch (e) {{}} return 'ok';",
        js_string(ENDED_KEY)
    )
}

/// JavaScript that returns "1", once, if a learner session just ended in
/// this tab, and forgets it, or else "".
#[must_use]
pub fn take_ended_js() -> String {
    format!(
        "try {{ const k = {}; const v = sessionStorage.getItem(k) || ''; sessionStorage.removeItem(k); return v; }} catch (e) {{ return ''; }}",
        js_string(ENDED_KEY)
    )
}

/// JavaScript that waits `millis` (or until the tab wakes, whichever is
/// later) and returns the time, in seconds, as a string.
#[must_use]
pub fn wait_js(millis: u64) -> String {
    format!(
        "await new Promise(r => setTimeout(r, {millis})); return String(Math.floor(Date.now() / 1000));"
    )
}

/// JavaScript that returns the time, in seconds, as a string.
pub const NOW_JS: &str = "return String(Math.floor(Date.now() / 1000));";

/// How long to wait before looking at the clock again: until the end, but
/// at most 15 seconds, so the minutes left stay right.
#[must_use]
pub fn tick(ends_at: u64, now: u64) -> u64 {
    ends_at.saturating_sub(now).clamp(1, 15) * 1000
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session(ends_at: u64) -> Session {
        Session {
            learner: "l1".into(),
            nickname: "Robin".into(),
            avatar: "otter".into(),
            ends_at,
        }
    }

    #[test]
    fn it_is_on_with_its_client() {
        // Turned on in a needs-human PR, 2026-12-14.
        const { assert!(ON) };
        assert!(!CLIENT_ID.is_empty());
        assert!(available(false));
    }

    #[test]
    fn every_sign_in_asks_for_the_password_again() {
        let url = authorize_base("https://blue-eel.jimhillr.com");
        assert!(url.starts_with("https://account.jimhillr.com/authorize?"));
        for part in [
            "prompt=login",
            "max_age=0",
            "response_type=code",
            "code_challenge_method=S256",
            "audience=https%3A%2F%2Fjimhillr-blue-eel-manage.pages.dev%2Fapi",
            "redirect_uri=https%3A%2F%2Fblue-eel.jimhillr.com%2F",
        ] {
            assert!(url.contains(part), "{part} missing from {url}");
        }
        // No offline access: no refresh token outlives the session.
        assert!(!url.contains("offline_access"));
        let js = sign_in_js("/learners");
        assert!(js.contains("prompt=login&max_age=0"));
        assert!(js.contains("crypto.subtle.digest('SHA-256'"));
        assert!(!js.contains("redirect_uri=%2F"));
    }

    #[test]
    fn sign_out_returns_to_the_site() {
        assert_eq!(
            logout_url("https://blue-eel.jimhillr.com/"),
            "https://account.jimhillr.com/oidc/logout?client_id=n9xLJ1kQfqMVt7KJknTYv0FfMRf67qfE&post_logout_redirect_uri=https%3A%2F%2Fblue-eel.jimhillr.com"
        );
        let js = sign_out_js();
        assert!(js.contains("localStorage.removeItem(\"blueeel.learner_session\")"));
        assert!(js.contains("post_logout_redirect_uri=\" + encodeURIComponent(location.origin)"));
    }

    #[test]
    fn an_ended_session_is_noted_for_this_tab_only_and_read_once() {
        let note = ended_js();
        assert!(note.contains("sessionStorage.setItem(\"blueeel.session_ended\""));
        assert!(!note.contains("localStorage"));
        let take = take_ended_js();
        assert!(take.contains("sessionStorage.getItem(k)"));
        assert!(take.contains("sessionStorage.removeItem(k)"));
    }

    #[test]
    fn boot_decides_the_phase() {
        assert_eq!(next(Boot::default(), 100), Next::Stay(Phase::Off));
        let token = Some("t".to_owned());
        assert_eq!(
            next(
                Boot {
                    token: token.clone(),
                    ..Boot::default()
                },
                100
            ),
            Next::Account {
                token: "t".into(),
                back: None
            }
        );
        // A reload during a session stays locked.
        assert_eq!(
            next(
                Boot {
                    stored: Some(session(200)),
                    ..Boot::default()
                },
                100
            ),
            Next::Stay(Phase::Locked {
                session: session(200),
                token: None
            })
        );
        // Signed in again during a session.
        assert_eq!(
            next(
                Boot {
                    stored: Some(session(200)),
                    token,
                    ..Boot::default()
                },
                100
            ),
            Next::Unlock {
                session: session(200),
                token: "t".into()
            }
        );
        // Opened after the time was up, signed in or not.
        assert_eq!(
            next(
                Boot {
                    stored: Some(session(200)),
                    ..Boot::default()
                },
                200
            ),
            Next::SignOut
        );
    }

    #[test]
    fn one_sign_in_asks_only_who_and_comes_back_to_the_page() {
        let url = authorize_base("https://blue-eel.jimhillr.com");
        assert!(url.contains("scope=openid&"), "{url}");
        assert!(!url.contains("profile") && !url.contains("email"));
        // No ID token is read: the Worker says who the account is.
        assert!(!boot_js().contains("id_token"));
        assert!(sign_in_js("/experts").contains(r#"back: "/experts""#));
        let back = |b: &str| Boot {
            token: Some("t".into()),
            back: Some(b.into()),
            ..Boot::default()
        };
        assert_eq!(
            next(back("/learners"), 100),
            Next::Account {
                token: "t".into(),
                back: Some("/learners".into())
            }
        );
        // Never off the site.
        for elsewhere in [
            "https://evil.example",
            "//evil.example",
            "/\\evil",
            "",
            "/a b",
        ] {
            assert_eq!(return_to(elsewhere), "/", "{elsewhere}");
            assert!(matches!(
                next(back(elsewhere), 100),
                Next::Account { back: Some(b), .. } if b == "/"
            ));
        }
    }

    #[test]
    fn a_reload_says_the_adult_was_signed_out_but_never_to_a_learner() {
        let reloaded = |stored| Boot {
            stored,
            reloaded: true,
            ..Boot::default()
        };
        assert_eq!(next(reloaded(None), 100), Next::Reloaded);
        assert_eq!(
            next(reloaded(Some(session(200))), 100),
            Next::Stay(Phase::Locked {
                session: session(200),
                token: None
            })
        );
        // A sign-in that failed says why instead.
        let failed = Boot {
            reloaded: true,
            error: Some("failed".into()),
            ..Boot::default()
        };
        assert_eq!(next(failed, 100), Next::Stay(Phase::Off));
        let js = boot_js();
        assert!(js.contains("sessionStorage.setItem(\"blueeel.signed_in\", '1')"));
        assert!(js.contains("out.reloaded = was && !pending"));
        assert!(sign_out_js().contains("sessionStorage.removeItem(\"blueeel.signed_in\")"));
    }

    #[test]
    fn the_minutes_left_round_up() {
        assert_eq!(time_left(1000, 1000), "Time's up");
        assert_eq!(time_left(1000, 990), "1 minute left");
        assert_eq!(time_left(1000, 940), "1 minute left");
        assert_eq!(time_left(1000, 939), "2 minutes left");
        assert_eq!(time_left(1000 + 15 * 60, 1000), "15 minutes left");
        assert_eq!(tick(1000, 1000), 1000);
        assert_eq!(tick(1000, 990), 10_000);
        assert_eq!(tick(5000, 1000), 15_000);
    }

    #[test]
    fn calls_carry_the_token_and_nothing_else() {
        let js = call_js("abc", Some(&start_action("l1", 30)));
        assert!(js.contains("'Bearer ' + \"abc\""));
        assert!(js.contains("https://api.blue-eel.jimhillr.com/api/learner/session"));
        assert!(js.contains("credentials: 'omit'"));
        assert_eq!(
            start_action("l1", 30),
            r#"{"action":"start","learner":"l1","minutes":30}"#
        );
        assert_eq!(started_until(r#"{"learner":"l1","ends_at":42}"#), Some(42));
        assert_eq!(
            problem(403, r#"{"error":"nope"}"#),
            "Blue Eel couldn't do that: nope."
        );
        assert!(problem(-1, "").contains("connection"));
    }

    #[test]
    fn boot_only_reads_the_device_unless_a_sign_in_is_coming_back() {
        let js = boot_js();
        // The one request is inside the branch that needs this tablet's own
        // pending sign-in.
        let fetch = js.find("fetch(").unwrap_or(0);
        let guard = js.find("if (pending && state)").unwrap_or(usize::MAX);
        assert!(guard < fetch);
        assert_eq!(js.matches("fetch(").count(), 1);
        assert!(js.contains("state !== pending.state"));
    }
}
