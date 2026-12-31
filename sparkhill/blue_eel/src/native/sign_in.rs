//! Signing in from the native app (sparkhill decision 0009 item 3). A web
//! page leaves for Auth0 and is loaded again when the person is back. This
//! window stays where it is: the system's browser signs them in
//! (`auth_sdk`'s `native::loopback`, RFC 8252), so no password is ever
//! typed into the app, and [`SignIns`] then loads the app again
//! ([`use_loads`]). Everything above it is the website's own code, which
//! finds what the sign-in left with the same `session.boot`.
//!
//! **Tokens stay in memory**, here between two loads and then in the app
//! above, as on the website. Nothing about a sign-in is kept or logged.
//!
//! On Android the browser comes back another way: `app_link.rs`.
//!
//! **The browser forgets them at once.** Auth0 would keep the person signed
//! in there, for whoever uses that browser next. The website signs it out
//! when they sign out; the app has no page to send it from, and opening one
//! when a learner's time is up would put a web page before a child. So the
//! browser is signed out as soon as the app has its tokens
//! (`sign_out_browser`), and signing out of the app is forgetting them.

use super::answers::Answer;
#[cfg(target_os = "android")]
use super::app_link;
use super::grown_up_check::Check;
use super::kept_file::Kept;
use crate::kept::add;
use auth_sdk::native::SignedIn;
use auth_sdk::provider::AuthError;
use dioxus::prelude::*;
use serde_json::{Value, json};
use std::cell::RefCell;
use std::rc::Rc;
#[cfg(any(target_os = "android", test))]
use tokio::sync::mpsc::UnboundedSender;
use tokio::task::AbortHandle;

/// The app's sign-ins, for as long as it is open.
#[derive(Clone)]
pub struct SignIns {
    /// How often the app has been loaded.
    load: Signal<u32>,
    now: Rc<RefCell<Now>>,
    check: Check,
}

#[derive(Default)]
struct Now {
    /// The sign-in the browser is busy with.
    waiting: Option<AbortHandle>,
    /// What the last one left for the next `session.boot`, once.
    left: Option<Value>,
    /// Where that sign-in hears what the app is opened with.
    #[cfg(any(target_os = "android", test))]
    back: Option<UnboundedSender<String>>,
}

impl SignIns {
    fn new(check: Check) -> Self {
        Self {
            load: Signal::new_in_scope(0, ScopeId::ROOT),
            now: Rc::default(),
            check,
        }
    }

    /// The app's answer to the call `name` with `args`, if it is one of the
    /// three about signing in (`../device.js`).
    pub fn answer(&self, name: &str, args: &[Value]) -> Option<Answer> {
        match name {
            "session.signIn" => {
                let back = args.get(2).cloned().unwrap_or_default();
                let signs_in = self.clone();
                Some(Box::pin(async move { signs_in.sign_in(back).await }))
            }
            "session.boot" => {
                let left = self.now.borrow_mut().left.take();
                let kept = Kept::on_this_device().before(name, args);
                let answer = add(answer(left), kept.unwrap_or_default());
                Some(Box::pin(std::future::ready(answer)))
            }
            // The kept session is forgotten here, and the token with the
            // load that held it.
            "session.signOut" => {
                Kept::on_this_device().before(name, args);
                self.now.borrow_mut().left = None;
                self.load_again(false);
                Some(Box::pin(std::future::ready("ok".into())))
            }
            _ => None,
        }
    }

    /// Signs in with the system's browser, once a grown-up says so, then
    /// loads the app again. A sign-in still waiting for the browser gives
    /// way to this one.
    async fn sign_in(self, back: Value) -> Value {
        if !self.check.passes().await {
            return "ok".into();
        }
        // On a thread of its own: a browser may take a while to open.
        let signing_in = self.start();
        let waiting = Some(signing_in.abort_handle());
        if let Some(before) = std::mem::replace(&mut self.now.borrow_mut().waiting, waiting) {
            before.abort();
        }
        // An error here is a later sign-in's `abort`.
        if let Ok(result) = signing_in.await
            && let Some(left) = left(result, back)
        {
            let signed_in = left.get("token").is_some();
            self.now.borrow_mut().left = Some(left);
            self.load_again(signed_in);
        }
        "ok".into()
    }

    #[cfg(not(target_os = "android"))]
    fn start(&self) -> Started {
        tokio::spawn(browser::sign_in())
    }

    /// The window opens the browser, and there is no way to it from another
    /// thread, so the sign-in asks for that from there.
    #[cfg(target_os = "android")]
    fn start(&self) -> Started {
        let (ways, ends) = app_link::ways();
        self.now.borrow_mut().back = Some(ends.back);
        let now = self.now.clone();
        // With nothing to hear from any more, the sign-in ends and says so.
        app_link::open_each(ends.to_open, move || now.borrow_mut().back = None);
        tokio::spawn(app_link::sign_in(ways))
    }

    /// Hands `address`, which the app was opened with, to the sign-in that
    /// waits, and says whether one does.
    #[cfg(any(target_os = "android", test))]
    pub fn came_back(&self, address: &str) -> bool {
        let now = self.now.borrow();
        let back = now.back.as_ref();
        back.is_some_and(|back| back.send(address.to_owned()).is_ok())
    }

    /// Says that the sign-in someone came back from can't be finished here.
    #[cfg(any(target_os = "android", test))]
    pub fn started_elsewhere(&self) {
        let left = left(Err(AuthError::CsrfValidationFailed), "/".into());
        self.now.borrow_mut().left = left;
        self.load_again(false);
    }

    /// Loads the app again, as a browser loads the website's start page.
    fn load_again(&self, signed_in: bool) {
        self.check.starts_again(signed_in);
        let mut load = self.load;
        load += 1;
    }
}

/// A sign-in the browser is busy with.
type Started = tokio::task::JoinHandle<Result<SignedIn, AuthError>>;

/// Signing in through the system's browser.
#[cfg_attr(target_os = "ios", allow(dead_code))]
pub(super) mod browser {
    use super::super::servers::PRETENDS;
    use crate::learner_session::{AUDIENCE, AUTH0_DOMAIN, CLIENT_ID, SCOPE};
    use auth_sdk::native::Ask;
    #[cfg(not(target_os = "android"))]
    use auth_sdk::native::SignedIn;
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    use auth_sdk::native::loopback::{self, LoopbackConfig};
    use auth_sdk::provider::{AuthError, ProviderConfig};
    use std::time::Duration;

    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    pub async fn sign_in() -> Result<SignedIn, AuthError> {
        let ways = LoopbackConfig {
            ask: asks(),
            sign_out_browser: true,
            ..LoopbackConfig::default()
        };
        loopback::sign_in_with(config()?, &ways, loopback::open_system_browser).await
    }

    /// Signing in on an iPad waits for its own way back from the browser
    /// (`../../../issues/native-2-ipad-sign-in.md`): iPadOS stops an app that
    /// isn't on screen, so it might never hear an answer on this device's own
    /// address. Until then the app says that sign-in didn't finish, with this
    /// code.
    #[cfg(target_os = "ios")]
    pub async fn sign_in() -> Result<SignedIn, AuthError> {
        Err(AuthError::AuthorizationDenied("not_on_ipad_yet".into()))
    }

    /// Whose sign-in, and where: the website's own Auth0 application, which
    /// may also return to this device (`installed_too` in the `infra` auth0
    /// stack).
    pub fn config() -> Result<ProviderConfig, AuthError> {
        let mut config = ProviderConfig::auth0(AUTH0_DOMAIN, CLIENT_ID, "")?;
        if PRETENDS {
            match std::env::var("BLUE_EEL_TEST_TENANT") {
                Ok(pretend) => config.issuer_url = Some(pretend),
                // A test never reaches the real one.
                Err(_) if cfg!(test) => config.issuer_url = Some("http://127.0.0.1:9/".to_owned()),
                Err(_) => {}
            }
        }
        Ok(config)
    }

    /// What the website's sign-in asks for
    /// (`learner_session::authorize_base`): only who they are, for the API
    /// Worker, and the password or passkey again every time (decision 0006
    /// item 4).
    pub fn asks() -> Ask {
        Ask {
            scopes: vec![SCOPE.to_owned()],
            audience: Some(AUDIENCE.to_owned()),
            max_age: Some(Duration::ZERO),
            sign_in_again: true,
        }
    }
}

/// What a sign-in that began on the page `back` leaves for the next
/// `session.boot`, in the words `../device.js` uses, or nothing when nobody
/// came back: on the website, they are then still at Auth0.
fn left(result: Result<SignedIn, AuthError>, back: Value) -> Option<Value> {
    let ended = match result {
        Ok(signed_in) => {
            return Some(json!({
                "token": signed_in.access_token.secret(),
                "id_token": signed_in.id_token,
                "back": back,
            }));
        }
        Err(AuthError::SignInTimedOut(_)) => return None,
        Err(AuthError::AuthorizationDenied(no) | AuthError::TokenRefused(no)) => {
            json!({ "code": no.code, "description": no.description.unwrap_or_default() })
        }
        Err(
            AuthError::Unreachable(_)
            | AuthError::OidcDiscoveryFailed(_)
            | AuthError::HttpClientError(_),
        ) => json!({ "threw": true }),
        Err(AuthError::CsrfValidationFailed) => json!({ "elsewhere": true }),
        // Ours, for the person to tell us.
        Err(AuthError::BrowserApiError(_)) => json!({ "code": "no_browser" }),
        Err(AuthError::LoopbackError(_)) => json!({ "code": "no_free_port" }),
        Err(AuthError::IdTokenValidationFailed(_)) => json!({ "code": "bad_id_token" }),
        Err(_) => json!({}),
    };
    Some(json!({ "ended": ended, "back": back }))
}

/// `session.boot`'s answer with what the last sign-in `left`, less what is
/// kept. A window is never loaded again by the person, so nobody was signed
/// out that way.
fn answer(left: Option<Value>) -> Value {
    left.unwrap_or_else(|| json!({})).to_string().into()
}

/// The app's sign-ins, made once.
pub fn use_sign_ins(check: Check) -> SignIns {
    use_hook(|| SignIns::new(check))
}

impl SignIns {
    /// Which load of the app this is. Each is a key: with a new one, all
    /// the last one held is gone.
    pub fn loads(&self) -> [u32; 1] {
        [(self.load)()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::learner_session::{AUDIENCE, Boot, authorize_base};
    use auth_sdk::provider::Refusal;
    use auth_sdk_access_ui::wire::sign_in::Outcome;
    use std::time::Duration;

    fn boot(result: Result<SignedIn, AuthError>) -> Boot {
        let left = left(result, json!("/learners"));
        Boot::parse(
            add(answer(left), json!({ "stored": null, "dev": false }))
                .as_str()
                .unwrap(),
        )
    }

    #[test]
    fn it_asks_for_what_the_website_asks_for() {
        let website = authorize_base("");
        let asked = browser::asks();
        assert_eq!(asked.scopes, ["openid"]);
        assert!(website.contains("&scope=openid&"));
        assert_eq!(asked.audience.as_deref(), Some(AUDIENCE));
        assert!(asked.sign_in_again && website.contains("&prompt=login&"));
        assert_eq!(asked.max_age, Some(Duration::ZERO));
        assert!(website.ends_with("&max_age=0"));
    }

    #[test]
    fn a_sign_in_that_did_not_finish_says_how_as_on_the_website() {
        let refused = |code: &str, description: Option<&str>| {
            AuthError::AuthorizationDenied(Refusal {
                code: code.to_owned(),
                description: description.map(str::to_owned),
            })
        };
        let other = |code: &str| Outcome::Other(Some(code.to_owned()));
        for (error, outcome) in [
            (refused("access_denied", None), Outcome::Left),
            (
                refused("access_denied", Some("email_not_confirmed")),
                Outcome::ConfirmEmail,
            ),
            (
                refused("unauthorized", Some("user is blocked")),
                Outcome::Blocked,
            ),
            (
                AuthError::TokenRefused("invalid_grant".into()),
                other("invalid_grant"),
            ),
            (AuthError::Unreachable(String::new()), Outcome::Unreachable),
            (AuthError::CsrfValidationFailed, Outcome::Elsewhere),
            (
                AuthError::BrowserApiError(String::new()),
                other("no_browser"),
            ),
            (AuthError::ParseError, Outcome::Other(None)),
        ] {
            let boot = boot(Err(error.clone()));
            assert_eq!(boot.token, None);
            let stopped = boot.stopped().unwrap();
            assert_eq!(stopped.outcome, outcome, "{error}");
            assert_eq!(stopped.back, "/learners");
        }
    }

    #[test]
    fn nobody_coming_back_changes_nothing() {
        assert_eq!(
            left(Err(AuthError::SignInTimedOut(String::new())), json!("/")),
            None
        );
        assert_eq!(Boot::parse(answer(None).as_str().unwrap()), Boot::default());
    }
}
