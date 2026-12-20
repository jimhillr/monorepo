//! Minimal HTML pages for browser approval (`/approve`) and session management
//! (`/sessions`), plus form body parsing. Pure, with strict HTML escaping.

use std::fmt::Write as _;

use crate::sessions::{PendingView, SessionSummary};

/// Escape dynamic text for HTML content and attribute values.
#[must_use]
pub fn escape_html(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

/// Parse an `application/x-www-form-urlencoded` body or query string for `key`.
#[must_use]
pub fn form_field(encoded: &str, key: &str) -> Option<String> {
    encoded.split('&').find_map(|pair| {
        let (k, v) = pair.split_once('=')?;
        (percent_decode(k) == key).then(|| percent_decode(v))
    })
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or_default();
                if let Ok(val) = u8::from_str_radix(hex, 16) {
                    out.push(val);
                    i += 3;
                } else {
                    out.push(b'%');
                    i += 1;
                }
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Render the browser approval page (`GET`/`POST /admin/approve`).
#[must_use]
pub fn render_approve_page(
    code: &str,
    approver: &str,
    pending: Option<&PendingView>,
    message: Option<&str>,
) -> String {
    let notice = message.map_or(String::new(), |m| {
        format!("<p><strong>{}</strong></p>", escape_html(m))
    });
    let details = pending.map_or_else(
        || "<p>Enter the code shown by <code>chores creds login</code>.</p>".to_string(),
        |p| {
            format!(
                "<p>Pending session <code>{}</code> (<strong>{}</strong>) — grants 24-hour \
                 <code>jimhillr-agt</code> tokens from secret management, refreshable up to 5 days max.</p>",
                escape_html(&p.id),
                escape_html(&p.label),
            )
        },
    );
    format!(
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\">\
         <title>Approve jimhillr-secrets session</title></head><body>\
         <h1>Approve jimhillr-secrets session</h1>\
         <p>Signed in via Cloudflare Access as <code>{}</code>.</p>\
         {notice}{details}\
         <form method=\"POST\" action=\"/admin/approve\">\
         <label>Session code: <input name=\"code\" value=\"{}\" autocomplete=\"off\" required></label>\
         <button type=\"submit\">Approve session</button></form>\
         <p><a href=\"/admin/sessions\">Manage active sessions</a></p></body></html>",
        escape_html(approver),
        escape_html(code),
    )
}

/// Render the session management page (`GET /admin/sessions`).
#[must_use]
pub fn render_sessions_page(
    approver: &str,
    sessions: &[SessionSummary],
    message: Option<&str>,
) -> String {
    let notice = message.map_or(String::new(), |m| {
        format!("<p><strong>{}</strong></p>", escape_html(m))
    });
    let mut rows = String::new();
    for s in sessions {
        let action =
            if s.status == "active" || s.status.starts_with("approved") || s.status == "pending" {
                format!(
                    "<form method=\"POST\" action=\"/admin/sessions/revoke\">\
                 <input type=\"hidden\" name=\"id\" value=\"{}\">\
                 <button type=\"submit\">Revoke</button></form>",
                    escape_html(&s.id),
                )
            } else {
                String::new()
            };
        let by = s.approved_by.as_deref().unwrap_or("-");
        let _ = write!(
            rows,
            "<tr><td><code>{}</code></td><td>{}</td><td>{}</td><td>{}</td><td>{action}</td></tr>",
            escape_html(&s.id),
            escape_html(&s.label),
            escape_html(&s.status),
            escape_html(by),
        );
    }
    format!(
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\">\
         <title>jimhillr-secrets sessions</title></head><body>\
         <h1>jimhillr-secrets sessions</h1>\
         <p>Signed in via Cloudflare Access as <code>{}</code>. \
         <a href=\"/admin/approve\">Approve a code</a></p>{notice}\
         <table><thead><tr><th>ID</th><th>Label</th><th>Status</th><th>Approved by</th><th>Action</th></tr></thead>\
         <tbody>{rows}</tbody></table></body></html>",
        escape_html(approver),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_html_and_parses_form_fields() {
        assert_eq!(
            escape_html("<script>\"'&</script>"),
            "&lt;script&gt;&quot;&#39;&amp;&lt;/script&gt;"
        );
        assert_eq!(
            form_field("a=1&code=ABCD-EFGH&other=hello+world%21", "code").as_deref(),
            Some("ABCD-EFGH")
        );
        assert_eq!(
            form_field("other=hello+world%21", "other").as_deref(),
            Some("hello world!")
        );
    }

    #[test]
    fn approve_and_sessions_pages_escape_untrusted_labels() {
        let pending = PendingView {
            id: "s1".to_string(),
            label: "<img onerror=1>".to_string(),
            user_code: "ABCD-EFGH".to_string(),
            expires_at: 2_000,
        };
        let html = render_approve_page("ABCD-EFGH", "jim@jimhillr.com", Some(&pending), None);
        assert!(!html.contains("<img"));
        assert!(html.contains("&lt;img onerror=1&gt;"));
        assert!(html.contains("/admin/approve"));
        assert!(html.contains("24-hour"));
        assert!(html.contains("5 days"));

        let summary = SessionSummary {
            id: "s1".to_string(),
            label: "<b>x</b>".to_string(),
            status: "active".to_string(),
            approved_by: Some("jim@jimhillr.com".to_string()),
            created_at: 100,
            access_expires_at: Some(200),
            hard_expires_at: Some(300),
            last_used_at: Some(150),
        };
        let list = render_sessions_page("jim@jimhillr.com", &[summary], Some("revoked"));
        assert!(!list.contains("<b>x</b>"));
        assert!(list.contains("/admin/sessions/revoke"));
    }
}
