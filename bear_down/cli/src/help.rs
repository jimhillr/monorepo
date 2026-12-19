//! Bear Down's `/help` page: the user guide (`docs/user/README.md`) as
//! static HTML on Bear Down's own origin, written at build time. The footer's
//! Privacy and Help links and `llms.txt` point here instead of at the
//! repository, which goes private (forge decision 0009, `PRV-002`).
//!
//! It reads with JavaScript off (WEB-201). Every heading gets a GitHub-style
//! id (`## Getting help` is `#getting-help`), so the old anchors still work.
//! `bear_down page --site <dir>` writes it as `help.html`, which Cloudflare
//! Pages serves at `/help`, beside the shared `pages.css`.

use pulldown_cmark::{CowStr, Event, Options, Parser, Tag, TagEnd, html};

/// Where the page is served.
pub const PATH: &str = "/help";

/// The user guide's source, built into the binary.
const GUIDE: &str = include_str!("../../docs/user/README.md");

/// A heading's anchor: lowercase letters and digits, words joined by `-`.
fn slug(text: &str) -> String {
    let mut out = String::new();
    for c in text.trim().chars() {
        if c.is_alphanumeric() {
            out.extend(c.to_lowercase());
        } else if (c == ' ' || c == '-' || c == '_') && !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_matches('-').to_string()
}

/// `markdown` as HTML, with an id on every heading that has none.
fn render(markdown: &str) -> String {
    let mut events: Vec<Event> = Parser::new_ext(markdown, Options::ENABLE_TABLES).collect();
    for i in 0..events.len() {
        if !matches!(&events[i], Event::Start(Tag::Heading { id: None, .. })) {
            continue;
        }
        let mut text = String::new();
        for event in events.iter().skip(i + 1) {
            match event {
                Event::End(TagEnd::Heading(_)) => break,
                Event::Text(t) | Event::Code(t) => text.push_str(t),
                _ => {}
            }
        }
        if let Event::Start(Tag::Heading { id, .. }) = &mut events[i] {
            *id = Some(CowStr::from(slug(&text)));
        }
    }
    let mut out = String::new();
    html::push_html(&mut out, events.into_iter());
    out
}

/// The whole page.
pub fn page() -> String {
    format!(
        "<!DOCTYPE html>
<html lang=\"en\">
<head>
<meta charset=\"utf-8\">
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">
<title>Help · Bear Down</title>
<meta name=\"description\" content=\"How to use Bear Down's weekly NFL rooting guide, what it stores and sends, and how to get help.\">
<link rel=\"icon\" href=\"/favicon.svg\" type=\"image/svg+xml\">
<link rel=\"apple-touch-icon\" href=\"/apple-touch-icon.png\">
<link rel=\"stylesheet\" href=\"{}\">
</head>
<body>
<main>
{}<p class=\"back\"><a href=\"/\">Back to this week's rooting guide</a></p>
</main>
</body>
</html>
",
        crate::money::STYLESHEET_PATH,
        render(GUIDE)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugs_match_the_old_anchors() {
        assert_eq!(slug("Getting help"), "getting-help");
        assert_eq!(slug("Privacy"), "privacy");
        assert_eq!(
            slug("How to tell us a verdict is wrong"),
            "how-to-tell-us-a-verdict-is-wrong"
        );
        assert_eq!(slug("bear_down user guide"), "bear-down-user-guide");
    }

    #[test]
    fn page_has_the_footer_anchors_and_no_repo_links() {
        let page = page();
        assert!(page.starts_with("<!DOCTYPE html>"));
        assert!(page.contains("id=\"privacy\""), "Privacy anchor");
        assert!(page.contains("id=\"getting-help\""), "Help anchor");
        assert!(page.contains("href=\"/pages.css\""));
        assert!(!page.contains("github.com"), "no links to the repository");
    }

    /// The first spot where `text` holds UTF-8 that was decoded as Latin-1
    /// and saved again (mojibake), such as `â€¦` for `…`: an `â` followed by
    /// a C1 control, or an `Ã`.
    fn mojibake(text: &str) -> Option<usize> {
        let chars: Vec<(usize, char)> = text.char_indices().collect();
        chars.windows(2).find_map(|pair| {
            let [(at, first), (_, next)] = pair else {
                return None;
            };
            let garbled =
                *first == '\u{c3}' || (*first == '\u{e2}' && ('\u{80}'..='\u{9f}').contains(next));
            garbled.then_some(*at)
        })
    }

    #[test]
    fn mojibake_finds_a_double_encoded_ellipsis() {
        assert_eq!(mojibake("games\u{e2}\u{80}\u{a6}"), Some(5));
        assert_eq!(mojibake("A \u{c3}\u{a9}"), Some(2));
        assert_eq!(mojibake("games\u{2026} \u{2212}1.4% \u{e2}"), None);
    }

    /// `/help` serves the guide to fans, so a bad paste must not reach it
    /// (bytes `c3 a2 c2 80 c2 a6` showed after "Loading this week's games").
    #[test]
    fn guide_has_no_mojibake() {
        if let Some(at) = mojibake(GUIDE) {
            let line = GUIDE[..at].lines().count();
            panic!("docs/user/README.md line {line} holds mojibake");
        }
    }
}
