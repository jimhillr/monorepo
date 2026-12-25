//! A throwaway Email Worker for one question ([standards decision
//! 0055](../../../../standards/docs/decisions/0055-each-product-stands-on-its-own.md)
//! item 3): which address can a product have its mail on? It answers mail
//! to each address in [`FORMS`] from that same address, and says what
//! Cloudflare's checks made of the message. It keeps nothing.
//!
//! This module is the pure part, checked natively by `cargo test`; the
//! workers-rs glue only builds for wasm.

#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

#[cfg(target_arch = "wasm32")]
mod glue;

/// The addresses tried, each with what it is.
pub const FORMS: [(&str, &str); 2] = [
    (
        "privacy@blue-eel.jimhillr.com",
        "the site's own host, served through a proxied CNAME",
    ),
    ("privacy+blue-eel@jimhillr.com", "the plus form"),
];

/// The address in [`FORMS`] a message came to, and what it is.
#[must_use]
pub fn form(to: &str) -> Option<(&'static str, &'static str)> {
    FORMS
        .into_iter()
        .find(|(address, _)| address.eq_ignore_ascii_case(to.trim()))
}

/// The values of each `name` header, in order, unfolded, from a raw message.
#[must_use]
pub fn headers(raw: &[u8], name: &str) -> Vec<String> {
    let text = String::from_utf8_lossy(raw);
    let mut found: Vec<String> = Vec::new();
    let mut open = false;
    for line in text.lines().take_while(|line| !line.is_empty()) {
        if line.starts_with([' ', '\t']) {
            if let (true, Some(value)) = (open, found.last_mut()) {
                value.push(' ');
                value.push_str(line.trim());
            }
            continue;
        }
        open = false;
        if let Some((key, value)) = line.split_once(':')
            && key.trim_end().eq_ignore_ascii_case(name)
        {
            open = true;
            found.push(value.trim().to_string());
        }
    }
    found
}

/// Whether a message may be answered: a person wrote it, not a bounce,
/// another automatic answer or a list (RFC 3834), and it can be threaded.
/// Cloudflare's `reply()` itself refuses a sender without a DMARC pass.
#[must_use]
pub fn may_answer(sender: &str, raw: &[u8]) -> bool {
    let sender = sender.trim();
    let automatic = headers(raw, "Auto-Submitted")
        .iter()
        .any(|v| !v.eq_ignore_ascii_case("no"));
    sender.matches('@').count() == 1
        && !sender.contains(|c: char| c.is_whitespace() || c.is_control() || "<>,;\"".contains(c))
        && !automatic
        && headers(raw, "Precedence").is_empty()
        && headers(raw, "List-Id").is_empty()
        && message_id(raw).is_some()
}

/// The `Message-ID` with its angle brackets, when it is a plain one.
fn message_id(raw: &[u8]) -> Option<String> {
    let id = headers(raw, "Message-ID").into_iter().next()?;
    let inner = id.strip_prefix('<')?.strip_suffix('>')?;
    let plain = inner
        .chars()
        .all(|c| c.is_ascii_graphic() && !"<>".contains(c));
    (plain && !inner.is_empty() && inner.len() <= 250).then_some(id)
}

/// What Cloudflare's own checks said of `method` (`spf`, `dkim`, `dmarc`):
/// the first result in the first `Authentication-Results` header, and only
/// when Cloudflare wrote it. Anything below it could be the sender's.
#[must_use]
pub fn verdict(raw: &[u8], method: &str) -> String {
    let results = headers(raw, "Authentication-Results");
    let Some((server, checks)) = results.first().and_then(|r| r.split_once(';')) else {
        return "missing".into();
    };
    if server.trim() != "mx.cloudflare.net" {
        return "missing".into();
    }
    checks
        .split(';')
        .filter_map(|check| check.trim().split_once('='))
        .find(|(key, _)| key.trim().eq_ignore_ascii_case(method))
        .map(|(_, rest)| {
            rest.chars()
                .take_while(char::is_ascii_alphabetic)
                .collect::<String>()
        })
        .filter(|result| !result.is_empty())
        .unwrap_or_else(|| "missing".into())
}

/// The answer, a raw RFC 5322 message with CRLF line ends, or `None` when
/// the message can't be answered. `id` makes its `Message-ID` its own.
#[must_use]
pub fn answer(to: &str, sender: &str, raw: &[u8], id: u64) -> Option<String> {
    let (address, what) = form(to)?;
    if !may_answer(sender, raw) {
        return None;
    }
    let thread = message_id(raw)?;
    let host = address.split_once('@')?.1;
    let [spf, dkim, dmarc] = ["spf", "dkim", "dmarc"].map(|m| verdict(raw, m));
    Some(
        format!(
            "From: \"Blue Eel mail test\" <{address}>\n\
             To: <{sender}>\n\
             Subject: It works: {address}\n\
             Message-ID: <trial-{id}@{host}>\n\
             In-Reply-To: {thread}\n\
             References: {thread}\n\
             Auto-Submitted: auto-replied\n\
             X-Auto-Response-Suppress: All\n\
             MIME-Version: 1.0\n\
             Content-Type: text/plain; charset=utf-8\n\
             Content-Transfer-Encoding: 7bit\n\
             \n\
             Your test mail to {address} arrived\n\
             ({what}).\n\
             \n\
             What Cloudflare's checks said of your mail:\n\
             SPF {spf}, DKIM {dkim}, DMARC {dmarc}.\n\
             \n\
             This is an automatic answer from a test. Nothing was kept.\n",
            sender = sender.trim(),
        )
        .replace('\n', "\r\n"),
    )
}

/// The `/version.json` and `/infoz` body (deploy decision 0002).
pub fn version_json(var: impl Fn(&str) -> Option<String>) -> String {
    let field = |name: &str| serde_json::Value::String(var(name).unwrap_or_default());
    serde_json::json!({
        "project": field("DEPLOY_PROJECT"),
        "commit": field("DEPLOY_COMMIT"),
        "deployed_at": field("DEPLOY_TIME"),
        "run": field("DEPLOY_RUN"),
    })
    .to_string()
}

#[cfg(test)]
mod tests;
