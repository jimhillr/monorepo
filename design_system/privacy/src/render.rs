//! Turns the shared policy text and a manifest into HTML.

use design_system_i18n::{I18n, Message, msg, tr_in};
use pulldown_cmark::{Parser, html};

use crate::manifest::{Manifest, Sent, Stored, Vendor};

/// The shared policy, written once for every app.
const POLICY: &str = include_str!("../../docs/privacy/policy.md");

/// When the shared text last changed, `YYYY-MM-DD`. Change it with
/// `docs/privacy/policy.md`; a page shows the later of this and its
/// manifest's date.
pub const POLICY_CHANGED: &str = "2026-12-23";

/// Who runs every app (Jim, 2026-12-05, decision 0001 open question 3).
pub const OPERATOR: &str = "jimhillr";

/// Where privacy requests go (the same answer).
pub const CONTACT: &str = "privacy@jimhillr.com";

/// The page's own stylesheet: system colours, so it follows the device's
/// light or dark mode and forced colours with no raw colour values.
pub const STYLESHEET: &str = "\
:root { color-scheme: light dark; }
body { margin: 0; background: Canvas; color: CanvasText; font: 1rem/1.6 system-ui, -apple-system, 'Segoe UI', Roboto, Arial, sans-serif; }
main { max-width: 44rem; margin: 0 auto; padding: 1.5rem 1rem 3rem; }
h1 { font-size: 1.75rem; line-height: 1.25; }
h2 { font-size: 1.25rem; margin-top: 2rem; }
a { color: LinkText; }
.table-wrap { overflow-x: auto; }
table { border-collapse: collapse; width: 100%; font-size: 0.9rem; }
th, td { border: 1px solid GrayText; padding: 0.4rem 0.5rem; text-align: left; vertical-align: top; }
code { font-size: 0.9em; overflow-wrap: anywhere; }
.back { margin-bottom: 0; }
";

/// The policy for `manifest` as an HTML fragment: the shared text after
/// its preamble, with the app's details filled in.
pub fn body(manifest: &Manifest) -> String {
    let i18n = &I18n::en_us();
    let text = POLICY
        .split_once("\n---\n")
        .map_or(POLICY, |(_, after)| after)
        .replace("{app}", &markdown_escape(&manifest.app))
        .replace("{last_changed}", &last_changed(manifest));
    let mut out = String::new();
    html::push_html(&mut out, Parser::new(&text));
    let children = manifest
        .children
        .as_deref()
        .map_or(String::new(), |note| format!("<p>{}</p>", escape(note)));
    out.replace("<h2>", "<h1>")
        .replace("</h2>", "</h1>")
        .replace("<h3>", "<h2>")
        .replace("</h3>", "</h2>")
        .replace(
            "<p>{stored}</p>",
            &stored_table(i18n, &manifest.app, &manifest.stored),
        )
        .replace(
            "<p>{sent}</p>",
            &sent_table(i18n, &manifest.app, &manifest.sent),
        )
        .replace("<p>{vendors}</p>", &vendor_table(i18n, &manifest.vendors))
        .replace("<p>{children}</p>\n", &children)
}

/// The whole page, linking `stylesheet` (a same-origin path, so a strict
/// Content Security Policy allows it).
pub fn page(manifest: &Manifest, stylesheet: &str) -> String {
    let i18n = I18n::en_us();
    let app = manifest.app.as_str();
    let title = escape(&tr_in!(i18n, msg::DS_PRIVACY_TITLE, app = app));
    let description = escape(&tr_in!(i18n, msg::DS_PRIVACY_DESCRIPTION, app = app));
    let back = escape(&tr_in!(i18n, msg::DS_PRIVACY_BACK, app = app));
    format!(
        "<!DOCTYPE html>
<html lang=\"en\">
<head>
<meta charset=\"utf-8\">
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">
<title>{title}</title>
<meta name=\"description\" content=\"{description}\">
<link rel=\"stylesheet\" href=\"{}\">
</head>
<body>
<main>
<p class=\"back\"><a href=\"/\">{back}</a></p>
{}</main>
</body>
</html>
",
        escape(stylesheet),
        body(manifest),
    )
}

/// The later of the shared text's date and the manifest's.
fn last_changed(manifest: &Manifest) -> String {
    POLICY_CHANGED
        .max(manifest.last_changed.as_str())
        .to_string()
}

fn stored_table(i18n: &I18n, app: &str, rows: &[Stored]) -> String {
    if rows.is_empty() {
        let nothing = tr_in!(i18n, msg::DS_PRIVACY_KEEPS_NOTHING, app = app);
        return format!("<p>{}</p>\n", escape(&nothing));
    }
    let body: String = rows
        .iter()
        .map(|row| {
            let kind = i18n.text(row.kind.label(), &[]);
            let place = if row.set_by == "us" {
                kind
            } else {
                let service = row.set_by.as_str();
                tr_in!(
                    i18n,
                    msg::DS_PRIVACY_SET_BY,
                    place = kind,
                    service = service
                )
            };
            let why = if row.leaves_device {
                tr_in!(i18n, msg::DS_PRIVACY_LEAVES_DEVICE, why = row.why.as_str())
            } else {
                row.why.clone()
            };
            format!(
                "<tr><td><code>{}</code></td><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>\n",
                escape(&row.key),
                escape(&place),
                escape(&why),
                escape(&row.lifetime),
                yes_no(i18n, row.asks_first()),
            )
        })
        .collect();
    table(
        i18n,
        &[
            msg::DS_PRIVACY_STORED_WHAT,
            msg::DS_PRIVACY_STORED_WHERE,
            msg::DS_PRIVACY_STORED_WHY,
            msg::DS_PRIVACY_STORED_HOW_LONG,
            msg::DS_PRIVACY_ASKS_FIRST,
        ],
        &body,
    )
}

fn sent_table(i18n: &I18n, app: &str, rows: &[Sent]) -> String {
    if rows.is_empty() {
        let nothing = tr_in!(i18n, msg::DS_PRIVACY_SENDS_NOTHING, app = app);
        return format!("<p>{}</p>\n", escape(&nothing));
    }
    let body: String = rows
        .iter()
        .map(|row| {
            let published = if row.counts_only {
                msg::DS_PRIVACY_ONLY_AS_COUNTS
            } else {
                msg::DS_PRIVACY_NO
            };
            format!(
                "<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>\n",
                escape(&row.what),
                escape(&row.to),
                escape(&row.why),
                escape(&row.kept),
                word(i18n, published),
                yes_no(i18n, row.asks_first()),
            )
        })
        .collect();
    table(
        i18n,
        &[
            msg::DS_PRIVACY_SENT_WHAT,
            msg::DS_PRIVACY_SENT_TO,
            msg::DS_PRIVACY_SENT_WHY,
            msg::DS_PRIVACY_SENT_KEPT,
            msg::DS_PRIVACY_SENT_PUBLISHED,
            msg::DS_PRIVACY_ASKS_FIRST,
        ],
        &body,
    )
}

fn vendor_table(i18n: &I18n, rows: &[Vendor]) -> String {
    let body: String = rows
        .iter()
        .map(|row| {
            format!(
                "<tr><td>{}</td><td>{}</td><td>{}</td></tr>\n",
                escape(&row.name),
                escape(&row.role),
                escape(&row.location),
            )
        })
        .collect();
    table(
        i18n,
        &[
            msg::DS_PRIVACY_VENDOR_SERVICE,
            msg::DS_PRIVACY_VENDOR_ROLE,
            msg::DS_PRIVACY_VENDOR_LOCATION,
        ],
        &body,
    )
}

fn table(i18n: &I18n, headers: &[Message], body: &str) -> String {
    let head: String = headers
        .iter()
        .map(|h| format!("<th scope=\"col\">{}</th>", word(i18n, *h)))
        .collect();
    format!(
        "<div class=\"table-wrap\"><table>\n<thead><tr>{head}</tr></thead>\n<tbody>\n{body}</tbody>\n</table></div>\n"
    )
}

fn yes_no(i18n: &I18n, asks: bool) -> String {
    word(
        i18n,
        if asks {
            msg::DS_PRIVACY_YES
        } else {
            msg::DS_PRIVACY_NO
        },
    )
}

/// A message with no arguments, safe inside HTML.
fn word(i18n: &I18n, message: Message) -> String {
    escape(&i18n.text(message, &[]))
}

/// Text made safe inside HTML.
fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// An app name made literal inside Markdown.
fn markdown_escape(text: &str) -> String {
    text.chars()
        .flat_map(|c| {
            let escaped = matches!(
                c,
                '\\' | '`' | '*' | '_' | '[' | ']' | '<' | '>' | '#' | '&'
            );
            escaped
                .then_some('\\')
                .into_iter()
                .chain(std::iter::once(c))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manifest::{Exempt, Kind, Purpose};

    fn manifest() -> Manifest {
        Manifest {
            app: "Test <App>".into(),
            last_changed: "2026-12-06".into(),
            children: None,
            stored: vec![Stored {
                key: "ds-theme".into(),
                kind: Kind::LocalStorage,
                set_by: "us".into(),
                purpose: Purpose::Preference,
                lifetime: "Until you clear it".into(),
                leaves_device: false,
                why: "The look you picked.".into(),
                exempt: None,
            }],
            sent: vec![Sent {
                what: "Page views".into(),
                to: "Cloudflare Web Analytics".into(),
                why: "Counting visits.".into(),
                kept: "6 months".into(),
                purpose: Purpose::Measurement,
                counts_only: true,
                exempt: Some(Exempt::Aggregate),
            }],
            vendors: vec![Vendor {
                name: "Cloudflare".into(),
                role: "Hosting".into(),
                location: "Worldwide".into(),
            }],
        }
    }

    #[test]
    fn fills_every_placeholder() {
        let html = body(&manifest());
        assert!(!html.contains('{'), "a placeholder is left: {html}");
        assert!(
            html.contains("<h1>Privacy at Test &lt;App&gt;</h1>"),
            "{html}"
        );
        assert!(html.contains(&format!("Last changed {POLICY_CHANGED}.")));
        assert!(html.contains("<strong>Erase now instead</strong>"));
        assert!(html.contains("<code>ds-theme</code>"));
        assert!(html.contains("<td>Cloudflare Web Analytics</td>"));
        assert!(html.contains("<td>Only as counts</td><td>No</td>"));
        assert!(html.contains("<td>Cloudflare</td><td>Hosting</td>"));
        assert!(html.contains(CONTACT));
        assert!(html.contains("<h2>What we never do</h2>"));
    }

    #[test]
    fn uses_the_later_date_and_handles_empty_lists() {
        let mut m = manifest();
        m.last_changed = "2026-01-01".into();
        m.stored.clear();
        m.sent.clear();
        m.children = Some("Made for young learners & their parents.".into());
        let html = body(&m);
        assert!(html.contains(&format!("Last changed {POLICY_CHANGED}.")));
        assert!(html.contains("keeps nothing in your browser"));
        assert!(html.contains("sends nothing about you"));
        assert!(html.contains("<p>Made for young learners &amp; their parents.</p>"));
    }

    #[test]
    fn asks_first_follows_the_purpose() {
        assert!(crate::asks_first(Purpose::Experiment, None));
        assert!(!crate::asks_first(
            Purpose::Measurement,
            Some(Exempt::Aggregate)
        ));
        assert!(!crate::asks_first(Purpose::Preference, None));
    }

    #[test]
    fn page_is_a_whole_document() {
        let html = page(&manifest(), "/privacy.css");
        assert!(html.starts_with("<!DOCTYPE html>\n<html lang=\"en\">"));
        assert!(html.contains("<title>Privacy · Test &lt;App&gt;</title>"));
        assert!(html.contains("<link rel=\"stylesheet\" href=\"/privacy.css\">"));
        assert!(
            !html.contains("style="),
            "no inline styles under a strict CSP"
        );
    }

    #[test]
    fn parses_a_manifest() {
        let parsed = Manifest::parse(
            r#"
app = "Bear Down"
last_changed = "2026-12-05"

[[stored]]
key = "bear_down.star"
kind = "local_storage"
purpose = "preference"
lifetime = "Until you take the star off"
why = "The team you starred."

[[vendor]]
name = "Cloudflare"
role = "Hosting"
location = "Worldwide"
"#,
        );
        let parsed = match parsed {
            Ok(m) => m,
            Err(error) => panic!("{error}"),
        };
        assert_eq!(parsed.stored[0].set_by, "us");
        assert!(parsed.sent.is_empty());
        assert!(Manifest::parse("app = \"x\"\nlast_changed = \"y\"\nsurprise = 1\n").is_err());
    }
}
