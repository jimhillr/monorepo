//! Pure auto-review policy evaluator implementing forge decision 0008
//! (`forge/docs/decisions/0008-reviewer-runner-and-private-github.md`, Jim's
//! 2026-12-02 approved scope for GitHub App 3 `jimhillr-reviewer-app`).
//!
//! Runs natively under `cargo test` with zero network dependencies.

use std::collections::{BTreeMap, BTreeSet};

use ci_gate::policy::{Policy, project_of};
use serde_json::Value;

use crate::checks::{CI_RESULT_CHECK, checks_green};
use ci_gate::dependabot::check_bumps;
use ci_gate::generated::{GeneratedPr, check, check_commits, check_signatures, generator_for};

/// Rules version written into every approval review body.
pub const RULES_VERSION: &str = "v5-decision-0010";

/// Size caps for Agent PRs (the old `auto-review.sh` limits, kept).
pub const MAX_AGENT_FILES: usize = 100;
pub const MAX_AGENT_LINES: u64 = 1500;

/// Labels that always block automatic approval.
const BLOCKING_LABELS: &[&str] = &[
    "needs-human",
    "human-review",
    "cost",
    "credential-change",
    "security",
];

/// Reviewer logins representing this App (checked for idempotency).
const SELF_REVIEWERS: &[&str] = &[
    "jimhillr-reviewer-app[bot]",
    "jimhillr-reviewer[bot]",
    "jimhillr-reviewer",
];

/// Dependency files Dependabot is allowed to modify under auto-review.
const DEPENDABOT_ALLOWED_FILES: &[&str] = &[
    "Cargo.toml",
    "Cargo.lock",
    "package.json",
    "package-lock.json",
    "requirements.txt",
    "pyproject.toml",
];

/// Normalized pull request metadata passed to [`evaluate`].
#[derive(Debug, Clone)]
pub struct PullRequestInput {
    pub number: u64,
    pub state: String,
    pub draft: bool,
    pub base_ref: String,
    pub head_sha: String,
    pub head_ref: String,
    /// The head branch is in this repository, not a fork.
    pub same_repo: bool,
    pub author: String,
    pub title: String,
    pub body: String,
    pub mergeable: Option<bool>,
    pub mergeable_state: Option<String>,
    pub labels: Vec<String>,
    pub additions: u64,
    pub deletions: u64,
}

impl PullRequestInput {
    /// Extracts [`PullRequestInput`] from a GitHub `GET /pulls/{number}` JSON payload.
    ///
    /// # Errors
    ///
    /// Returns an error if required fields (`number`, `head.sha`, `base.ref`,
    /// `user.login`) are missing.
    pub fn from_github_json(v: &Value) -> Result<Self, String> {
        let req_str = |ptr: &str, name: &str| -> Result<String, String> {
            v.pointer(ptr)
                .and_then(Value::as_str)
                .map(str::to_string)
                .ok_or_else(|| format!("PR JSON missing {name}"))
        };
        let opt_str = |key: &str| v.get(key).and_then(Value::as_str).unwrap_or("").to_string();
        let number = v
            .get("number")
            .and_then(Value::as_u64)
            .ok_or_else(|| "PR JSON missing number".to_string())?;
        let labels = v
            .get("labels")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(|l| l.get("name").and_then(Value::as_str).map(str::to_string))
                    .collect()
            })
            .unwrap_or_default();
        Ok(Self {
            number,
            state: opt_str("state"),
            draft: v.get("draft").and_then(Value::as_bool).unwrap_or(true),
            base_ref: req_str("/base/ref", "base.ref")?,
            head_sha: req_str("/head/sha", "head.sha")?,
            head_ref: v
                .pointer("/head/ref")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            same_repo: ci_gate::github::same_repo(v),
            author: req_str("/user/login", "user.login")?,
            title: opt_str("title"),
            body: opt_str("body"),
            mergeable: v.get("mergeable").and_then(Value::as_bool),
            mergeable_state: v
                .get("mergeable_state")
                .and_then(Value::as_str)
                .map(str::to_string),
            labels,
            additions: v.get("additions").and_then(Value::as_u64).unwrap_or(0),
            deletions: v.get("deletions").and_then(Value::as_u64).unwrap_or(0),
        })
    }
}

/// All inputs required to evaluate one pull request.
pub struct ReviewContext<'a> {
    pub pr: &'a PullRequestInput,
    pub files: &'a [String],
    pub check_runs: &'a Value,
    pub combined_status: &'a Value,
    pub reviews: &'a [Value],
    /// The PR's commits (`pulls/{n}/commits`). Fetched only for a generated
    /// change; empty otherwise.
    pub commits: &'a [Value],
}

/// Result of evaluating a pull request against the auto-review policy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    /// Post an `APPROVE` review on `head_sha` with `body`.
    Approve { rule: &'static str, body: String },
    /// Do not approve; human review (or waiting for CI) is required.
    Skip(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AuthorKind {
    Agent,
    Dependabot,
    Generated,
}

fn classify_author(policy: &Policy, login: &str) -> Option<AuthorKind> {
    match login.to_ascii_lowercase().as_str() {
        "jimhillr-agt" | "jimhillr-agt-app[bot]" => Some(AuthorKind::Agent),
        "dependabot[bot]" => Some(AuthorKind::Dependabot),
        _ => generator_for(policy, login).map(|_| AuthorKind::Generated),
    }
}

/// Whether `login` is a generator declared in `standards/reviewers.toml`, so
/// the glue knows to fetch the PR's commits (forge decision 0010).
#[must_use]
pub fn is_generator(policy: &Policy, login: &str) -> bool {
    generator_for(policy, login).is_some()
}

/// Whether a sweep should spend calls on a PR from the open-PR list: not a
/// draft, an author auto-review covers, and no blocking label. The list
/// already carries these, so a sweep's call budget goes to PRs that could
/// be approved instead of the newest ones in the repo.
#[must_use]
pub fn worth_a_sweep(policy: &Policy, listed: &Value) -> bool {
    if listed.get("draft").and_then(Value::as_bool) == Some(true) {
        return false;
    }
    let author = listed
        .pointer("/user/login")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if classify_author(policy, author).is_none() {
        return false;
    }
    let labels = listed.get("labels").and_then(Value::as_array);
    !labels.into_iter().flatten().any(|l| {
        l.get("name")
            .and_then(Value::as_str)
            .is_some_and(|n| BLOCKING_LABELS.contains(&n.to_ascii_lowercase().as_str()))
    })
}

/// Evaluates a pull request against Jim's 2026-12-02 approved scope (forge
/// decision 0008) using `standards/reviewers.toml` parsed via [`Policy`].
#[must_use]
pub fn evaluate(policy: &Policy, ctx: &ReviewContext<'_>) -> Decision {
    if let Err(reason) = check_common_pr_state(ctx.pr, ctx.files, ctx.reviews) {
        return Decision::Skip(reason);
    }

    let Some(kind) = classify_author(policy, &ctx.pr.author) else {
        return Decision::Skip(format!(
            "author '{}' is not eligible for auto-review",
            ctx.pr.author
        ));
    };

    if let Err(reason) = check_policy_domains(policy, ctx.files) {
        return Decision::Skip(reason);
    }

    match kind {
        AuthorKind::Agent => evaluate_agent(policy, ctx),
        AuthorKind::Dependabot => evaluate_dependabot(policy, ctx),
        AuthorKind::Generated => evaluate_generated(policy, ctx),
    }
}

fn check_common_pr_state(
    pr: &PullRequestInput,
    files: &[String],
    reviews: &[Value],
) -> Result<(), String> {
    if !pr.state.eq_ignore_ascii_case("open") {
        return Err(format!("PR state is '{}', not open", pr.state));
    }
    if pr.draft {
        return Err("PR is a draft".into());
    }
    if pr.base_ref != "main" {
        return Err(format!("base branch is '{}', not main", pr.base_ref));
    }
    if pr.head_sha.is_empty() {
        return Err("head_sha is empty".into());
    }
    if pr.mergeable == Some(false) || pr.mergeable_state.as_deref() == Some("dirty") {
        return Err("PR has merge conflicts".into());
    }
    for label in &pr.labels {
        let lower = label.to_ascii_lowercase();
        if BLOCKING_LABELS.contains(&lower.as_str()) {
            return Err(format!("blocking label '{label}' is present"));
        }
    }
    check_reviews(reviews, &pr.head_sha)?;
    if files.is_empty() {
        return Err("PR lists no changed files".into());
    }
    Ok(())
}

fn check_reviews(reviews: &[Value], head_sha: &str) -> Result<(), String> {
    let mut latest: BTreeMap<String, (&str, u64, usize, &str, &str)> = BTreeMap::new();
    for (idx, review) in reviews.iter().enumerate() {
        let state = review.get("state").and_then(Value::as_str).unwrap_or("");
        if !matches!(state, "APPROVED" | "CHANGES_REQUESTED" | "DISMISSED") {
            continue;
        }
        let Some(login) = review.pointer("/user/login").and_then(Value::as_str) else {
            continue;
        };
        let submitted_at = review
            .get("submitted_at")
            .and_then(Value::as_str)
            .unwrap_or("");
        let id = review.get("id").and_then(Value::as_u64).unwrap_or(0);
        let commit_id = review
            .get("commit_id")
            .and_then(Value::as_str)
            .unwrap_or("");
        let key = login.to_ascii_lowercase();
        let entry = (submitted_at, id, idx, state, commit_id);
        match latest.get_mut(&key) {
            Some(existing)
                if (existing.0, existing.1, existing.2) < (entry.0, entry.1, entry.2) =>
            {
                *existing = entry;
            }
            Some(_) => {}
            None => {
                latest.insert(key, entry);
            }
        }
    }

    for (login, (_, _, _, state, commit_id)) in &latest {
        if *state == "CHANGES_REQUESTED" {
            return Err(format!("changes requested by '{login}'"));
        }
        if *state == "APPROVED"
            && *commit_id == head_sha
            && SELF_REVIEWERS.contains(&login.as_str())
        {
            let short = &head_sha[..head_sha.len().min(7)];
            return Err(format!("already approved at {short}"));
        }
    }
    Ok(())
}

/// Whether this App's own latest review on the PR already approves `head_sha`.
/// The glue checks again just before posting, because two webhooks for the
/// same commit (a `check_run` and its `check_suite`) can both pass
/// [`evaluate`] before either approval exists.
#[must_use]
pub fn already_approved(reviews: &[Value], head_sha: &str) -> bool {
    check_reviews(reviews, head_sha).is_err_and(|e| e.starts_with("already approved"))
}

/// Ensures `standards/reviewers.toml` recognizes every top-level folder and
/// that the change touches ONLY the `change` domain (never `requirements`,
/// `cost`, `risk`, `quality`, `credential`, `minting`, or `docs`-only).
fn check_policy_domains(policy: &Policy, files: &[String]) -> Result<(), String> {
    let cells = policy.cells(files).map_err(|e| e.0)?;
    for (domain, project) in &cells {
        if domain != "change" {
            let target = project.as_deref().unwrap_or("root");
            return Err(format!("touches protected domain '{domain}' ({target})"));
        }
    }
    Ok(())
}

fn evaluate_agent(policy: &Policy, ctx: &ReviewContext<'_>) -> Decision {
    let pr = ctx.pr;
    if ctx.files.len() > MAX_AGENT_FILES {
        return Decision::Skip(format!(
            "{} changed files exceeds cap of {MAX_AGENT_FILES}",
            ctx.files.len()
        ));
    }
    let changed_lines = pr.additions.saturating_add(pr.deletions);
    if changed_lines > MAX_AGENT_LINES {
        return Decision::Skip(format!(
            "{changed_lines} changed lines exceeds cap of {MAX_AGENT_LINES}"
        ));
    }

    for path in ctx.files {
        match policy.plane_of(project_of(path)) {
            Ok("product") => {}
            Ok(other) => {
                return Decision::Skip(format!(
                    "agent PR touches non-product plane '{other}' ({path})"
                ));
            }
            Err(e) => return Decision::Skip(e.0),
        }
        if is_protected_path(path) {
            return Decision::Skip(format!("touches protected path '{path}'"));
        }
    }

    if let Err(reason) = check_agent_attention(&pr.body) {
        return Decision::Skip(reason);
    }

    // Not the `PR summary` check: it only warns and always passes, and
    // `check_agent_attention` above already reads the tags.
    if let Err(reason) = checks_green(ctx.check_runs, ctx.combined_status, &[CI_RESULT_CHECK]) {
        return Decision::Skip(reason);
    }

    let short = &pr.head_sha[..pr.head_sha.len().min(7)];
    let body = format!(
        "Approved by `jimhillr-reviewer-app` (rule: `product-plane-agent`, {RULES_VERSION}): \
         all checks green on `{short}`, product plane only, green Attention tags, \
         no protected domain/path, {} files (+{}/-{}). Post-merge review on pane's Acknowledge page.",
        ctx.files.len(),
        pr.additions,
        pr.deletions
    );
    Decision::Approve {
        rule: "product-plane-agent",
        body,
    }
}

fn evaluate_dependabot(policy: &Policy, ctx: &ReviewContext<'_>) -> Decision {
    let pr = ctx.pr;
    let mut planes = BTreeSet::new();
    for path in ctx.files {
        match policy.plane_of(project_of(path)) {
            Ok(plane @ ("product" | "shared" | "dev")) => {
                planes.insert(plane);
            }
            Ok(other) => return Decision::Skip(format!("unknown plane '{other}' for '{path}'")),
            Err(e) => return Decision::Skip(e.0),
        }
        if is_protected_path(path) {
            return Decision::Skip(format!("touches protected path '{path}'"));
        }
        let base = path.rsplit('/').next().unwrap_or(path);
        if !DEPENDABOT_ALLOWED_FILES.contains(&base) {
            return Decision::Skip(format!(
                "Dependabot PR modifies non-dependency file '{path}'"
            ));
        }
    }

    let bump_count = match check_bumps(&pr.title, &pr.body, ctx.files) {
        Ok(n) => n,
        Err(reason) => return Decision::Skip(reason),
    };

    if let Err(reason) = checks_green(ctx.check_runs, ctx.combined_status, &[CI_RESULT_CHECK]) {
        return Decision::Skip(reason);
    }

    let short = &pr.head_sha[..pr.head_sha.len().min(7)];
    let plane_list: Vec<&str> = planes.into_iter().collect();
    let body = format!(
        "Approved by `jimhillr-reviewer-app` (rule: `dependabot-patch-minor`, {RULES_VERSION}): \
         all checks green on `{short}`, {} patch/minor bump(s) in [{}], no protected domain/path \
         or pinned dependency. Post-merge review on pane's Acknowledge page.",
        bump_count,
        plane_list.join(", ")
    );
    Decision::Approve {
        rule: "dependabot-patch-minor",
        body,
    }
}

/// A generated change (forge decision 0010): the shared
/// [`ci_gate::generated::check`] the gate also runs, every commit by the
/// generator itself and signed with a secrets-issued certificate (refused
/// until the verifier lands), then green CI. No `## Attention`: the
/// generator writes a fixed description and the diff is data only.
fn evaluate_generated(policy: &Policy, ctx: &ReviewContext<'_>) -> Decision {
    let pr = ctx.pr;
    let Some((name, generator)) = generator_for(policy, &pr.author) else {
        return Decision::Skip(format!("'{}' is not a declared generator", pr.author));
    };
    let input = GeneratedPr {
        author: &pr.author,
        head_ref: &pr.head_ref,
        same_repo: pr.same_repo,
        body: &pr.body,
        additions: pr.additions,
        deletions: pr.deletions,
    };
    if let Err(e) = check(policy, name, generator, &input, ctx.files) {
        return Decision::Skip(e.0);
    }
    if let Err(e) = check_commits(generator, ctx.commits) {
        return Decision::Skip(e.0);
    }
    if let Err(e) = check_signatures(name, ctx.commits) {
        return Decision::Skip(e.0);
    }
    if let Err(reason) = checks_green(ctx.check_runs, ctx.combined_status, &[CI_RESULT_CHECK]) {
        return Decision::Skip(reason);
    }
    let short = &pr.head_sha[..pr.head_sha.len().min(7)];
    let body = format!(
        "Approved by `jimhillr-reviewer-app` (rule: `generated-data`, {RULES_VERSION}): \
         all checks green on `{short}`, generated by `{name}` ({}), {} data file(s) inside \
         its declared paths (+{}/-{}). Post-merge review on pane's Acknowledge page.",
        generator.github,
        ctx.files.len(),
        pr.additions,
        pr.deletions
    );
    Decision::Approve {
        rule: "generated-data",
        body,
    }
}

/// Defense-in-depth protected path check (the old `auto-review.sh` list, kept).
fn is_protected_path(path: &str) -> bool {
    let base = path.rsplit('/').next().unwrap_or(path);
    path.starts_with(".github/")
        || path.starts_with(".agents/")
        || path.starts_with(".claude/")
        || path.starts_with("infra/")
        || path.starts_with("tofu_state/")
        || path.starts_with("risk/")
        || path.starts_with("auth_sdk/")
        || path.starts_with("standards/")
        || path.starts_with(".gitleaks")
        || path.contains("/docs/risks/")
        || path.contains("/docs/requirements/")
        || matches!(
            path,
            "AGENTS.md"
                | "CLAUDE.md"
                | "SECURITY.md"
                | "lefthook.yml"
                | "mise.toml"
                // Jim's work priorities (genai decision 0002): only a human lands them.
                | "genai/priorities.toml"
        )
        || matches!(
            base,
            "evals.toml"
                | "royalty.toml"
                | "secrets.toml"
                | "wrangler.toml"
                | "wrangler.json"
                | "wrangler.jsonc"
                | "_headers"
                | "threat.toml"
                | "requirements.md"
                | "cost.toml"
                | "quality.toml"
        )
        || base.starts_with(".env")
}

/// Verifies that an Agent PR body has a `## Attention` section containing all
/// four closed tag groups, every tag green (no red/yellow/orange/blue tags).
fn check_agent_attention(body: &str) -> Result<(), String> {
    let mut in_attention = false;
    let mut seen_heading = false;
    let mut tags: Vec<String> = Vec::new();

    for raw_line in body.lines() {
        let trimmed = raw_line.trim_end_matches('\r').trim();
        if trimmed.starts_with('#') {
            let heading = trimmed.trim_start_matches('#').trim();
            in_attention = heading.eq_ignore_ascii_case("attention");
            if in_attention {
                seen_heading = true;
            }
            continue;
        }
        if in_attention
            && let Some(rest) = trimmed.strip_prefix("- ")
            && let Some(tag) = rest
                .split_whitespace()
                .find(|w| w.chars().any(|c| c.is_ascii_alphanumeric()))
                .map(|w| w.trim_end_matches(':').trim_matches('`'))
        {
            tags.push(tag.to_string());
        }
    }

    if !seen_heading {
        return Err("missing '## Attention' section in PR description".into());
    }
    validate_green_tags(&tags)
}

fn validate_green_tags(tags: &[String]) -> Result<(), String> {
    let (mut has_req, mut has_cost, mut has_risk, mut has_docs) = (false, false, false, false);
    for tag in tags {
        match tag.as_str() {
            "requirements-unchanged" => has_req = true,
            "cost-unchanged" => has_cost = true,
            // `threat-risk-*` are the names before 2026-12-12.
            "risk-unchanged" | "threat-risk-unchanged" => has_risk = true,
            "docs-unchanged" | "docs-changed" => has_docs = true,
            "must-requirement-changed"
            | "requirement-changed"
            | "cost-changed"
            | "risk-changed"
            | "threat-risk-changed"
            | "docs-only" => {
                return Err(format!("attention tag '{tag}' requires human review"));
            }
            other => return Err(format!("unknown attention tag '{other}'")),
        }
    }
    if !(has_req && has_cost && has_risk && has_docs) {
        return Err(
            "incomplete '## Attention' section (must include all 4 green tag groups)".into(),
        );
    }
    Ok(())
}
