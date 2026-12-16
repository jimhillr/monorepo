//! PR-001 description check on Cloudflare Workers (Phase 1 of
//! `forge/docs/plans/2026-12-private-github.md`, `forge decision 0009`).
//!
//! Replaces `.github/workflows/pull-request-summary.yml` (~244 Actions runs /
//! 16h) by evaluating PR descriptions directly on `pull_request` webhooks and
//! posting the `PR summary` check run from `jimhillr-gate` (0 Actions minutes,
//! 0 new Cron Triggers, Workers Free).
//!
//! Keep rules in step with `standards/scripts/pr-summary-check.sh` and
//! `chores/src/pr_body.rs`.

use std::collections::BTreeMap;

use serde_json::{Value, json};

/// The GitHub check run name expected by `forge/reviewer` (`PR_SUMMARY_CHECK`).
pub const CHECK_NAME: &str = "PR summary";

const REQUIREMENT_TAGS: &[&str] = &[
    "must-requirement-changed",
    "requirement-changed",
    "requirements-unchanged",
];
const COST_TAGS: &[&str] = &["cost-changed", "cost-unchanged"];
const RISK_TAGS: &[&str] = &[
    "risk-changed",
    "risk-unchanged",
    "threat-risk-changed",
    "threat-risk-unchanged",
];
const DOCS_TAGS: &[&str] = &["docs-only", "docs-changed", "docs-unchanged"];

const UI_DIRS: &[&str] = &[
    "web",
    "webapp",
    "website",
    "www",
    "ui",
    "manage",
    "desktop",
    "mobile",
    "static",
    "public",
    "assets",
    "components",
    "design_system",
    "blue_eel",
];

const UI_EXTS: &[&str] = &[
    "css", "scss", "sass", "html", "htm", "tsx", "jsx", "svelte", "vue", "ftl",
];
const UI_DIR_EXTS: &[&str] = &[
    "rs", "ts", "js", "mjs", "svg", "png", "jpg", "jpeg", "webp", "gif", "ico", "woff2",
];

const SUMMARY_ACTIONS: &[&str] = &[
    "opened",
    "edited",
    "reopened",
    "synchronize",
    "ready_for_review",
];

/// A `pull_request` webhook event that should get a `PR summary` check run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SummaryEvent {
    pub number: u64,
    pub head_sha: String,
    pub body: String,
}

/// Extracts a [`SummaryEvent`] from a GitHub webhook delivery, or `None` when
/// the event isn't a non-Dependabot PR description event.
#[must_use]
pub fn parse_event(event: &str, payload: &Value) -> Option<SummaryEvent> {
    if event != "pull_request" {
        return None;
    }
    let action = payload.get("action").and_then(Value::as_str)?;
    if !SUMMARY_ACTIONS.contains(&action) {
        return None;
    }
    let author = payload
        .pointer("/pull_request/user/login")
        .and_then(Value::as_str)
        .unwrap_or("");
    if author == "dependabot[bot]" {
        return None;
    }
    let number = payload
        .pointer("/pull_request/number")
        .or_else(|| payload.get("number"))
        .and_then(Value::as_u64)?;
    let head_sha = payload
        .pointer("/pull_request/head/sha")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())?
        .to_string();
    let body = payload
        .pointer("/pull_request/body")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    Some(SummaryEvent {
        number,
        head_sha,
        body,
    })
}

/// Result of checking a PR description against PR-001.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SummaryResult {
    pub title: String,
    pub summary: String,
    pub warnings: Vec<String>,
}

/// Evaluates `body` and `changed_files` (added/modified/renamed paths) against
/// PR-001 (`standards/docs/pull-requests.md`). Warnings only: never fails CI.
#[must_use]
pub fn check_description(body: &str, changed_files: &[String]) -> SummaryResult {
    let cleaned = strip_html_comments(&body.replace('\r', ""));
    let sections = parse_sections(&cleaned);

    let mut warnings = Vec::new();
    let mut counts = Vec::new();

    if let Some(att) = sections.get("Attention") {
        check_attention_tags(att, &mut warnings);
    }

    let plans: Vec<&str> = changed_files
        .iter()
        .map(String::as_str)
        .filter(|p| is_plan_file(p))
        .collect();
    if !plans.is_empty()
        && let Some(cost) = sections.get("Cost changes")
    {
        let missing = missing_scales(cost);
        if !missing.is_empty() {
            let more = if plans.len() > 1 {
                format!(" and {} more", plans.len() - 1)
            } else {
                String::new()
            };
            warnings.push(format!(
                "This PR changes a plan or decision (`{}`{more}), so \"## Cost changes\" must estimate its cost as implemented across all current projects, at 5x and at 100x as many: name Now, 5x and 100x (missing {}). See \"Cost at scale\" in standards/docs/cost.md.",
                plans[0],
                missing.join(", ")
            ));
        }
    }

    let ui_files: Vec<&str> = changed_files
        .iter()
        .map(String::as_str)
        .filter(|p| is_ui_file(p))
        .collect();

    for &(name, max_words) in &[
        ("Attention", 0_usize),
        ("What changed", 50),
        ("Why", 50),
        ("Cost changes", 24),
        ("Risk changes", 24),
        ("Screenshots", usize::MAX),
        ("Details", 0),
    ] {
        let content = sections.get(name);
        if name == "Screenshots" {
            if !ui_files.is_empty() {
                let missing = content.is_none_or(|t| count_words(t) == 0 || is_placeholder(t));
                if missing {
                    let more = if ui_files.len() > 1 {
                        format!(" and {} more", ui_files.len() - 1)
                    } else {
                        String::new()
                    };
                    warnings.push(format!(
                        "This PR changes what users see (`{}`{more}), so it needs a \"## Screenshots\" section with before and after screenshots (`chores screenshots`), or \"None.\" and why nothing visible changes. See \"Screenshots\" in standards/docs/pull-requests.md.",
                        ui_files[0]
                    ));
                }
            }
            continue;
        }
        let Some(text) = content else {
            if name == "Attention" {
                warnings.push("The description has no \"## Attention\" section; run `chores badges` and put its output first.".to_string());
            } else {
                warnings.push(format!("The description has no \"## {name}\" section."));
            }
            continue;
        };
        if max_words == 0 {
            continue;
        }
        let words = count_words(text);
        counts.push(format!("{name} {words}"));
        let limit = if max_words == 24 {
            "under 25 words".to_string()
        } else {
            format!("at most {max_words} words")
        };
        if is_placeholder(text) {
            warnings.push(format!(
                "The \"## {name}\" section is still the template's placeholder."
            ));
        } else if words == 0 {
            if name.starts_with("Cost") || name.starts_with("Risk") {
                warnings.push(format!(
                    "The \"## {name}\" section is empty; write \"None.\" when nothing changes."
                ));
            } else {
                warnings.push(format!(
                    "The \"## {name}\" section is empty; keep it to {limit}."
                ));
            }
        } else if words > max_words {
            warnings.push(format!(
                "The \"## {name}\" section is {words} words; keep it to {limit} and move the rest to Details or a linked doc."
            ));
        }
    }

    let summary_line = if counts.is_empty() {
        "none found".to_string()
    } else {
        counts.join(", ")
    };
    let title = if warnings.is_empty() {
        format!("PR-001 ok: {summary_line} words.")
    } else {
        format!("PR-001: {} warning(s)", warnings.len())
    };
    let mut summary = format!(
        "### PR description (PR-001)\n\nWords per section: {summary_line}. Limits: What changed and Why at most 50, Cost changes and Risk changes under 25.\n"
    );
    for w in &warnings {
        summary.push_str("\n- ");
        summary.push_str(w);
    }
    SummaryResult {
        title,
        summary,
        warnings,
    }
}

/// Builds the `POST /repos/{owner}/{repo}/check-runs` JSON payload for
/// `PR summary` (warnings-only: always `conclusion: "success"`).
#[must_use]
pub fn check_run_payload(head_sha: &str, result: &SummaryResult) -> Value {
    json!({
        "name": CHECK_NAME,
        "head_sha": head_sha,
        "status": "completed",
        "conclusion": "success",
        "output": {
            "title": result.title,
            "summary": result.summary,
        }
    })
}

fn strip_html_comments(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(start) = rest.find("<!--") {
        out.push_str(&rest[..start]);
        rest = &rest[start + 4..];
        if let Some(end) = rest.find("-->") {
            rest = &rest[end + 3..];
        } else {
            return out;
        }
    }
    out.push_str(rest);
    out
}

fn parse_sections(body: &str) -> BTreeMap<&'static str, String> {
    const KNOWN: &[&str] = &[
        "Attention",
        "What changed",
        "Why",
        "Cost changes",
        "Risk changes",
        "Screenshots",
        "Details",
    ];
    let mut map: BTreeMap<&'static str, String> = BTreeMap::new();
    let mut current: Option<&'static str> = None;
    for line in body.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix('#') {
            let heading = rest.trim_start_matches('#').trim();
            current = KNOWN
                .iter()
                .copied()
                .find(|k| k.eq_ignore_ascii_case(heading));
            if let Some(name) = current {
                map.entry(name).or_default();
            }
            continue;
        }
        if matches!(trimmed, "---" | "***" | "___") {
            current = None;
            continue;
        }
        if let Some(name) = current {
            let buf = map.entry(name).or_default();
            buf.push_str(line);
            buf.push('\n');
        }
    }
    map
}

fn count_words(text: &str) -> usize {
    // Drop Markdown link targets `](...)` and bare `http(s)://...` URLs.
    let mut stripped = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(idx) = rest.find("](") {
        stripped.push_str(&rest[..=idx]);
        rest = &rest[idx + 2..];
        if let Some(close) = rest.find(')') {
            rest = &rest[close + 1..];
        } else {
            break;
        }
    }
    stripped.push_str(rest);
    stripped
        .split_whitespace()
        .filter(|w| !w.starts_with("http://") && !w.starts_with("https://"))
        .count()
}

fn is_placeholder(text: &str) -> bool {
    let t = text.trim();
    t.starts_with('<') && t.ends_with('>')
}

fn check_attention_tags(section: &str, warnings: &mut Vec<String>) {
    let (mut req, mut cost, mut risk, mut docs) = (0_usize, 0, 0, 0);
    for line in section.lines() {
        let Some(rest) = line.trim_start().strip_prefix("- ") else {
            continue;
        };
        let tag = rest
            .split_whitespace()
            .find(|tok| tok.chars().any(|c| c.is_ascii_alphanumeric()))
            .unwrap_or("")
            .trim_end_matches(':')
            .trim_matches('`');
        if REQUIREMENT_TAGS.contains(&tag) {
            req += 1;
        } else if COST_TAGS.contains(&tag) {
            cost += 1;
        } else if RISK_TAGS.contains(&tag) {
            risk += 1;
        } else if DOCS_TAGS.contains(&tag) {
            docs += 1;
        } else {
            warnings.push(format!("\"{tag}\" is not an attention tag."));
        }
    }
    for (group, n) in [
        ("requirements", req),
        ("cost", cost),
        ("risk", risk),
        ("docs", docs),
    ] {
        if n != 1 {
            warnings.push(format!(
                "The \"## Attention\" section has {n} {group} tags; it needs exactly one."
            ));
        }
    }
}

fn missing_scales(cost_section: &str) -> Vec<&'static str> {
    let lower = cost_section.to_ascii_lowercase().replace('×', "x");
    ["now", "5x", "100x"]
        .into_iter()
        .filter(|marker| !contains_word_token(&lower, marker))
        .collect()
}

fn contains_word_token(haystack: &str, needle: &str) -> bool {
    let bytes = haystack.as_bytes();
    let mut start = 0;
    while let Some(pos) = haystack[start..].find(needle) {
        let abs = start + pos;
        let end = abs + needle.len();
        let before_ok = abs == 0 || !bytes[abs - 1].is_ascii_alphanumeric();
        let after_ok = end == bytes.len() || !bytes[end].is_ascii_alphanumeric();
        if before_ok && after_ok {
            return true;
        }
        start = abs + 1;
    }
    false
}

fn is_plan_file(path: &str) -> bool {
    let mut parts: Vec<&str> = path.split('/').collect();
    if parts.len() < 2 {
        return false;
    }
    let name = parts.pop().unwrap_or("").to_ascii_lowercase();
    if !name.ends_with(".md") || name == "readme.md" {
        return false;
    }
    if parts.contains(&"fixtures") {
        return false;
    }
    parts.contains(&"plans") || parts.contains(&"decisions")
}

fn is_ui_file(path: &str) -> bool {
    if path.is_empty() {
        return false;
    }
    let mut parts: Vec<&str> = path.split('/').collect();
    let name = parts.pop().unwrap_or("").to_ascii_lowercase();
    if name.ends_with(".md") || name.ends_with(".markdown") || name.ends_with(".mdx") {
        return false;
    }
    if parts
        .iter()
        .any(|p| matches!(*p, "tests" | "fixtures" | "evals" | "e2e" | ".github"))
    {
        return false;
    }
    let ext = name.rsplit_once('.').map_or("", |(_, e)| e);
    if parts.contains(&"docs") && matches!(ext, "png" | "jpg" | "jpeg" | "gif" | "svg" | "webp") {
        return false;
    }
    if UI_EXTS.contains(&ext) {
        return true;
    }
    parts.iter().any(|p| UI_DIRS.contains(p)) && UI_DIR_EXTS.contains(&ext)
}

#[cfg(test)]
mod tests {
    use super::*;

    const VALID_BODY: &str = "\
## Attention

- 🟢 requirements-unchanged
- 🟢 cost-unchanged
- 🟢 risk-unchanged
- 🟢 docs-unchanged

## What changed

Serve precomputed odds from D1.

## Why

Saves nightly simulation minutes.

## Cost changes

None.

## Risk changes

None.

## Details

Tested with cargo test.
";

    #[test]
    fn valid_description_has_no_warnings() {
        let res = check_description(VALID_BODY, &["bear_down/cli/src/odds.rs".into()]);
        assert!(res.warnings.is_empty(), "{:?}", res.warnings);
        assert!(res.title.starts_with("PR-001 ok:"));
        let payload = check_run_payload("abc123", &res);
        assert_eq!(payload["name"], CHECK_NAME);
        assert_eq!(payload["conclusion"], "success");
    }

    #[test]
    fn flags_missing_sections_and_word_limits() {
        let long_what = "word ".repeat(55);
        let body = format!(
            "## Attention\n\n- 🟢 requirements-unchanged\n\n## What changed\n\n{long_what}\n"
        );
        let res = check_description(&body, &[]);
        assert!(res.warnings.iter().any(|w| w.contains("cost tags")));
        assert!(res.warnings.iter().any(|w| w.contains("55 words")));
        assert!(res.warnings.iter().any(|w| w.contains("## Why")));
        assert!(res.warnings.iter().any(|w| w.contains("## Cost changes")));
    }

    #[test]
    fn plan_file_requires_cost_at_scale_markers() {
        let res = check_description(
            VALID_BODY,
            &["forge/docs/plans/2026-12-private-github.md".into()],
        );
        assert!(
            res.warnings.iter().any(|w| w.contains("Now, 5x and 100x")),
            "{:?}",
            res.warnings
        );
        let scaled = VALID_BODY.replace("None.\n\n## Risk", "Now $0, 5x $0, 100x $5.\n\n## Risk");
        let ok = check_description(
            &scaled,
            &["forge/docs/plans/2026-12-private-github.md".into()],
        );
        assert!(ok.warnings.is_empty(), "{:?}", ok.warnings);
    }

    #[test]
    fn ui_file_requires_screenshots_section() {
        let res = check_description(VALID_BODY, &["bear_down/web/src/app.rs".into()]);
        assert!(
            res.warnings.iter().any(|w| w.contains("## Screenshots")),
            "{:?}",
            res.warnings
        );
        let with_shots = format!("{VALID_BODY}\n## Screenshots\n\nNone. No visual change.\n");
        let ok = check_description(&with_shots, &["bear_down/web/src/app.rs".into()]);
        assert!(ok.warnings.is_empty(), "{:?}", ok.warnings);
    }

    #[test]
    fn parses_pr_webhook_events_and_skips_dependabot() {
        let pr = json!({
            "action": "edited",
            "pull_request": {
                "number": 42,
                "user": {"login": "jimhillr-agt-app[bot]"},
                "head": {"sha": "deadbeef"},
                "body": "hello"
            }
        });
        assert_eq!(
            parse_event("pull_request", &pr),
            Some(SummaryEvent {
                number: 42,
                head_sha: "deadbeef".into(),
                body: "hello".into(),
            })
        );
        let dep = json!({
            "action": "opened",
            "pull_request": {
                "number": 43,
                "user": {"login": "dependabot[bot]"},
                "head": {"sha": "deadbeef"},
                "body": "bumps"
            }
        });
        assert_eq!(parse_event("pull_request", &dep), None);
        assert_eq!(parse_event("push", &pr), None);
    }
}
