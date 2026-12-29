//! The site's edge flags and the rules for each request, free of the
//! Workers runtime.

use auth_sdk_edge_flags::rewrite::RewriteError;
pub use auth_sdk_edge_flags::{Flag, State, States, StoreError};
use design_system_copyright::with_year;

/// The sponsor buttons and links. In preview until the sponsor portal
/// takes live payments (`sponsor/docs/live-readiness.md`), so only Jim
/// sees them. Its default is `preview`, not `off`: nothing writes the KV
/// namespace until pane's flag page lands
/// (standards/issues/edge-flags-3-pane-switches.md), so the code default
/// is the state.
pub const SPONSOR: Flag = Flag {
    key: "sponsor",
    description: "Sponsor buttons and links, until the sponsor portal takes live payments",
    default: State::Preview,
};

/// Every flag the site declares. A `data-flag` key not listed here is
/// never shown.
pub const FLAGS: &[Flag] = &[SPONSOR];

/// The path Cloudflare Access guards. Signing in there sets the
/// `CF_Authorization` cookie for the whole host; the Worker then sends
/// the previewer home.
pub const PREVIEW_PATH: &str = "/preview";

/// Whether `path` is the Access-guarded sign-in path.
#[must_use]
pub fn is_preview_path(path: &str) -> bool {
    path == PREVIEW_PATH
        || path
            .strip_prefix(PREVIEW_PATH)
            .is_some_and(|rest| rest.starts_with('/'))
}

/// Whether a response with this `Content-Type` is a page to rewrite.
#[must_use]
pub fn is_html(content_type: Option<&str>) -> bool {
    content_type.is_some_and(|t| {
        t.split(';')
            .next()
            .is_some_and(|m| m.trim().eq_ignore_ascii_case("text/html"))
    })
}

/// `html` as a visitor sees it under `states`, with its copyright line in
/// `year` (COPY-103), whenever it was built.
///
/// # Errors
///
/// A [`RewriteError`] when the page can't be rewritten; serve an error,
/// never the page unchanged.
pub fn page(
    html: &str,
    states: &States,
    previewer: bool,
    year: i64,
) -> Result<String, RewriteError> {
    let shown = auth_sdk_edge_flags::strip(html, |key| states.shows(key, previewer))?;
    Ok(with_year(&shown, year))
}

/// `Cache-Control` for a rewritten page: `private` whenever a flag is in
/// preview, since the page then differs by visitor, so no shared cache
/// keeps one visitor's copy for another.
#[must_use]
pub fn cache_control(states: &States) -> &'static str {
    if states.any_preview() {
        "private, no-cache"
    } else {
        "public, max-age=0, must-revalidate"
    }
}

/// Validators that tie a cached page to the static file, not to the
/// rewritten copy a visitor got. A browser that cached the page without
/// sponsor parts would send `If-None-Match`, get the asset's `304` and
/// keep showing the old copy after signing in, so the Worker drops these
/// from the asset request and from the rewritten response.
pub const VALIDATORS: [&str; 4] = [
    "If-None-Match",
    "If-Modified-Since",
    "ETag",
    "Last-Modified",
];

/// Whether a header is passed between the asset and the visitor for a
/// rewritten page.
#[must_use]
pub fn passes(name: &str) -> bool {
    !name.eq_ignore_ascii_case("content-length")
        && !VALIDATORS.iter().any(|v| v.eq_ignore_ascii_case(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    const HTML: &str = r#"<html><body><nav><a href="/">Home</a><a data-flag="sponsor" href="https://s/">Sponsor</a></nav><p data-flag="unknown">x</p></body></html>"#;

    #[test]
    fn rewritten_pages_carry_no_validators() {
        for name in [
            "etag",
            "ETag",
            "Last-Modified",
            "if-none-match",
            "If-Modified-Since",
            "Content-Length",
        ] {
            assert!(!passes(name), "{name}");
        }
        for name in [
            "Content-Type",
            "Content-Security-Policy",
            "X-Content-Type-Options",
        ] {
            assert!(passes(name), "{name}");
        }
    }

    fn stored(raw: &str) -> States {
        States::resolve(FLAGS, &Ok(Some(raw.to_string())))
    }

    fn shows_sponsor(states: &States, previewer: bool) -> bool {
        page(HTML, states, previewer, 2027)
            .unwrap_or_default()
            .contains("Sponsor")
    }

    #[test]
    fn off_hides_the_sponsor_parts_from_everyone() {
        let states = stored(r#"{"sponsor":"off"}"#);
        assert!(!shows_sponsor(&states, false));
        assert!(!shows_sponsor(&states, true));
    }

    #[test]
    fn preview_shows_them_to_previewers_only() {
        let states = stored(r#"{"sponsor":"preview"}"#);
        assert!(!shows_sponsor(&states, false));
        assert!(shows_sponsor(&states, true));
    }

    #[test]
    fn on_shows_them_to_everyone() {
        let states = stored(r#"{"sponsor":"on"}"#);
        assert!(shows_sponsor(&states, false));
        assert!(shows_sponsor(&states, true));
    }

    #[test]
    fn a_kv_failure_falls_back_to_preview_never_to_on() {
        let states = States::resolve(FLAGS, &Err(StoreError("KV down".to_string())));
        assert_eq!(states.get("sponsor"), Some(State::Preview));
        assert!(!shows_sponsor(&states, false));
        assert!(shows_sponsor(&states, true));
    }

    #[test]
    fn undeclared_flags_are_always_removed() {
        let states = stored(r#"{"unknown":"on"}"#);
        assert!(
            !page(HTML, &states, true, 2027)
                .unwrap_or_default()
                .contains("<p")
        );
    }

    #[test]
    fn a_page_built_last_year_is_served_with_this_year() {
        use design_system_copyright::html;
        let built = format!("<footer>{}</footer>", html(2026));
        let served = page(&built, &stored("{}"), false, 2027).unwrap_or_default();
        assert_eq!(served, format!("<footer>{}</footer>", html(2027)));
    }

    #[test]
    fn preview_path_matches_only_preview() {
        assert!(is_preview_path("/preview"));
        assert!(is_preview_path("/preview/"));
        assert!(is_preview_path("/preview/x"));
        assert!(!is_preview_path("/previews"));
        assert!(!is_preview_path("/"));
    }

    #[test]
    fn only_html_is_rewritten() {
        assert!(is_html(Some("text/html")));
        assert!(is_html(Some("text/html; charset=utf-8")));
        assert!(is_html(Some("TEXT/HTML")));
        assert!(!is_html(Some("text/plain")));
        assert!(!is_html(None));
    }

    #[test]
    fn pages_that_differ_by_visitor_are_private() {
        assert_eq!(
            cache_control(&stored(r#"{"sponsor":"preview"}"#)),
            "private, no-cache"
        );
        assert_eq!(
            cache_control(&stored(r#"{"sponsor":"on"}"#)),
            "public, max-age=0, must-revalidate"
        );
    }
}
