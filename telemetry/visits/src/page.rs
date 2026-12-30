//! The page's half: what it tells its own server, and when.

/// Away from the page for this long, someone who comes back starts a new
/// visit: the usual half hour.
pub const AWAY_MS: u32 = 30 * 60 * 1000;

/// Whether a page load starts a visit: it came from outside the site (or
/// from nowhere, such as a typed address), and isn't a reload or the back
/// button. `navigation` is the browser's word for how it got here; a
/// product may add its own word for a return from its sign-in, which is
/// [`SIGN_IN`].
#[must_use]
pub fn starts(referrer: &str, origin: &str, navigation: &str) -> bool {
    let from_here = !origin.is_empty()
        && referrer
            .strip_prefix(origin)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'));
    !from_here && !matches!(navigation, "reload" | "back_forward" | SIGN_IN)
}

/// The `navigation` of a page that opened because a sign-in came back.
pub const SIGN_IN: &str = "sign_in";

/// What the page sends: one yes or no. The server takes this field and no
/// other.
#[must_use]
pub fn body(starts: bool) -> String {
    format!(r#"{{"starts":{starts}}}"#)
}

#[cfg(test)]
mod tests {
    use super::*;

    const HERE: &str = "https://app.example";

    #[test]
    fn a_visit_starts_from_outside_the_site() {
        for from in [
            "",
            "https://www.example.com/",
            "https://app.example.evil.example/",
        ] {
            assert!(starts(from, HERE, "navigate"), "{from}");
            for word in ["reload", "back_forward", SIGN_IN] {
                assert!(!starts(from, HERE, word), "{from} {word}");
            }
        }
        assert!(!starts("https://app.example/letter", HERE, "navigate"));
        assert!(!starts(HERE, HERE, ""));
        assert!(starts("", "", "navigate"));
    }

    #[cfg(feature = "count")]
    #[test]
    fn the_server_takes_what_the_page_sends() {
        for starts in [true, false] {
            let read: crate::count::Opened = serde_json::from_str(&body(starts)).unwrap();
            assert_eq!(read.starts, starts);
        }
    }
}
