//! `chores i18n strings` (decision 0002 point 12): counts the user-facing
//! text literals still written in code, per project, and ratchets the count
//! down to zero from `strings` in its `docs/i18n.toml`, the way the quality
//! ratchet does:
//!
//!   I18N-010  More literals than the baseline: move the new text into a
//!             Fluent file.
//!   I18N-011  A warning: fewer than the baseline; lower it with `--write`.
//!   I18N-012  A project with a `locales/` folder has no `strings`
//!             baseline.
//!
//! What counts, a heuristic that only has to be steady from run to run:
//! in `rsx!`, a string literal that is a text node (not inside a call) or
//! the value of an attribute people read (`title`, `alt`, `placeholder`,
//! `aria_label`, `label`); in `index.html`, text between tags outside
//! `<script>` and `<style>`, and the same attributes plus a description
//! or title `<meta>`'s `content`. A literal counts only when it has a
//! letter outside `{...}`. Tests and build output don't count.

use super::has_extension;

const READ_ATTRS: [&str; 6] = [
    "title",
    "alt",
    "placeholder",
    "aria_label",
    "aria-label",
    "label",
];

/// Whether a tracked path is source whose text counts.
pub fn counts_file(path: &str) -> bool {
    let skip_dir = [
        "/tests/",
        "/target/",
        "/dist/",
        "/node_modules/",
        "/public/",
    ]
    .iter()
    .any(|d| format!("/{path}").contains(d));
    let name = path.rsplit('/').next().unwrap_or(path);
    let test_file = name == "tests.rs" || name.ends_with("_tests.rs") || name.ends_with("_test.rs");
    !skip_dir && !test_file && (has_extension(name, "rs") || name == "index.html")
}

/// The literals in one file, by its name.
pub fn count(path: &str, text: &str) -> usize {
    if has_extension(path, "rs") {
        count_rsx(text)
    } else {
        count_html(text)
    }
}

fn has_words(literal: &str) -> bool {
    let mut depth = 0_u32;
    for c in literal.chars() {
        match c {
            '{' => depth += 1,
            '}' => depth = depth.saturating_sub(1),
            c if depth == 0 && c.is_alphabetic() => return true,
            _ => {}
        }
    }
    false
}

/// Counts literals in every `rsx!` call of a Rust file.
pub fn count_rsx(text: &str) -> usize {
    let mut total = 0;
    let mut rest = text;
    while let Some(at) = rest.find("rsx!") {
        let body = &rest[at + 4..];
        let open = body.trim_start();
        let Some(first) = open.chars().next().filter(|c| matches!(c, '{' | '(' | '[')) else {
            rest = body;
            continue;
        };
        let (n, used) = scan_rsx(&open[first.len_utf8()..]);
        total += n;
        rest = &open[first.len_utf8() + used..];
    }
    total
}

/// Scans a macro body up to its closing bracket; returns the count and
/// the bytes read.
fn scan_rsx(body: &str) -> (usize, usize) {
    let bytes = body.as_bytes();
    let mut stack: Vec<u8> = vec![b'{'];
    let mut count = 0;
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'{' | b'(' | b'[' => stack.push(bytes[i]),
            b'}' | b')' | b']' => {
                stack.pop();
                if stack.is_empty() {
                    return (count, i + 1);
                }
            }
            b'/' if bytes.get(i + 1) == Some(&b'/') => {
                i = body[i..].find('\n').map_or(bytes.len(), |n| i + n);
                continue;
            }
            b'"' => {
                let end = string_end(bytes, i + 1);
                let close = if end > i + 1 && bytes[end - 1] == b'"' {
                    end - 1
                } else {
                    end
                };
                let literal = &body[i + 1..close];
                let in_braces = stack.last() == Some(&b'{');
                if in_braces && has_words(literal) && visible(&body[..i]) {
                    count += 1;
                }
                i = end;
                continue;
            }
            _ => {}
        }
        i += 1;
    }
    (count, bytes.len())
}

/// The index just past the closing quote of a string starting at `from`.
fn string_end(bytes: &[u8], from: usize) -> usize {
    let mut i = from;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => i += 2,
            b'"' => return i + 1,
            _ => i += 1,
        }
    }
    bytes.len()
}

/// Whether a literal after `before` is a text node or a read attribute.
fn visible(before: &str) -> bool {
    let before = before.trim_end();
    let Some(attr) = before.strip_suffix(':') else {
        return before.is_empty() || before.ends_with(['{', '}', ',']);
    };
    let name = attr
        .trim_end()
        .rsplit(|c: char| !(c.is_alphanumeric() || c == '_' || c == '-' || c == '"'))
        .next()
        .unwrap_or("")
        .trim_matches('"');
    READ_ATTRS.contains(&name)
}

/// Counts text nodes and read attributes in an HTML page.
pub fn count_html(text: &str) -> usize {
    let lower = text.to_ascii_lowercase();
    let mut count = 0;
    let mut i = 0;
    while i < text.len() {
        let Some(lt) = text[i..].find('<').map(|n| i + n) else {
            count += usize::from(has_words(text[i..].trim()));
            break;
        };
        count += usize::from(has_words(&decode_free(&text[i..lt])));
        if lower[lt..].starts_with("<!--") {
            i = lower[lt..].find("-->").map_or(text.len(), |n| lt + n + 3);
            continue;
        }
        let gt = text[lt..].find('>').map_or(text.len(), |n| lt + n + 1);
        let tag = &text[lt..gt];
        count += tag_attrs(tag);
        i = gt;
        for raw in ["script", "style"] {
            if lower[lt..].starts_with(&format!("<{raw}")) {
                let close = format!("</{raw}");
                i = lower[gt..].find(&close).map_or(text.len(), |n| gt + n);
            }
        }
    }
    count
}

/// Text between tags without entities like `&nbsp;`.
fn decode_free(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text.trim();
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        rest = rest[amp..].find(';').map_or("", |n| &rest[amp + n + 1..]);
    }
    out.push_str(rest);
    out
}

fn tag_attrs(tag: &str) -> usize {
    let lower = tag.to_ascii_lowercase();
    let mut count = 0;
    for (name, value) in attributes(tag) {
        let name = name.to_ascii_lowercase();
        let read = READ_ATTRS.contains(&name.as_str())
            || (name == "content"
                && lower.starts_with("<meta")
                && (lower.contains("description") || lower.contains("title")));
        if read && has_words(&value) {
            count += 1;
        }
    }
    count
}

/// `name="value"` pairs of one tag.
fn attributes(tag: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut rest = tag;
    while let Some(eq) = rest.find('=') {
        let name = rest[..eq]
            .trim_end()
            .rsplit(char::is_whitespace)
            .next()
            .unwrap_or("");
        let after = rest[eq + 1..].trim_start();
        let Some(quote) = after.chars().next().filter(|c| *c == '"' || *c == '\'') else {
            rest = &rest[eq + 1..];
            continue;
        };
        let value_end = after[1..].find(quote).map_or(after.len(), |n| n + 1);
        out.push((name.to_string(), after[1..value_end].to_string()));
        rest = &after[(value_end + 1).min(after.len())..];
    }
    out
}
