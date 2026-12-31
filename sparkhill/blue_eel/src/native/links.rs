//! Links in the native app. Its window shows Blue Eel and nothing else, so
//! `run.js` hands each link pressed in it to [`use_links`]: one of Blue
//! Eel's own pages opens here, and everything else in the system's browser.
//! A page the website opens in a new tab opens there, on the website. A
//! grown-up answers a question before any link leaves (`grown_up_check.rs`).

use super::grown_up_check::Check;
use super::servers::SITE;
use crate::Route;
use dioxus::document::Document;
use dioxus::prelude::*;
use feedback_dioxus::Created;
use std::rc::Rc;

/// The window's own document, which runs the app's `run.js`. `App` keeps
/// it before Blue Eel's takes its place (`../device/native.rs`).
#[derive(Clone)]
pub struct Window(pub Rc<dyn Document>);

/// The private link someone last pressed. A browser keeps its secret in
/// the page's address, which this window has none of.
#[derive(Clone, Copy)]
struct Pressed(Signal<Option<Created>>);

/// Waits for links from the window, for good.
const LISTEN: &str =
    "window.blueEelLinks((link) => dioxus.send(link)); await new Promise(() => {});";

/// Where a pressed link goes.
#[derive(Debug, PartialEq, Eq)]
enum Goes {
    /// To a page in this window.
    Here(String),
    /// To the system's browser, or its mail app.
    Out(String),
    /// Nowhere: an address Blue Eel never links to.
    Nowhere,
}

/// Where `href` goes, `new_tab` when the website opens it in one.
fn goes(href: &str, new_tab: bool) -> Goes {
    let path = href.starts_with('/') && !href.starts_with("//");
    match href.split_once(':').map(|(scheme, _)| scheme) {
        _ if path && new_tab => Goes::Out(format!("{SITE}{href}")),
        _ if path => Goes::Here(href.to_owned()),
        Some("https" | "mailto") => Goes::Out(href.to_owned()),
        _ => Goes::Nowhere,
    }
}

/// Opens every link pressed in the window from now on. Called once, inside
/// the router.
pub fn use_links() {
    let mut pressed = use_context_provider(|| Pressed(Signal::new(None))).0;
    // None where a page is drawn with no window: a prerender, a test.
    let window = try_use_context::<Window>();
    let check = try_use_context::<Check>();
    let navigator = use_navigator();
    use_future(move || {
        let links = window
            .as_ref()
            .map(|window| window.0.eval(LISTEN.to_owned()));
        let window = window.clone();
        async move {
            let Some(mut links) = links else { return };
            while let Ok((href, new_tab)) = links.recv::<(String, bool)>().await {
                match goes(&href, new_tab) {
                    Goes::Here(path) => {
                        pressed.set(Created::from_link(&path));
                        if let Ok(page) = path.parse::<Route>() {
                            navigator.push(page);
                        }
                    }
                    // On its own: the next link may be pressed before the
                    // answer comes.
                    Goes::Out(url) => {
                        let window = window.clone();
                        spawn(async move {
                            if let Some((check, window)) = check.zip(window)
                                && check.passes().await
                            {
                                open(&window, url);
                            }
                        });
                    }
                    Goes::Nowhere => {}
                }
            }
        }
    });
}

/// Opens `url` in the system's browser or mail app.
#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn open(_: &Window, url: String) {
    // A thread of its own: a browser may take a while.
    std::thread::spawn(move || webbrowser::open(&url));
}

/// Opens `url` in the tablet's browser or mail app, which only
/// `../../android/MainActivity.kt` can ask for.
#[cfg(target_os = "android")]
fn open(window: &Window, url: String) {
    let url = serde_json::Value::from(url);
    window.0.eval(format!("window.BlueEelAndroid.open({url});"));
}

/// Opens `url` in the iPad's browser or mail app.
#[cfg(target_os = "ios")]
fn open(_: &Window, url: String) {
    super::ipad::open(&url);
}

/// The private link pressed to open the page now on show, if it was one.
pub fn private_link() -> Option<Created> {
    try_consume_context::<Pressed>().and_then(|pressed| pressed.0.peek().clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_open_here_and_the_rest_in_the_systems_browser() {
        let out = |url: &str| Goes::Out(url.to_owned());
        assert_eq!(goes("/join", false), Goes::Here("/join".to_owned()));
        assert_eq!(
            goes("/word?practice=b,d", true),
            out("https://blue-eel.jimhillr.com/word?practice=b,d")
        );
        for url in ["https://example.com/a:b", "mailto:privacy@jimhillr.com"] {
            assert_eq!(goes(url, false), out(url));
            assert_eq!(goes(url, true), out(url));
        }
        for href in [
            "//example.com",
            "http://example.com",
            "file:///etc/hosts",
            "javascript:alert(1)",
            "vscode://open",
            "join",
            "",
        ] {
            assert_eq!(goes(href, false), Goes::Nowhere, "{href}");
            assert_eq!(goes(href, true), Goes::Nowhere, "{href}");
        }
    }
}
