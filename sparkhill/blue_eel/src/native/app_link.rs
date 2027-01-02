//! Signing in on Android (sparkhill decision 0009 item 3). A computer hears
//! the browser's answer on an address of its own (`sign_in.rs`), but Android
//! may put an app to sleep behind its browser. So the browser comes back by
//! opening an address only Blue Eel answers to, which
//! `../../android/MainActivity.kt` hands to the page (`run.js`) and the page
//! to here. `auth_sdk`'s `native::app_link` does the rest, and passes over
//! an address no sign-in of ours asked for: any page or app can open one.
//!
//! An iPad comes back to the same address, but shows the sign-in over the
//! app itself (`ipad/sheet.rs`): it hands the answer to the app that opened
//! the sheet and to no other, and no page or app can open Blue Eel with one.

#![cfg_attr(test, allow(dead_code, reason = "only a tablet signs in with it"))]

#[cfg(target_os = "ios")]
use super::ipad::sheet::{self, Ended};
#[cfg(any(target_os = "android", test))]
use super::links::Window;
#[cfg(any(target_os = "android", test))]
use super::sign_in::SignIns;
use super::sign_in::browser;
use auth_sdk::native::SignedIn;
use auth_sdk::native::app_link::{self, AppLink};
use auth_sdk::provider::AuthError;
#[cfg(any(target_os = "android", test))]
use dioxus::prelude::*;
use std::task::{Context, Poll};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

/// The two addresses, also in `../../android/AndroidManifest.xml` and on
/// Blue Eel's Auth0 application (`installed_too` in the `infra` auth0
/// stack).
const CALLBACK: &str = "com.jimhillr.ajm4nd0cm://callback";
const SIGNED_IN: &str = "com.jimhillr.ajm4nd0cm://signed-in";

/// Hands over each address the app is opened with, and whether that was
/// before the page could listen.
#[cfg(any(target_os = "android", test))]
const LISTEN: &str = "window.blueEelOnReturn((back) => dioxus.send(back)); \
                      await new Promise(() => {});";

fn link() -> AppLink {
    AppLink {
        callback: CALLBACK.to_owned(),
        // An iPad's sheet forgets them by itself.
        signed_in: (!cfg!(target_os = "ios")).then(|| SIGNED_IN.to_owned()),
        ask: browser::asks(),
    }
}

/// What one sign-in opens, and what the app is opened with meanwhile.
pub struct Ways {
    open: UnboundedSender<String>,
    returned: UnboundedReceiver<String>,
}

/// The other ends: the addresses to open, and where to send what comes back.
pub struct Ends {
    pub to_open: UnboundedReceiver<String>,
    pub back: UnboundedSender<String>,
}

pub fn ways() -> (Ways, Ends) {
    let (open, to_open) = unbounded_channel();
    let (back, returned) = unbounded_channel();
    (Ways { open, returned }, Ends { to_open, back })
}

/// Signs in with the tablet's browser, or the iPad's sheet.
pub async fn sign_in(ways: Ways) -> Result<SignedIn, AuthError> {
    let Ways { open, mut returned } = ways;
    let open = |address: &str| {
        let closed = |_| AuthError::BrowserApiError("the window is gone".to_owned());
        open.send(address.to_owned()).map_err(closed)
    };
    let returned = |cx: &mut Context<'_>| -> Poll<Option<String>> { returned.poll_recv(cx) };
    app_link::sign_in_with(browser::config()?, &link(), open, returned).await
}

/// Opens each address a sign-in asks for, until it is over. When the tablet
/// has no browser, `no_browser` is told.
#[cfg(any(target_os = "android", test))]
pub fn open_each(mut to_open: UnboundedReceiver<String>, no_browser: impl FnOnce() + 'static) {
    // Not the page's own task: the page is gone once they are signed in,
    // and the browser is signed out after that.
    dioxus::core::spawn_forever(async move {
        while let Some(address) = to_open.recv().await {
            if !open(address).await {
                return no_browser();
            }
        }
    });
}

/// Shows the one address a sign-in asks for in the iPad's sheet, and hands
/// back what it came to. `closed` stops the sign-in when the person closes
/// the sheet: as on the website, they are then where they were.
#[cfg(target_os = "ios")]
pub fn show(ends: Ends, closed: tokio::task::AbortHandle) {
    let Ends { mut to_open, back } = ends;
    dioxus::core::spawn_forever(async move {
        let Some(address) = to_open.recv().await else {
            return;
        };
        let scheme = CALLBACK
            .split_once(':')
            .map_or(CALLBACK, |(scheme, _)| scheme);
        match sheet::sign_in(&address, scheme).await {
            Ended::CameBack(address) => {
                let _ = back.send(address);
            }
            Ended::Closed => closed.abort(),
            // With nothing to hear from any more, the sign-in ends and says so.
            Ended::NeverOpened => {}
        }
    });
}

/// Opens `address` over the app, in the tablet's browser, and says whether
/// there is one.
#[cfg(any(target_os = "android", test))]
async fn open(address: String) -> bool {
    let Some(window) = try_consume_context::<Window>() else {
        return false;
    };
    let address = serde_json::Value::from(address);
    let opens = format!("return window.BlueEelAndroid.signIn({address});");
    window.0.eval(opens).join().await.unwrap_or(false)
}

/// What to make of an address the app was opened with while no sign-in
/// waited: whether someone came back to a Blue Eel the tablet had closed
/// meanwhile. `early` is when the page wasn't listening yet, so it has only
/// just opened. An open Blue Eel never moves for an address it didn't ask
/// for: a page could send one while a learner is tracing.
#[cfg(any(target_os = "android", test))]
fn too_late(address: &str, early: bool) -> bool {
    early && link().is_callback(address)
}

/// Passes on what the app is opened with, for as long as it is open. Called
/// once, at the root.
#[cfg(any(target_os = "android", test))]
pub fn use_returns(sign_ins: &SignIns) {
    let window = try_use_context::<Window>();
    let sign_ins = sign_ins.clone();
    use_future(move || {
        let (window, sign_ins) = (window.clone(), sign_ins.clone());
        async move {
            let Some(window) = window else { return };
            let mut returns = window.0.eval(LISTEN.to_owned());
            while let Ok((address, early)) = returns.recv::<(String, bool)>().await {
                if !sign_ins.came_back(&address) && too_late(&address, early) {
                    // Its secrets went with the app that asked, so nobody
                    // can use it. The browser may be signed in all the same.
                    sign_ins.started_elsewhere();
                    let config = browser::config().ok();
                    if let Some(Ok(Some(out))) = config.map(|c| link().sign_out(&c)) {
                        open(out).await;
                    }
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn android_opens_the_app_with_these_addresses_and_no_other() {
        let manifest = include_str!("../../android/AndroidManifest.xml");
        let (scheme, _) = CALLBACK.split_once("://").unwrap();
        assert_eq!(manifest.matches("android:scheme=").count(), 1, "one scheme");
        assert!(manifest.contains(&format!("android:scheme=\"{scheme}\"")));
        for address in [CALLBACK, SIGNED_IN] {
            let host = address
                .strip_prefix(scheme)
                .unwrap()
                .trim_matches(['/', ':']);
            assert!(manifest.contains(&format!("android:host=\"{host}\"")));
        }
        assert_eq!(manifest.matches("android:host=").count(), 2);
    }

    #[test]
    fn only_a_blue_eel_that_just_opened_says_it_is_too_late() {
        let answer = format!("{CALLBACK}?code=c&state=s");
        assert!(too_late(&answer, true));
        assert!(!too_late(&answer, false));
        assert!(!too_late(SIGNED_IN, true));
        assert!(!too_late("https://example.com/callback", true));
    }

    #[test]
    fn it_asks_for_what_a_computer_asks_for() {
        assert_eq!(link().ask, browser::asks());
        let out = link().sign_out(&browser::config().unwrap()).unwrap();
        assert!(out.is_some(), "the browser is signed out");
    }
}
