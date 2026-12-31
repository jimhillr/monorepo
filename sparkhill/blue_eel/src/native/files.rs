//! The files the native app's window loads, compiled into the program, so
//! it needs no network and no files beside it (sparkhill decision 0009
//! item 6): the web app's styles, fonts and JavaScript.

use dioxus::desktop::wry::http::Response;
use std::borrow::Cow;

/// The name of the window's own address for these files, `blueeel://app/`.
pub const SCHEME: &str = "blueeel";

/// Where the window's page finds them. Windows and Android web views have
/// no addresses of their own making, so wry serves them under a host that
/// never leaves the device. On Android Dioxus asks for `https`.
#[cfg(not(any(target_os = "windows", target_os = "android")))]
pub const ORIGIN: &str = "blueeel://app";
#[cfg(target_os = "windows")]
pub const ORIGIN: &str = "http://blueeel.app";
#[cfg(target_os = "android")]
pub const ORIGIN: &str = "https://blueeel.app";

const CSS: &str = "text/css";
const JS: &str = "text/javascript";
const FONT: &str = "font/ttf";

type File = (&'static str, &'static str, &'static [u8]);

/// A file of `public/assets`, under the address the web app gives it.
macro_rules! asset {
    ($path:literal, $kind:expr) => {
        (
            concat!("/assets/", $path),
            $kind,
            include_bytes!(concat!("../../public/assets/", $path)),
        )
    };
}

/// Each file's path, type and content.
const FILES: [File; 15] = [
    ("/run.js", JS, include_bytes!("run.js")),
    ("/device.js", JS, include_bytes!("../device.js")),
    ("/canvas.js", JS, include_bytes!("../canvas.js")),
    asset!("app.css", CSS),
    asset!("runway.css", CSS),
    asset!("seasonal.css", CSS),
    asset!("look.css", CSS),
    asset!("experts.css", CSS),
    asset!("practice-note.css", CSS),
    asset!("fonts/blue-eel-letters.ttf", FONT),
    asset!("fonts/blue-eel-letters-aligned.ttf", FONT),
    asset!("fonts/blue-eel-letters-rigid.ttf", FONT),
    asset!("fonts/blue-eel-letters-rigid-aligned.ttf", FONT),
    asset!("fonts/blue-eel-letters-ideal.ttf", FONT),
    asset!("fonts/blue-eel-letters-ideal-aligned.ttf", FONT),
];

/// The file at `path`, if the app has it. Any origin may read it, because
/// the page and these files are at two addresses of the same window.
pub fn answer(path: &str) -> Option<Response<Cow<'static, [u8]>>> {
    let (_, kind, content) = FILES.iter().find(|(at, _, _)| *at == path)?;
    let mut response = Response::new(Cow::Borrowed(*content));
    let headers = response.headers_mut();
    for (name, value) in [
        ("content-type", *kind),
        ("access-control-allow-origin", "*"),
    ] {
        headers.insert(name, value.parse().ok()?);
    }
    Some(response)
}

/// The answer to an address the app has no file for.
pub fn missing() -> Response<Cow<'static, [u8]>> {
    let mut response = Response::new(Cow::Borrowed(&b"Not found"[..]));
    *response.status_mut() = dioxus::desktop::wry::http::StatusCode::NOT_FOUND;
    response
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    /// Files of `public/assets` only a website needs: its install manifest
    /// and icons, and the scripts for its prerendered first page.
    const WEB_ONLY: [&str; 4] = [
        "/assets/manifest.webmanifest",
        "/assets/first-answer.js",
        "/assets/first-paint.js",
        "/assets/icons/",
    ];

    fn walk(dir: &Path, at: &str, out: &mut Vec<String>) {
        for entry in std::fs::read_dir(dir).expect("public/assets").flatten() {
            let path = format!("{at}/{}", entry.file_name().to_string_lossy());
            if entry.path().is_dir() {
                walk(&entry.path(), &path, out);
            } else {
                out.push(path);
            }
        }
    }

    #[test]
    fn every_file_the_web_app_uses_is_in_the_program() {
        let mut found = Vec::new();
        let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("public/assets");
        walk(&assets, "/assets", &mut found);
        assert!(found.len() > 10, "{found:?}");
        for path in found {
            let web_only = WEB_ONLY.iter().any(|w| path.starts_with(w));
            assert_ne!(answer(&path).is_some(), web_only, "{path}");
        }
    }

    #[test]
    fn a_file_says_what_it_is_and_no_other_path_is_answered() {
        let css = answer("/assets/app.css").expect("app.css");
        assert_eq!(css.headers()["content-type"], "text/css");
        for path in ["/", "/assets/", "/assets/../Cargo.toml", "/etc/passwd"] {
            assert!(answer(path).is_none(), "{path}");
        }
        assert_eq!(missing().status(), 404);
    }
}
