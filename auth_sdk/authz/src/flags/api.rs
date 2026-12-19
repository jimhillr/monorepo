//! `GET /v1/flags` on a product's API host (decision 0007 item 2, cost
//! decision 0005's `flags` category, rule API-009): the caller's resolved
//! choices and persona, as JSON, never cached by anyone but the Worker.
//!
//! The Worker verifies the caller's token (or serves a signed-out visitor
//! with no `sub`), calls [`super::FlagService::resolve`], and answers
//! with [`body`] and [`HEADERS`]:
//!
//! ```json
//! {"flags":{"sponsor":"on","theme":"classic"},"persona":{"key":"new_fan","name":"New fan","sample":null,"expires_at":1765000000}}
//! ```

use std::fmt::Write as _;

use super::Resolved;

/// The route, for the API Worker's route table and `docs/api.toml`.
pub const PATH: &str = "/v1/flags";

/// The headers every answer carries: it is one person's, so no shared
/// cache may keep it.
pub const HEADERS: [(&str, &str); 2] = [
    ("content-type", "application/json; charset=utf-8"),
    ("cache-control", "private, no-store"),
];

/// The JSON body for `resolved`. Flag keys and choices are plain
/// identifiers (PER-001), so they need no escaping; the persona's name is
/// escaped.
#[must_use]
pub fn body(resolved: &Resolved) -> String {
    let mut out = String::from("{\"flags\":{");
    for (i, (key, choice)) in resolved.choices().enumerate() {
        if i > 0 {
            out.push(',');
        }
        let _ = write!(out, "\"{key}\":\"{choice}\"");
    }
    out.push_str("},\"persona\":");
    match resolved.persona() {
        None => out.push_str("null"),
        Some(p) => {
            let _ = write!(out, "{{\"key\":\"{}\",\"name\":", p.key);
            string(&mut out, &p.name);
            out.push_str(",\"sample\":");
            match &p.sample {
                Some(sample) => {
                    let _ = write!(out, "\"{sample}\"");
                }
                None => out.push_str("null"),
            }
            let _ = write!(out, ",\"expires_at\":{}}}", p.expires_at);
        }
    }
    out.push('}');
    out
}

/// Writes `text` as a JSON string.
fn string(out: &mut String, text: &str) {
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '<' => out.push_str("\\u003c"),
            c if u32::from(c) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
}
