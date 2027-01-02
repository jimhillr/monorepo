//! PR-004 (`human-review` label) inside the `forge/merger` Cloudflare Worker
//! (forge decision 0009, private GitHub Phase 1).
//!
//! Replaces `.github/workflows/pull-request-human-review.yml` (~9,160 billed
//! Actions minutes/month) with pure Rust evaluated on `pull_request` and
//! `pull_request_review` webhooks. Rules match `chores/src/gate.rs` and
//! `chores/src/badges.rs`:
//!
//! - A PR needs a human collaborator's approval when its diff changes a `must`
//!   requirement (`<project>/docs/requirements.md` or a file in
//!   `<project>/docs/requirements/`) or a cost file, its
//!   `## Attention` section declares `must-requirement-changed` or
//!   `cost-changed`, or it carries the `cost` label.
//! - A PR opened by a human collaborator never gets held.
//! - Otherwise the `human-review` label stays on until a human collaborator
//!   approves the head commit with no later human change request.
//! - Pure: [`crate::coord_glue`] fetches the PR, files, and reviews from
//!   GitHub and applies or removes the label.

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;
use serde_json::Value;

/// The label that holds a PR until a human collaborator approves its head.
pub const LABEL: &str = "human-review";

/// The label the Cost summary sets when anything the repo uses or costs moves.
pub const COST_LABEL: &str = "cost";

/// The automated reviewer account (never counts as a human review).
pub const REVIEWER: &str = "jimhillr-reviewer";

/// Our own App's bot login; ignore its own `human-review` label events so
/// applying or removing the label never re-triggers a webhook loop.
const GATE_BOT: &str = "jimhillr-gate[bot]";

/// A GitHub webhook event that should re-evaluate `human-review` on a PR.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Event {
    pub number: u64,
}

/// Returns `Some(Event)` when `event` and `payload` can change whether a PR
/// needs the `human-review` label.
#[must_use]
pub fn trigger(event: &str, payload: &Value) -> Option<Event> {
    let s = |p: &str| payload.pointer(p).and_then(Value::as_str).unwrap_or("");
    let action = s("/action");
    let relevant = match event {
        "pull_request" => match action {
            "opened" | "synchronize" | "reopened" | "edited" | "ready_for_review" => true,
            "labeled" | "unlabeled" => {
                !(s("/label/name") == LABEL && s("/sender/login").eq_ignore_ascii_case(GATE_BOT))
            }
            _ => false,
        },
        "pull_request_review" => matches!(action, "submitted" | "dismissed"),
        _ => false,
    };
    if !relevant {
        return None;
    }
    let number = payload
        .pointer("/pull_request/number")
        .and_then(Value::as_u64)?;
    (number > 0).then_some(Event { number })
}

/// Whether a GitHub login is a person (matches `chores/src/gate.rs::is_human`).
#[must_use]
pub fn is_human(login: &str) -> bool {
    let lower = login.to_ascii_lowercase();
    !lower.is_empty()
        && !lower.ends_with("-agt")
        && lower != REVIEWER
        && !lower.ends_with("[bot]")
        && !lower.starts_with("app/")
        && lower != "copilot"
}

/// Whether a repo role makes someone a collaborator (matches
/// `chores/src/gate.rs::is_collaborator`).
#[must_use]
pub fn is_collaborator(association: Option<&str>) -> bool {
    matches!(association, Some("OWNER" | "MEMBER" | "COLLABORATOR"))
}

/// Whether `path` is a cost file (matches `chores/src/badges.rs::is_cost_file`).
#[must_use]
pub fn is_cost_file(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    path.ends_with("/docs/cost.toml")
        || matches!(
            path,
            "standards/radar/limits.toml" | "standards/radar/radar.json"
        )
        || matches!(
            name,
            "detectors.toml" | "wrangler.toml" | "wrangler.json" | "wrangler.jsonc"
        )
}

/// Whether `path` is a project's requirements file (matches
/// `chores/src/badges.rs::is_requirements_file`).
#[must_use]
pub fn is_requirements_file(path: &str) -> bool {
    path.split_once("/docs/requirements")
        .is_some_and(|(project, rest)| {
            !project.is_empty()
                && !project.contains('/')
                && (rest == ".md" || rest.starts_with('/'))
        })
}

/// How many requirements files the gate reads, at two requests each.
const READ_FILES: usize = 5;

/// The requirements files to read among a change's `paths`, and those past
/// [`READ_FILES`], which count as a changed `must` unread: with one file per
/// requirement, a big change could hide one there.
#[must_use]
pub fn requirements_files(paths: &[String]) -> (Vec<&String>, Vec<&String>) {
    let mut read: Vec<&String> = paths.iter().filter(|p| is_requirements_file(p)).collect();
    let unread = read.split_off(read.len().min(READ_FILES));
    (read, unread)
}

/// A requirement ID, such as `COOK-001`.
fn is_id(text: &str) -> bool {
    text.contains('-')
        && text
            .chars()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '-')
}

/// The requirement a file in `docs/requirements/` holds (standards decision
/// 0054): `<ID>.md`, with its priority in the front matter. A file with no
/// priority that can be read counts as a `must`, so a broken one still
/// waits for a person. `None` for the folder's README.
fn own_requirement(path: &str, text: &str) -> Option<(String, (String, String))> {
    let (_, name) = path.split_once("/docs/requirements/")?;
    let id = name.strip_suffix(".md").filter(|id| is_id(id))?;
    let body = text.trim();
    if body.is_empty() {
        return None;
    }
    let priority = body
        .strip_prefix("---")
        .and_then(|rest| rest.split_once("\n---"))
        .and_then(|(front, _)| {
            front
                .lines()
                .find_map(|l| l.trim().strip_prefix("priority:"))
        })
        .map(|p| p.trim().trim_matches(['"', '\'']).to_lowercase())
        .filter(|p| matches!(p.as_str(), "should" | "could"))
        .unwrap_or_else(|| "must".to_string());
    Some((id.to_string(), (priority, body.to_string())))
}

fn requirements(path: &str, text: &str) -> BTreeMap<String, (String, String)> {
    if !path.ends_with("/docs/requirements.md") {
        return own_requirement(path, text).into_iter().collect();
    }
    let mut out = BTreeMap::new();
    let mut current: Option<(String, Vec<&str>)> = None;
    let finish = |cur: Option<(String, Vec<&str>)>, out: &mut BTreeMap<_, _>| {
        if let Some((id, lines)) = cur {
            let priority = lines
                .iter()
                .find_map(|l| l.trim().strip_prefix("- Priority:"))
                .map(|p| p.trim().to_lowercase())
                .unwrap_or_default();
            let body = lines.join("\n").trim().to_string();
            out.insert(id, (priority, body));
        }
    };
    for line in text.lines() {
        if line.starts_with("## ") || line.starts_with("# ") {
            finish(current.take(), &mut out);
            if let Some(rest) = line.strip_prefix("## ") {
                let id = rest.split(':').next().unwrap_or("").trim();
                if is_id(id) {
                    current = Some((id.to_string(), vec![line]));
                }
            }
        } else if let Some((_, lines)) = current.as_mut() {
            lines.push(line);
        }
    }
    finish(current.take(), &mut out);
    out
}

/// Requirement IDs that changed in `path` between `before` and `after` and have
/// priority `must` on either side (matches `chores/src/badges.rs`).
#[must_use]
pub fn changed_must_requirements(path: &str, before: &str, after: &str) -> Vec<String> {
    let (b, a) = (requirements(path, before), requirements(path, after));
    let mut must = Vec::new();
    let ids: BTreeSet<&String> = b.keys().chain(a.keys()).collect();
    for id in ids {
        let (old, new) = (b.get(id), a.get(id));
        if old == new {
            continue;
        }
        let is_must = [old, new]
            .iter()
            .any(|r| r.is_some_and(|(p, _)| p == "must"));
        if is_must {
            must.push(id.clone());
        }
    }
    must
}

fn attention_section(body: &str) -> Option<String> {
    let mut in_section = false;
    let mut lines = Vec::new();
    for line in body.lines() {
        let trimmed = line.trim();
        if let Some(heading) = trimmed.strip_prefix("## ") {
            if in_section {
                break;
            }
            if heading.trim().eq_ignore_ascii_case("Attention") {
                in_section = true;
            }
        } else if in_section {
            lines.push(line);
        }
    }
    in_section.then(|| lines.join("\n"))
}

fn bullet_tag(line: &str) -> Option<&str> {
    let rest = line.trim().strip_prefix("- ")?;
    rest.split_whitespace()
        .find(|w| w.chars().any(|c| c.is_ascii_alphanumeric()))
        .map(|w| w.trim_end_matches(':').trim_matches('`'))
}

/// Human-review tags declared in the PR body's `## Attention` section.
#[must_use]
pub fn body_human_tags(body: &str) -> Vec<&'static str> {
    let Some(section) = attention_section(body) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for line in section.lines() {
        let Some(raw) = bullet_tag(line) else {
            continue;
        };
        let tag = raw.strip_prefix("threat-").unwrap_or(raw);
        match tag {
            "must-requirement-changed" if !out.contains(&"must-requirement-changed") => {
                out.push("must-requirement-changed");
            }
            "cost-changed" if !out.contains(&"cost-changed") => {
                out.push("cost-changed");
            }
            _ => {}
        }
    }
    out
}

/// One review from `GET /repos/{repo}/pulls/{n}/reviews`, oldest first.
#[derive(Debug, Clone, Deserialize)]
pub struct Review {
    pub user: Option<User>,
    pub state: String,
    #[serde(default)]
    pub commit_id: Option<String>,
    #[serde(default)]
    pub author_association: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct User {
    pub login: String,
}

/// Where human collaborator reviews leave a PR's head commit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Humans {
    Approved,
    ChangesRequested,
    Waiting,
}

/// Evaluates human collaborator reviews on `head` (matches
/// `chores/src/gate.rs::humans`).
#[must_use]
pub fn humans(reviews: &[Review], head: &str) -> Humans {
    let mut last: Vec<(&str, &Review)> = Vec::new();
    for r in reviews {
        let Some(login) = r.user.as_ref().map(|u| u.login.as_str()) else {
            continue;
        };
        if !is_human(login)
            || !is_collaborator(r.author_association.as_deref())
            || !matches!(
                r.state.as_str(),
                "APPROVED" | "CHANGES_REQUESTED" | "DISMISSED"
            )
        {
            continue;
        }
        last.retain(|(l, _)| *l != login);
        last.push((login, r));
    }
    if last.iter().any(|(_, r)| r.state == "CHANGES_REQUESTED") {
        Humans::ChangesRequested
    } else if last
        .iter()
        .any(|(_, r)| r.state == "APPROVED" && r.commit_id.as_deref() == Some(head))
    {
        Humans::Approved
    } else {
        Humans::Waiting
    }
}

/// Reasons why a PR needs a human collaborator's approval (before checking reviews).
#[must_use]
pub fn reasons(
    must_reqs: &[String],
    cost_files: &[String],
    body: &str,
    labels: &[String],
) -> Vec<String> {
    let mut out = Vec::new();
    if !must_reqs.is_empty() {
        out.push(format!(
            "the diff is must-requirement-changed ({})",
            short_list(must_reqs, 5)
        ));
    }
    if !cost_files.is_empty() {
        out.push(format!(
            "the diff is cost-changed ({})",
            short_list(cost_files, 5)
        ));
    }
    for tag in body_human_tags(body) {
        let line = format!("the description says {tag}");
        if !out.contains(&line) {
            out.push(line);
        }
    }
    if labels.iter().any(|l| l == COST_LABEL) {
        out.push(format!(
            "labeled `{COST_LABEL}` by the Cost summary (something the repo uses or costs moved)"
        ));
    }
    out
}

fn short_list(items: &[String], max: usize) -> String {
    let shown: Vec<String> = items.iter().take(max).map(|i| format!("`{i}`")).collect();
    let more = items.len().saturating_sub(max);
    if more > 0 {
        format!("{} and {more} more", shown.join(", "))
    } else {
        shown.join(", ")
    }
}

/// Inputs for deciding whether `human-review` belongs on a PR.
pub struct Input<'a> {
    pub must_reqs: &'a [String],
    pub cost_files: &'a [String],
    pub body: &'a str,
    pub labels: &'a [String],
    pub author: &'a str,
    pub author_association: &'a str,
    pub head: &'a str,
    pub reviews: &'a [Review],
}

/// Verdict for one PR.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decision {
    pub needs_human: bool,
    pub pass: bool,
    /// True when the `human-review` label must be present on the PR.
    pub want_label: bool,
    pub line: String,
}

/// Decides whether `human-review` should be set or removed on a PR.
#[must_use]
pub fn decide(input: &Input<'_>) -> Decision {
    let why_list = reasons(input.must_reqs, input.cost_files, input.body, input.labels);
    let needs_human = !why_list.is_empty();
    let head: String = input.head.chars().take(7).collect();
    let why = why_list.join("; ");
    let (pass, line) = if !needs_human {
        (
            true,
            "pass: no red attention tag and no cost change".to_string(),
        )
    } else if is_human(input.author) && is_collaborator(Some(input.author_association)) {
        (true, format!("pass: {} opened it ({why})", input.author))
    } else {
        match humans(input.reviews, input.head) {
            Humans::Approved => (true, format!("pass: a human approved {head} ({why})")),
            Humans::ChangesRequested => (false, format!("hold: a human asked for changes ({why})")),
            Humans::Waiting => (
                false,
                format!("hold: needs a human's approval of {head} ({why})"),
            ),
        }
    };
    Decision {
        needs_human,
        pass,
        want_label: needs_human && !pass,
        line,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn rev(login: &str, assoc: &str, state: &str, commit: &str) -> Review {
        Review {
            user: Some(User {
                login: login.to_string(),
            }),
            state: state.to_string(),
            commit_id: Some(commit.to_string()),
            author_association: Some(assoc.to_string()),
        }
    }

    #[test]
    fn triggers_on_pr_and_review_events_but_skips_own_label_echo() {
        let pr = |action: &str| json!({"action": action, "pull_request": {"number": 42}});
        assert_eq!(
            trigger("pull_request", &pr("opened")),
            Some(Event { number: 42 })
        );
        assert_eq!(
            trigger("pull_request", &pr("synchronize")),
            Some(Event { number: 42 })
        );
        assert_eq!(
            trigger("pull_request", &pr("edited")),
            Some(Event { number: 42 })
        );
        assert_eq!(trigger("pull_request", &pr("closed")), None);
        assert_eq!(
            trigger(
                "pull_request_review",
                &json!({"action": "submitted", "pull_request": {"number": 7}})
            ),
            Some(Event { number: 7 })
        );
        // Gate bot's own human-review label does not self-trigger.
        let echo = json!({
            "action": "labeled",
            "label": {"name": "human-review"},
            "sender": {"login": "jimhillr-gate[bot]"},
            "pull_request": {"number": 42}
        });
        assert_eq!(trigger("pull_request", &echo), None);
        // Someone else removing human-review re-triggers so the label comes back.
        let manual = json!({
            "action": "unlabeled",
            "label": {"name": "human-review"},
            "sender": {"login": "jimhillr-agt"},
            "pull_request": {"number": 42}
        });
        assert_eq!(trigger("pull_request", &manual), Some(Event { number: 42 }));
    }

    #[test]
    fn detects_changed_must_requirements() {
        let before = "## REQ-001: First\n- Priority: must\nText\n\n## REQ-002: Second\n- Priority: should\nText\n";
        let after = "## REQ-001: First\n- Priority: must\nEdited\n\n## REQ-002: Second\n- Priority: should\nEdited\n";
        assert_eq!(
            changed_must_requirements("app/docs/requirements.md", before, after),
            vec!["REQ-001"]
        );
    }

    #[test]
    fn detects_a_changed_must_in_its_own_file() {
        let path = "app/docs/requirements/REQ-001.md";
        let file = |priority: &str| {
            format!("---\npriority: {priority}\nadded: 2026-12-01\n---\n\n# REQ-001: T\n")
        };
        let changed = |before: &str, after: &str| changed_must_requirements(path, before, after);
        let (must, should) = (file("must"), file("should"));
        for (before, after) in
            [("", &must), (&must, ""), (&must, &should), (&should, &must)] as [(&str, &str); 4]
        {
            assert_eq!(changed(before, after), ["REQ-001"]);
        }
        assert_eq!(changed("", "no front matter"), ["REQ-001"]);
        assert!(changed("", &should).is_empty());
        assert!(changed(&must, &must).is_empty());
        let readme = "app/docs/requirements/README.md";
        assert!(is_requirements_file(readme));
        assert!(changed_must_requirements(readme, "", "# App\n").is_empty());
    }

    #[test]
    fn requirements_files_past_the_limit_are_not_forgotten() {
        let mut paths: Vec<String> = (1..=7)
            .map(|n| format!("app/docs/requirements/REQ-00{n}.md"))
            .collect();
        paths.insert(0, "app/src/lib.rs".into());
        let (read, unread) = requirements_files(&paths);
        assert_eq!(read.len(), READ_FILES);
        assert_eq!(unread, [&paths[6], &paths[7]]);
        assert!(requirements_files(&paths[..3]).1.is_empty());
    }

    #[test]
    fn holds_agent_cost_pr_until_human_collaborator_approves_head() {
        let cost = vec!["forge/docs/cost.toml".to_string()];
        let d = decide(&Input {
            must_reqs: &[],
            cost_files: &cost,
            body: "",
            labels: &[],
            author: "jimhillr-agt-app[bot]",
            author_association: "NONE",
            head: "abcdef123456",
            reviews: &[rev(
                "jimhillr-reviewer",
                "COLLABORATOR",
                "APPROVED",
                "abcdef123456",
            )],
        });
        assert!(d.needs_human);
        assert!(!d.pass);
        assert!(d.want_label);

        let d_approved = decide(&Input {
            must_reqs: &[],
            cost_files: &cost,
            body: "",
            labels: &[],
            author: "jimhillr-agt-app[bot]",
            author_association: "NONE",
            head: "abcdef123456",
            reviews: &[rev("jimhillr", "OWNER", "APPROVED", "abcdef123456")],
        });
        assert!(d_approved.needs_human);
        assert!(d_approved.pass);
        assert!(!d_approved.want_label);
    }

    #[test]
    fn human_author_and_body_tags_behave_like_chores_gate() {
        let body = "## Attention\n- 🔴 must-requirement-changed: REQ-1\n- 🟢 cost-unchanged\n";
        let d_agent = decide(&Input {
            must_reqs: &[],
            cost_files: &[],
            body,
            labels: &[],
            author: "claude-agt",
            author_association: "COLLABORATOR",
            head: "1111111",
            reviews: &[],
        });
        assert!(d_agent.want_label);

        let d_human = decide(&Input {
            must_reqs: &[],
            cost_files: &[],
            body,
            labels: &[],
            author: "jimhillr",
            author_association: "OWNER",
            head: "1111111",
            reviews: &[],
        });
        assert!(d_human.needs_human);
        assert!(d_human.pass);
        assert!(!d_human.want_label);
    }

    #[test]
    fn cost_label_alone_holds_pr() {
        let labels = vec!["cost".to_string()];
        let d = decide(&Input {
            must_reqs: &[],
            cost_files: &[],
            body: "",
            labels: &labels,
            author: "jimhillr-agt",
            author_association: "COLLABORATOR",
            head: "aaaaaaa",
            reviews: &[],
        });
        assert!(d.want_label);
    }
}
