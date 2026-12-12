//! Remove flagged parts of a page with Cloudflare's `lol_html` streaming
//! HTML rewriter, the engine behind the Workers `HTMLRewriter`.

use lol_html::{RewriteStrSettings, element, rewrite_str};

/// The attribute that marks a flagged part: `data-flag="<key>"`.
pub const ATTRIBUTE: &str = "data-flag";

/// The rewriter refused the page, so it must not be served as is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RewriteError(pub String);

/// `html` with every element whose `data-flag` key `shows` refuses taken
/// out, children and all. An element with an empty `data-flag` is taken
/// out too.
///
/// # Errors
///
/// A [`RewriteError`] when `lol_html` fails; the caller must then serve
/// nothing of the page, never the page unchanged.
pub fn strip(html: &str, shows: impl Fn(&str) -> bool) -> Result<String, RewriteError> {
    rewrite_str(
        html,
        RewriteStrSettings {
            element_content_handlers: vec![element!("[data-flag]", |el| {
                let key = el.get_attribute(ATTRIBUTE).unwrap_or_default();
                if key.trim().is_empty() || !shows(key.trim()) {
                    el.remove();
                }
                Ok(())
            })],
            ..RewriteStrSettings::new()
        },
    )
    .map_err(|e| RewriteError(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = r#"<!DOCTYPE html>
<html><body>
<nav><a href="/">Home</a><a data-flag="sponsor" class="ds-btn" href="https://s/">Sponsor</a></nav>
<p>See every app<span data-flag="sponsor"> or <a href="https://s/">sponsor one</a></span>.</p>
<section data-flag="news"><h2>News</h2><p data-flag="sponsor">nested</p></section>
<p data-flag="">empty</p>
</body></html>
"#;

    fn result(shows: impl Fn(&str) -> bool) -> String {
        strip(PAGE, shows).unwrap_or_default()
    }

    #[test]
    fn hidden_flags_take_their_whole_element_out() {
        let out = result(|_| false);
        assert!(!out.contains("Sponsor"));
        assert!(!out.contains("sponsor one"));
        assert!(!out.contains("News"));
        assert!(!out.contains("empty"));
        assert!(out.contains(r#"<a href="/">Home</a>"#));
        assert!(out.contains("<p>See every app.</p>"));
    }

    #[test]
    fn shown_flags_stay_as_they_are() {
        let out = result(|key| key == "sponsor");
        assert!(
            out.contains(r#"<a data-flag="sponsor" class="ds-btn" href="https://s/">Sponsor</a>"#)
        );
        assert!(out.contains("sponsor one"));
        // A shown flag inside a hidden one goes with its parent.
        assert!(!out.contains("nested"));
        assert!(!out.contains("News"));
    }

    #[test]
    fn an_element_with_no_key_is_always_removed() {
        assert!(!result(|_| true).contains("empty"));
    }

    #[test]
    fn a_page_without_flags_is_unchanged() {
        let page = "<!DOCTYPE html><html><body><p>Plain</p></body></html>";
        assert_eq!(strip(page, |_| false), Ok(page.to_string()));
    }
}
