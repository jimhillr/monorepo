//! A guardian's timed learner session (sparkhill decision 0006 item 4, as
//! amended 2026-12-13). Jim: "A guardian should sign in and then approve
//! learners access for a set amount of time in which that session is
//! approved for that amount of time. Any guardian specific features are
//! disabled (maybe we have a button for renabling guardian features gated
//! on reentering a password), for the time allotted at which time the
//! whole session would end and log out automatically."
//!
//! 1. A grown-up taps **Sign in** (the one sign-in of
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
//!    **Grown-up** button signs the guardian in again to turn them back on:
//!    Blue Eel reads their account as after any sign-in, and the session
//!    goes on until they hand the tablet back or end it.
//! 4. When the time is up (or the guardian ends it), Blue Eel forgets the
//!    session and the token, and signs out at Auth0 ([`sign_out_js`]). It
//!    does the same when the Worker says the learner was paused or deleted,
//!    which it asks every [`CHECK_SECONDS`] and hears when it refuses a
//!    finished tracing ([`over`]). After a reload there is no token to ask
//!    with, so the session goes on to its time.
//!
//! While a session runs, the learner's practice (progress, place and
//! modes) is kept under their ID (`settings::learner`), so two learners
//! sharing a tablet never mix. When the Worker's answer to Start says a
//! live grant keeps the learner's practice ([`Session::shares`]), Blue Eel
//! also sends each finished tracing of the course, with the guardian's
//! token and the learner's ID, never their nickname
//! ([`Phase::sends_practice`], [`practice_action`]); the Worker keeps it
//! only for the grants that carry it (sparkhill decision 0006 item 5). The
//! drawing goes with it only when a grant carries drawings
//! ([`Session::drawings`]). Each [`CHECK_SECONDS`] answer says both again,
//! so a share stopped on another device stops the sending here.
//! Without the token (after a reload) nothing is sent.
//!
//! A teacher starts one for a learner in their class the same way
//! (decision 0006 item 10): on My class they hand the tablet to the class
//! ([`Phase::Picking`]), the learner taps their picture, and the session is
//! [`Session::school`]. Blue Eel then sends only which letter or word was
//! tried and whether it passed ([`tried_action`]), never the drawing.
//! While the class's pictures show, everything of the teacher's is hidden
//! as in a session, and nothing about it is kept on the device: a reload
//! signs the teacher out.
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

use crate::components::sign_in_stopped::REFUSALS;
use crate::share::API_ORIGIN;
use auth_sdk_access_ui::wire::sign_in::{Ended, Outcome};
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
/// Infra Apply on 2026-12-14. The native app signs in with it too. A public
/// client ID, not a secret.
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
    /// The Worker said a live grant on the learner keeps their practice:
    /// Blue Eel sends each finished tracing ([`practice_action`]).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub shares: bool,
    /// One of those grants carries drawings: only then does the tracing
    /// Blue Eel sends hold the drawing (`share::tracing_json`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub drawings: bool,
    /// A teacher started it, for a learner in their class: their practice
    /// counts for the class's progress ([`tried_action`]).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub school: bool,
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
    /// This guardian's running sessions, newest first.
    #[serde(default)]
    pub running: Vec<Running>,
}

/// A session the Worker says is running.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Running {
    pub learner: String,
    /// Seconds since the Unix epoch.
    pub ends_at: u64,
}

impl Page {
    /// The newest running session, as Blue Eel keeps it: the learner
    /// persona's (`auth_sdk` decision 0007 item 7), which the Worker
    /// started with the persona.
    #[must_use]
    pub fn running_session(&self) -> Option<Session> {
        let run = self.running.first()?;
        let learner = self.learners.iter().find(|l| l.id == run.learner)?;
        Some(Session {
            learner: learner.id.clone(),
            nickname: learner.nickname.clone(),
            avatar: learner.avatar.clone(),
            ends_at: run.ends_at,
            shares: false,
            drawings: false,
            school: false,
        })
    }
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
    /// The ID token beside it, which says when they signed in: Delete my
    /// account needs one under an hour old (`auth_sdk` decision 0008).
    #[serde(default)]
    pub id_token: Option<String>,
    /// How a sign-in that didn't finish ended.
    #[serde(default)]
    pub ended: Option<Ended>,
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

    /// Why nobody is signed in after a sign-in, in the words every product
    /// shares (`auth_sdk` decision 0009 item 1), for [`Stopped`]'s card. A
    /// learner in a session never sees a word about one (sparkhill
    /// decision 0008 item 11), so then there is nothing to say.
    #[must_use]
    pub fn stopped(&self) -> Option<Stopped> {
        if self.stored.is_some() {
            return None;
        }
        Some(Stopped {
            outcome: self.ended.as_ref()?.outcome(&REFUSALS),
            back: return_to(self.back.as_deref().unwrap_or("/")),
        })
    }
}

/// A sign-in that didn't finish, until the person signs in again or
/// carries on without.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stopped {
    pub outcome: Outcome,
    /// The page it began on, for the next try to come back to.
    pub back: String,
}

/// The class a teacher handed the tablet to, on this page load only.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HandedOver {
    /// The class's name.
    pub name: String,
    pub learners: Vec<Learner>,
    /// How long each session is, in minutes.
    pub minutes: u16,
    /// Whether a learner taps their own three pictures too.
    pub codes: bool,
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
    /// A teacher handed the tablet to a class: its learners' pictures show
    /// until one of them starts, and nothing of the teacher's.
    Picking { token: String, class: HandedOver },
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
            Phase::Off | Phase::Choosing { .. } | Phase::Picking { .. } => None,
        }
    }

    /// Where a finished tracing goes: the running session and the adult's
    /// token, while this page load has it and the Worker said a live grant
    /// or the learner's class keeps their practice. `None` otherwise,
    /// and nothing is sent.
    #[must_use]
    pub fn sends_practice(&self) -> Option<(&Session, &str)> {
        match self {
            Phase::Locked {
                session,
                token: Some(token),
            }
            | Phase::Unlocked { session, token }
                if session.shares =>
            {
                Some((session, token.as_str()))
            }
            _ => None,
        }
    }

    /// The adult's access token, while one is signed in on this page load
    /// (before a session, or a guardian with guardian features back on).
    #[must_use]
    pub fn guardian_token(&self) -> Option<&str> {
        match self {
            Phase::Choosing { token, .. } | Phase::Unlocked { token, .. } => Some(token),
            Phase::Off | Phase::Picking { .. } | Phase::Locked { .. } => None,
        }
    }

    /// Whether guardian features (settings, setup links) are hidden.
    #[must_use]
    pub fn locked(&self) -> bool {
        matches!(self, Phase::Locked { .. } | Phase::Picking { .. })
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
    Account {
        token: String,
        id_token: Option<String>,
        back: Option<String>,
    },
    /// A guardian signed in again during a session: check it's theirs,
    /// then read the account as [`Next::Account`] does.
    Unlock {
        session: Session,
        token: String,
        id_token: Option<String>,
        back: Option<String>,
    },
    /// Nobody is signed in, but an adult was before the page reloaded:
    /// say so (decision 0008 item 10).
    Reloaded,
}

/// The step after boot.
#[must_use]
pub fn next(boot: Boot, now: u64) -> Next {
    let back = boot.back.map(|b| return_to(&b));
    match (boot.stored, boot.token) {
        (Some(session), _) if session.ends_at <= now => Next::SignOut,
        // Any sign-in during a session is a Grown-up's: it unlocks only
        // for one of the learner's guardians, whatever else they are.
        (Some(session), Some(token)) => Next::Unlock {
            session,
            token,
            id_token: boot.id_token,
            back,
        },
        // A learner never sees a sign-in or a word about one.
        (Some(session), None) => Next::Stay(Phase::Locked {
            session,
            token: None,
        }),
        (None, Some(token)) => Next::Account {
            token,
            id_token: boot.id_token,
            back,
        },
        (None, None) if boot.reloaded && boot.ended.is_none() => Next::Reloaded,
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

/// The sentence in the Worker's `{"error": "..."}`, if `body` is one.
fn refusal(body: &str) -> Option<String> {
    #[derive(Deserialize)]
    struct Error {
        error: String,
    }
    serde_json::from_str::<Error>(body).ok().map(|e| e.error)
}

/// What the Worker says to a paused learner's guardian, and to nobody else:
/// `PAUSED` in its `guardians/rights.rs`, word for word (a test below reads
/// it there).
const PAUSED: &str =
    "a guardian paused this learner; resume them on their Data page to start a session";

/// Whether `answer`, to [`check_action`], says the learner is paused. The
/// Worker says so only to one of their guardians: anyone else hears that
/// the learner isn't theirs, whether paused or not.
#[must_use]
pub fn paused(answer: &Answer) -> bool {
    answer.status == 403 && refusal(&answer.body).as_deref() == Some(PAUSED)
}

/// The Worker's error sentence, or one of ours for its status.
#[must_use]
pub fn problem(status: i64, body: &str) -> String {
    match refusal(body) {
        Some(error) if status > 0 => format!("Blue Eel couldn't do that: {error}."),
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

/// Whether the Worker refused a session's call because the learner can't
/// practice in it any more: paused, or the session ended (403), or no
/// longer this adult's learner, as after a delete (404). Only in the
/// Worker's own words, so a school's or hotel's network that answers in its
/// place never ends a session. No answer, a busy or broken Worker and an
/// expired sign-in (401) don't either: the session then ends on time.
#[must_use]
pub fn over(answer: &Answer) -> bool {
    matches!(answer.status, 403 | 404) && refusal(&answer.body).is_some()
}

/// The Auth0 authorize URL without the per-sign-in values ([`sign_in_js`]
/// adds `state`, `nonce` and `code_challenge`). `origin` is the page's.
/// Auth0's page offers both signing in and creating an account, and opens on
/// signing in; [`create_account_js`] has it open on creating one.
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

/// The `sessionStorage` and `localStorage` keys `session.boot` and
/// `session.signOut` in `kept.rs` and `device.js` use.
fn keys() -> serde_json::Value {
    serde_json::json!({
        "store": STORAGE_KEY,
        "dev": DEV_KEY,
        "pending": PENDING_KEY,
        "signedIn": SIGNED_IN_KEY,
    })
}

/// The call that reads the stored session (`kept.rs`) and, on the page load that
/// comes back from Auth0, takes over the token the code was swapped for
/// (PKCE, `public/assets/first-answer.js`) and takes the code out of the
/// address (`session.boot` in `device.js`). Returns a [`Boot`] as JSON.
/// Nothing is sent unless this tablet started a sign-in.
#[must_use]
pub fn boot_js() -> String {
    crate::device::call("session.boot", (keys(), cfg!(debug_assertions)))
}

/// The call that sends the browser to Auth0 to sign an adult in, with a
/// fresh PKCE verifier, state and nonce kept in `sessionStorage`, with the
/// page to come back to (`back`, through [`return_to`]).
#[must_use]
pub fn sign_in_js(back: &str) -> String {
    leave_js(back, "")
}

/// [`sign_in_js`] for someone who asked to create an account: Auth0's page
/// opens on its sign-up form.
#[must_use]
pub fn create_account_js(back: &str) -> String {
    leave_js(back, "&screen_hint=signup")
}

/// The call that leaves for Auth0, asking for `more` too.
fn leave_js(back: &str, more: &str) -> String {
    let base = authorize_base("").replace("&redirect_uri=%2F", "");
    crate::device::call(
        "session.signIn",
        (PENDING_KEY, base + more, return_to(back)),
    )
}

/// The call that calls [`SESSION_PATH`] with the guardian's token:
/// `GET` with no `action`, else `POST` it. Returns an [`Answer`].
#[must_use]
pub fn call_js(token: &str, action: Option<&str>) -> String {
    call_path_js(SESSION_PATH, token, action)
}

/// The call that calls the API Worker's `path` with the guardian's token,
/// as [`call_js`] does for sessions, with no cookie and no referrer
/// (`api.call` in `device.js`).
#[must_use]
pub fn call_path_js(path: &str, token: &str, action: Option<&str>) -> String {
    let method = if action.is_some() { "POST" } else { "GET" };
    crate::device::call(
        "api.call",
        (format!("{API_ORIGIN}{path}"), method, Some(token), action),
    )
}

/// The `POST` body that starts a session.
#[must_use]
pub fn start_action(learner: &str, minutes: u16) -> String {
    serde_json::json!({ "action": "start", "learner": learner, "minutes": minutes }).to_string()
}

/// The `POST` body that starts one for a learner in the teacher's class,
/// who tapped `pictures` if the class has picture codes on.
#[must_use]
pub fn school_start_action(learner: &str, minutes: u16, pictures: &[String]) -> String {
    let mut action = serde_json::json!({
        "action": "start", "learner": learner, "minutes": minutes, "school": true,
    });
    if !pictures.is_empty() {
        action["pictures"] = pictures.into();
    }
    action.to_string()
}

/// The `POST` body that ends `running` early.
#[must_use]
pub fn end_action(running: &Session) -> String {
    let mut action = serde_json::json!({ "action": "end", "learner": running.learner });
    if running.school {
        action["school"] = true.into();
    }
    action.to_string()
}

/// The `POST` body that asks whether `running` may go on
/// (`components/learner_session.rs` asks every [`CHECK_SECONDS`]).
#[must_use]
pub fn check_action(running: &Session) -> String {
    let mut action = serde_json::json!({ "action": "check", "learner": running.learner });
    if running.school {
        action["school"] = true.into();
    }
    action.to_string()
}

/// How often a tablet asks the Worker whether its session may go on, so a
/// learner paused or deleted on another device stops here too.
pub const CHECK_SECONDS: u64 = 180;

/// The `POST` body that counts one finished tracing for the class of a
/// school's learner: the letter or word and whether it passed, and never
/// the drawing, which stays on the tablet.
#[must_use]
pub fn tried_action(learner: &str, level: &str, expression: &str, passed: bool) -> String {
    serde_json::json!({
        "action": "tried", "learner": learner, "level": level,
        "expression": expression, "passed": passed,
    })
    .to_string()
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

/// What the Worker's answer to a start or a check says the live grants on
/// the learner keep.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct Keeps {
    /// Their practice ([`Session::shares`]).
    pub shares: bool,
    /// Their drawings too ([`Session::drawings`]).
    #[serde(default)]
    pub drawings: bool,
}

impl Keeps {
    /// `None` for any other answer, such as a finished tracing's.
    #[must_use]
    pub fn parse(body: &str) -> Option<Keeps> {
        serde_json::from_str(body).ok()
    }
}

impl Session {
    /// The session with what the grants keep now.
    #[must_use]
    pub fn keeping(&self, keeps: Keeps) -> Session {
        Session {
            shares: keeps.shares,
            drawings: keeps.drawings,
            ..self.clone()
        }
    }

    /// Whether `other` is this same session, whatever the grants keep.
    #[must_use]
    pub fn is(&self, other: &Session) -> bool {
        self.learner == other.learner && self.ends_at == other.ends_at
    }
}

/// The `POST` body that sends one finished tracing (`share::tracing_json`)
/// of the session's `learner`, by their ID. The Worker keeps it only for
/// the live grants on them that carry it.
#[must_use]
pub fn practice_action(learner: &str, tracing: &str) -> Option<String> {
    let tracing: serde_json::Value = serde_json::from_str(tracing).ok()?;
    Some(
        serde_json::json!({ "action": "practice", "learner": learner, "tracing": tracing })
            .to_string(),
    )
}

/// The learners the Worker sent, if `body` is its page.
#[must_use]
pub fn page(body: &str) -> Option<Page> {
    serde_json::from_str(body).ok()
}

/// The call that keeps `session` on the device.
#[must_use]
pub fn save_js(session: &Session) -> String {
    let json = serde_json::to_string(session).unwrap_or_default();
    crate::device::local_set(STORAGE_KEY, &json)
}

/// The call that forgets the session and signs out at Auth0, which sends
/// the browser back to this site's start.
#[must_use]
pub fn sign_out_js() -> String {
    crate::device::call(
        "session.signOut",
        (keys(), logout_url("").trim_end_matches("%2F")),
    )
}

/// The call that notes, for this tab only, that a learner session just
/// ended, before [`sign_out_js`] leaves for Auth0 and comes back.
#[must_use]
pub fn ended_js() -> String {
    crate::device::tab_set(ENDED_KEY, "1")
}

/// The call that returns "1", once, if a learner session just ended in
/// this tab, and forgets it, or else "".
#[must_use]
pub fn take_ended_js() -> String {
    crate::device::tab_take(ENDED_KEY)
}

/// The call that waits `millis` (or until the tab wakes, whichever is
/// later) and returns the time, in seconds, as a string.
#[must_use]
pub fn wait_js(millis: u64) -> String {
    crate::device::call("clock.wait", millis)
}

/// The call that returns the time, in seconds, as a string.
pub const NOW_JS: &str = r#"[["clock.now"]]"#;

/// How long to wait before looking at the clock again: until the end, but
/// at most 15 seconds, so the minutes left stay right.
#[must_use]
pub fn tick(ends_at: u64, now: u64) -> u64 {
    ends_at.saturating_sub(now).clamp(1, 15) * 1000
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What runs as the page opens, before the app.
    const FIRST_ANSWER: &str = include_str!("../public/assets/first-answer.js");

    /// `name`'s code in `device.js`, up to the next call.
    fn device_call(name: &str) -> &'static str {
        let device = include_str!("device.js");
        let at = device.find(&format!("'{name}'(")).unwrap_or(0);
        let rest = &device[at + 1..];
        let end = rest
            .find("\n  '")
            .into_iter()
            .chain(rest.find("\n  async '"))
            .min()
            .unwrap_or(rest.len());
        &device[at..at + 1 + end]
    }

    #[test]
    fn the_refusal_for_a_paused_learner_is_the_workers_own() {
        let rights = include_str!("../../blue_eel_manage_worker/src/guardians/rights.rs");
        assert!(rights.contains(&format!("PAUSED: &str =\n    \"{PAUSED}\";")));
    }

    #[test]
    fn only_a_guardian_hears_that_the_learner_is_paused() {
        let answer = |status, error: &str| Answer {
            status,
            body: serde_json::json!({ "error": error }).to_string(),
        };
        assert!(paused(&answer(403, PAUSED)));
        for (status, error) in [
            (404, "that isn't one of your learners"),
            (403, "only a guardian can start a learner session"),
            (200, PAUSED),
        ] {
            assert!(!paused(&answer(status, error)), "{status} {error}");
        }
        assert!(!paused(&Answer::default()));
    }

    #[test]
    fn creating_an_account_asks_for_the_sign_up_form_and_signing_in_does_not() {
        assert!(create_account_js("/").contains("&screen_hint=signup"));
        assert!(create_account_js("/").contains("prompt=login"));
        assert!(!sign_in_js("/").contains("screen_hint"));
    }

    fn session(ends_at: u64) -> Session {
        Session {
            learner: "l1".into(),
            nickname: "Robin".into(),
            avatar: "otter".into(),
            ends_at,
            shares: false,
            drawings: false,
            school: false,
        }
    }

    #[test]
    fn practice_goes_only_with_a_token_to_a_learner_shared_with_someone() {
        let shared = Session {
            shares: true,
            ..session(100)
        };
        let unlocked = Phase::Unlocked {
            session: shared.clone(),
            token: "t".into(),
        };
        assert_eq!(unlocked.sends_practice(), Some((&shared, "t")));
        let locked = Phase::Locked {
            session: shared.clone(),
            token: Some("t".into()),
        };
        assert_eq!(locked.sends_practice(), Some((&shared, "t")));
        // After a reload the token is gone: nothing is sent.
        let reloaded = Phase::Locked {
            session: shared,
            token: None,
        };
        assert_eq!(reloaded.sends_practice(), None);
        // Nobody keeps this learner's practice: nothing is sent.
        let not_shared = Phase::Locked {
            session: session(100),
            token: Some("t".into()),
        };
        assert_eq!(not_shared.sends_practice(), None);
        assert_eq!(Phase::Off.sends_practice(), None);
        // The Worker's answer says which.
        let keeps = |body| Keeps::parse(body).map(|k| (k.shares, k.drawings));
        assert_eq!(
            keeps(r#"{"learner":"l1","ends_at":5,"shares":true,"drawings":true}"#),
            Some((true, true))
        );
        // Not told that a grant carries drawings: none are sent.
        assert_eq!(
            keeps(r#"{"learner":"l1","ends_at":5,"shares":true}"#),
            Some((true, false))
        );
        // A finished tracing's answer says nothing about it.
        assert_eq!(keeps(r#"{"kept":1}"#), None);
        // Kept on the device only when true, so older sessions read the same.
        assert!(
            !serde_json::to_string(&session(1))
                .unwrap_or_default()
                .contains("true")
        );
    }

    #[test]
    fn only_the_workers_own_refusal_ends_a_session() {
        let says = |status, body: &str| {
            over(&Answer {
                status,
                body: body.into(),
            })
        };
        let error = r#"{"error":"a guardian paused this learner"}"#;
        assert!(says(403, error));
        assert!(says(404, error));
        // Offline, signed out, a changed notice, too many calls, a broken
        // Worker: the session goes on to its time.
        for status in [-1, 0, 200, 401, 409, 429, 500, 503] {
            assert!(!says(status, error), "{status}");
        }
        // A network that answers in the Worker's place.
        for body in ["", "<html>Sign in to the Wi-Fi</html>", "{}"] {
            assert!(!says(403, body), "{body}");
        }
    }

    #[test]
    fn a_class_tablet_hides_the_teachers_pages_and_knows_no_session() {
        let picking = Phase::Picking {
            token: "t".into(),
            class: HandedOver {
                name: "Room 4".into(),
                learners: Vec::new(),
                minutes: 15,
                codes: false,
            },
        };
        assert!(picking.locked());
        assert_eq!(picking.guardian_token(), None);
        assert_eq!(picking.session(), None);
        assert_eq!(picking.sends_practice(), None);
    }

    #[test]
    fn a_practice_call_names_the_learner_by_id_and_carries_the_tracing() {
        let body = practice_action("l1", r#"{"expression":"a"}"#).unwrap_or_default();
        assert_eq!(
            body,
            r#"{"action":"practice","learner":"l1","tracing":{"expression":"a"}}"#
        );
        assert!(practice_action("l1", "not json").is_none());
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
        assert!(device_call("session.signIn").contains("crypto.subtle.digest('SHA-256'"));
        assert!(!js.contains("redirect_uri=%2F"));
    }

    #[test]
    fn sign_out_returns_to_the_site() {
        assert_eq!(
            logout_url("https://blue-eel.jimhillr.com/"),
            "https://account.jimhillr.com/oidc/logout?client_id=n9xLJ1kQfqMVt7KJknTYv0FfMRf67qfE&post_logout_redirect_uri=https%3A%2F%2Fblue-eel.jimhillr.com"
        );
        let js = sign_out_js();
        assert!(js.contains(r#""store":"blueeel.learner_session""#));
        assert!(js.contains(r#"post_logout_redirect_uri="]]"#), "{js}");
        let sign_out = device_call("session.signOut");
        // The page left behind never comes back signed in (Back button).
        assert!(sign_out.contains("if (event.persisted) location.reload()"));
        assert!(
            sign_out.contains("location.assign(logoutBase + encodeURIComponent(location.origin))")
        );
    }

    #[test]
    fn an_ended_session_is_noted_for_this_tab_only_and_read_once() {
        assert_eq!(
            ended_js(),
            r#"[["store.write","session",[["blueeel.session_ended","1"]]]]"#
        );
        assert_eq!(
            take_ended_js(),
            r#"[["store.take","session","blueeel.session_ended"]]"#
        );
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
                id_token: None,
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
                    id_token: Some("id".into()),
                    back: Some("//elsewhere.example".into()),
                    ..Boot::default()
                },
                100
            ),
            Next::Unlock {
                session: session(200),
                token: "t".into(),
                id_token: Some("id".into()),
                // Only ever a page of this site.
                back: Some("/".into()),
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
        // The ID token is only passed on, for Delete my account: the Worker
        // says who the account is, and neither token is ever stored.
        assert!(FIRST_ANSWER.contains("out.id_token = "));
        assert!(!FIRST_ANSWER.contains("atob"));
        assert_eq!(FIRST_ANSWER.matches("setItem(").count(), 1);
        assert!(sign_in_js("/experts").ends_with(r#","/experts"]]"#));
        let back = |b: &str| Boot {
            token: Some("t".into()),
            back: Some(b.into()),
            ..Boot::default()
        };
        assert_eq!(
            next(back("/learners"), 100),
            Next::Account {
                id_token: None,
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
            ended: Some(Ended::default()),
            ..Boot::default()
        };
        assert_eq!(next(failed, 100), Next::Stay(Phase::Off));
        assert!(boot_js().contains(r#""signedIn":"blueeel.signed_in""#));
        assert!(FIRST_ANSWER.contains("sessionStorage.setItem(SIGNED_IN, '1')"));
        assert!(FIRST_ANSWER.contains("out.reloaded = was && !pending"));
        assert!(sign_out_js().contains(r#""signedIn":"blueeel.signed_in""#));
        assert!(
            device_call("session.signOut").contains("sessionStorage.removeItem(keys.signedIn)")
        );
    }

    /// Every way `session.boot` can end a sign-in reaches the outcome the
    /// shared rule picks (`auth_sdk`'s `wire::sign_in` tests the rule).
    #[test]
    fn a_sign_in_that_did_not_finish_says_why_but_never_to_a_learner() {
        let boot = |ended: &str, stored: &str| {
            Boot::parse(&format!(
                r#"{{"stored":{stored},"token":null,"ended":{ended},"dev":false,"back":"/learners"}}"#
            ))
        };
        for (ended, outcome) in [
            (r#"{"elsewhere":true}"#, Outcome::Elsewhere),
            (r#"{"threw":true}"#, Outcome::Unreachable),
            (
                r#"{"code":"unauthorized","description":"user is blocked"}"#,
                Outcome::Blocked,
            ),
            (
                r#"{"code":"access_denied","description":""}"#,
                Outcome::Left,
            ),
            (
                r#"{"code":"invalid_grant","description":"x"}"#,
                Outcome::Other(Some("invalid_grant".into())),
            ),
        ] {
            assert_eq!(
                boot(ended, "null").stopped(),
                Some(Stopped {
                    outcome,
                    back: "/learners".into()
                }),
                "{ended}"
            );
            let session = serde_json::to_string(&session(200)).unwrap_or_default();
            assert_eq!(boot(ended, &session).stopped(), None, "{ended}");
        }
        assert_eq!(boot("null", "null").stopped(), None);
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
        assert_eq!(
            js,
            r#"[["api.call","https://api.blue-eel.jimhillr.com/api/learner/session","POST","abc","{\"action\":\"start\",\"learner\":\"l1\",\"minutes\":30}"]]"#
        );
        assert_eq!(
            call_js("abc", None),
            r#"[["api.call","https://api.blue-eel.jimhillr.com/api/learner/session","GET","abc",null]]"#
        );
        let device = include_str!("device.js");
        assert!(device.contains("credentials: 'omit', referrerPolicy: 'no-referrer'"));
        assert!(device_call("api.call").contains("headers.authorization = 'Bearer ' + token"));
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
        // Both requests come after the branch that stops anything but
        // this tablet's own pending sign-in, and there is no other.
        let at = |part: &str| {
            assert_eq!(FIRST_ANSWER.matches(part).count(), 1, "{part}");
            FIRST_ANSWER.find(part).unwrap_or_default()
        };
        let guard = at("else if (!pending || state !== pending.state) out.ended");
        assert!(guard < at("await swap("));
        assert!(at("await swap(") < at("answer: ask("));
        at("fetch(");
        assert!(!device_call("session.boot").contains("fetch("));
    }

    /// The script can't share the app's constants, so this keeps them alike.
    #[test]
    fn the_first_answer_has_the_apps_addresses_and_keys() {
        for (name, value) in [
            ("TOKEN", format!("'{AUTH0_DOMAIN}oauth/token'")),
            ("CLIENT", format!("'{CLIENT_ID}'")),
            ("ME", format!("API + '{}'", crate::account::PATH)),
            ("SESSION", format!("'{STORAGE_KEY}'")),
            ("PENDING", format!("'{PENDING_KEY}'")),
            ("SIGNED_IN", format!("'{SIGNED_IN_KEY}'")),
            ("ROLE", format!("'{}'", crate::actor::ROLE_KEY)),
        ] {
            let line = format!("  var {name} = {value};\n");
            assert!(FIRST_ANSWER.contains(&line), "no {line}");
        }
        // The API's address comes from the page's canonical link.
        let html = include_str!("../index.html");
        let site = html
            .split_once(r#"<link rel="canonical" href="https://"#)
            .and_then(|(_, rest)| rest.split_once("/\""))
            .map(|(host, _)| host)
            .expect("index.html has a canonical link");
        assert_eq!(API_ORIGIN, format!("https://api.{site}"));
        assert!(FIRST_ANSWER.contains("'https://api.' + new URL(site.href).host"));
    }

    /// The page runs it before any other file, once the link it reads is
    /// there, and nothing waits for it.
    #[test]
    fn the_page_asks_first() {
        let html = include_str!("../index.html");
        let tag = r#"<script src="/assets/first-answer.js" async fetchpriority="high"></script>"#;
        let at = html.find(tag).expect("index.html runs first-answer.js");
        assert_eq!(html[..at].matches("<link").count(), 1);
        assert!(html[..at].contains(r#"<link rel="canonical""#) && !html[..at].contains("<script"));
    }
}
