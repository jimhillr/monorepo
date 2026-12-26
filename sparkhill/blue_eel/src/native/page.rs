//! The native app's page: what the window opens before Dioxus draws in it.

use super::files::ORIGIN;

/// What the page may load and run: the web app's policy
/// (`../blue_eel_cloudflare/_headers`) with these differences, each forced
/// by how a Dioxus window works.
///
/// - `script-src` allows inline scripts and JavaScript from a string:
///   Dioxus starts the page and answers `eval` that way. Blue Eel's own
///   calls still never pass code (`src/device/native.rs`), and no script
///   can come from the network.
/// - `connect-src` has no website at all, only the window itself and the
///   socket on this device that Dioxus sends page changes over.
/// - Blue Eel's files have their own address in the window
///   (`src/native/files.rs`).
/// - `frame-ancestors` is left out: a `<meta>` policy can't have it, and
///   nothing can frame a window.
fn policy() -> String {
    [
        "default-src 'none'".to_owned(),
        format!("script-src 'self' 'unsafe-inline' 'unsafe-eval' {ORIGIN}"),
        "connect-src 'self' ws://127.0.0.1:*".to_owned(),
        "img-src 'self'".to_owned(),
        format!("style-src 'self' {ORIGIN}"),
        "style-src-attr 'unsafe-inline'".to_owned(),
        format!("font-src 'self' {ORIGIN}"),
        "manifest-src 'none'".to_owned(),
        "worker-src 'none'".to_owned(),
        "object-src 'none'".to_owned(),
        "base-uri 'none'".to_owned(),
        "form-action 'none'".to_owned(),
    ]
    .join("; ")
}

/// The page, with its policy and where its files are filled in.
pub fn html() -> String {
    include_str!("index.html")
        .replace("{policy}", &policy())
        .replace("{files}", &format!("{ORIGIN}/"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn directives(policy: &str) -> BTreeMap<&str, &str> {
        policy
            .split(';')
            .filter_map(|d| d.trim().split_once(' '))
            .collect()
    }

    /// A stricter web policy must reach the native app too.
    #[test]
    fn the_policy_is_the_web_apps_but_for_what_a_window_needs() {
        let headers = include_str!("../../../blue_eel_cloudflare/_headers");
        let web = headers
            .lines()
            .find_map(|l| l.trim().strip_prefix("Content-Security-Policy: "))
            .expect("the web app's policy");
        let native = policy();
        let native = directives(&native);
        let differ = [
            "script-src",
            "connect-src",
            "style-src",
            "font-src",
            "manifest-src",
        ];
        for (name, value) in directives(web) {
            if name == "frame-ancestors" {
                assert_eq!(native.get(name), None);
            } else if !differ.contains(&name) {
                assert_eq!(native.get(name), Some(&value), "{name}");
            }
        }
    }

    #[test]
    fn nothing_comes_from_a_website() {
        let page = html();
        assert!(!page.contains('{') && page.contains(&policy()));
        for part in page.split(['"', ' ', ';']) {
            assert!(
                !part.starts_with("https:")
                    && (!part.starts_with("http:") || part.starts_with(ORIGIN)),
                "{part}"
            );
        }
    }
}
