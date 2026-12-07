//! Per-task worker model recommendation (`worker_complex_model` vs `worker_simple_model`).

use serde::{Deserialize, Serialize};

use crate::profile::AgentProfile;

/// Whether a task needs frontier reasoning or can run on a lighter execution model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskComplexity {
    Complex,
    Simple,
}

/// Recommended worker model and explanation for a single issue.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelRecommendation {
    pub complexity: TaskComplexity,
    pub model: String,
    pub reason: String,
}

/// Minimal issue metadata needed to recommend a worker model.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskSummary {
    pub path: String,
    pub kind: String,
    pub priority: String,
    pub project: Option<String>,
    pub tags: Vec<String>,
    pub epic: Option<String>,
    pub body: String,
}

const HIGH_HAZARD_PROJECTS: &[&str] = &[
    "infra",
    "tofu_state",
    "secrets",
    "auth_sdk",
    "threat",
    "risk",
    "my_lang",
];

const HIGH_HAZARD_PREFIXES: &[&str] = &[
    "forge/gate/",
    "forge/merger/",
    "forge/commit/",
    "forge/reviewer/",
];

const COMPLEX_WORDS: &[&str] = &[
    "rust",
    "cargo",
    "crate",
    "wasm",
    "wasm32",
    "dioxus",
    "sycamore",
    "bevy",
    "llvm",
    "compiler",
    "parser",
    "worker",
    "wrangler",
    "opentofu",
    "tofu",
    "d1",
    "sqlite",
    "sql",
    "kv",
    "r2",
    "migration",
    "api",
    "endpoint",
    "route",
    "schema",
    "webhook",
    "security",
    "threat",
    "risk",
    "privacy",
    "auth",
    "auth0",
    "jwt",
    "pkce",
    "oauth",
    "csp",
    "secret",
    "credential",
    "token",
    "broker",
    "crypto",
    "post-quantum",
    "ml-kem",
    "ml-dsa",
    "cve",
    "architecture",
    "decision",
    "refactor",
    "multi-crate",
    "subcommand",
    "cli",
    "chores",
    "evals",
    "next-task",
    "playwright",
    "e2e",
    "workflow",
];

const COMPLEX_PHRASES: &[&str] = &[
    "durable object",
    "eval engine",
    "merge gate",
    ".github/workflows",
    "rate limit",
    "rate-limit",
];

const SIMPLE_PHRASES: &[&str] = &[
    "user guide",
    "user docs",
    "user-docs",
    "docs-only",
    "broken link",
    "issue file",
    "issue files",
    "write-user-guide",
    "project.toml",
    "royalty.toml",
    "break into smaller",
    "split into smaller",
];

const SIMPLE_WORDS: &[&str] = &[
    "readme",
    "contributing",
    "glossary",
    "runbook",
    "skill",
    "retro",
    "markdown",
    "typo",
    "wording",
    "copy",
    "badge",
    "links",
];

/// Recommend `worker_complex_model` or `worker_simple_model` from `profile`
/// based on the issue's project, path, epic, and body.
pub fn recommend_worker_model(task: &TaskSummary, profile: &AgentProfile) -> ModelRecommendation {
    if let Some(reason) = high_hazard_match(task) {
        return complex(profile, reason);
    }

    let combined = format!(
        "{}\n{}\n{}",
        task.path,
        task.epic.as_deref().unwrap_or_default(),
        task.body
    )
    .to_ascii_lowercase();

    let complex_hits = matched_signals(&combined, COMPLEX_WORDS, COMPLEX_PHRASES);
    if !complex_hits.is_empty() {
        return complex(
            profile,
            format!(
                "Rust/Wasm/Worker/security/architecture signals: {}",
                complex_hits.join(", ")
            ),
        );
    }

    let simple_hits = matched_signals(&combined, SIMPLE_WORDS, SIMPLE_PHRASES);
    if !simple_hits.is_empty() || matches!(task.project.as_deref(), Some("docs" | "athenaeum")) {
        return simple(
            profile,
            if simple_hits.is_empty() {
                "docs/reference project work with no Rust/Worker/security signals".to_string()
            } else {
                format!(
                    "localized docs/metadata signals: {}",
                    simple_hits.join(", ")
                )
            },
        );
    }

    if task.kind == "fix" {
        return complex(profile, "code/runtime fix without docs-only markers");
    }

    complex(
        profile,
        "defaulting unclassified implementation task to complex model",
    )
}

fn high_hazard_match(task: &TaskSummary) -> Option<String> {
    if let Some(project) = task.project.as_deref()
        && HIGH_HAZARD_PROJECTS.contains(&project)
    {
        return Some(format!("security/infra/compiler project `{project}`"));
    }
    if let Some(prefix) = HIGH_HAZARD_PREFIXES
        .iter()
        .find(|p| task.path.starts_with(*p))
    {
        return Some(format!("critical forge path `{prefix}`"));
    }
    None
}

fn complex(profile: &AgentProfile, reason: impl Into<String>) -> ModelRecommendation {
    ModelRecommendation {
        complexity: TaskComplexity::Complex,
        model: profile.models.worker_complex_model.clone(),
        reason: reason.into(),
    }
}

fn simple(profile: &AgentProfile, reason: impl Into<String>) -> ModelRecommendation {
    ModelRecommendation {
        complexity: TaskComplexity::Simple,
        model: profile.models.worker_simple_model.clone(),
        reason: reason.into(),
    }
}

fn matched_signals<'a>(text: &str, words: &[&'a str], phrases: &[&'a str]) -> Vec<&'a str> {
    let mut hits = Vec::new();
    for &phrase in phrases {
        if text.contains(phrase) {
            hits.push(phrase);
        }
    }
    for &word in words {
        if contains_word(text, word) {
            hits.push(word);
        }
    }
    hits.truncate(4);
    hits
}

fn contains_word(haystack: &str, word: &str) -> bool {
    let mut start = 0;
    while let Some(pos) = haystack[start..].find(word) {
        let abs = start + pos;
        let end = abs + word.len();
        let before_ok = haystack[..abs]
            .chars()
            .next_back()
            .is_none_or(|c| !c.is_ascii_alphanumeric() && c != '_');
        let after_ok = haystack[end..]
            .chars()
            .next()
            .is_none_or(|c| !c.is_ascii_alphanumeric() && c != '_');
        if before_ok && after_ok {
            return true;
        }
        start = abs + 1;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profile::parse_profile;

    fn anti() -> AgentProfile {
        parse_profile(
            Some("antigravity"),
            include_str!("../../agents/antigravity.toml"),
        )
        .unwrap_or_else(|e| panic!("antigravity profile must parse: {e}"))
    }

    fn claude() -> AgentProfile {
        parse_profile(Some("claude"), include_str!("../../agents/claude.toml"))
            .unwrap_or_else(|e| panic!("claude profile must parse: {e}"))
    }

    fn task(path: &str, kind: &str, project: Option<&str>, body: &str) -> TaskSummary {
        TaskSummary {
            path: path.to_string(),
            kind: kind.to_string(),
            priority: "priority".to_string(),
            project: project.map(str::to_string),
            tags: vec![],
            epic: None,
            body: body.to_string(),
        }
    }

    #[test]
    fn high_hazard_projects_select_complex_model() {
        let anti = anti();
        let claude = claude();
        let t = task(
            "infra/issues/setup-dns.md",
            "todo",
            Some("infra"),
            "Update record.",
        );
        assert_eq!(recommend_worker_model(&t, &anti).model, "pro");
        assert_eq!(recommend_worker_model(&t, &claude).model, "opus");

        let gate = task(
            "forge/gate/issues/fix.md",
            "todo",
            Some("forge"),
            "Small doc note.",
        );
        assert_eq!(
            recommend_worker_model(&gate, &anti).complexity,
            TaskComplexity::Complex
        );
    }

    #[test]
    fn rust_wasm_worker_and_security_keywords_select_complex_even_with_docs() {
        let anti = anti();
        let t = task(
            "pane/issues/api-edits.md",
            "todo",
            Some("pane"),
            "Add Worker endpoint in Rust and update README.",
        );
        let rec = recommend_worker_model(&t, &anti);
        assert_eq!(rec.complexity, TaskComplexity::Complex);
        assert_eq!(rec.model, "pro");
    }

    #[test]
    fn localized_docs_tasks_select_simple_model() {
        let anti = anti();
        let claude = claude();
        let guide = task(
            "cookbook/issues/write-user-guide.md",
            "todo",
            Some("cookbook"),
            "Write cookbook/docs/user/README.md with Getting started and How to sections.",
        );
        let rec_a = recommend_worker_model(&guide, &anti);
        assert_eq!(rec_a.complexity, TaskComplexity::Simple);
        assert_eq!(rec_a.model, "flash");

        let rec_c = recommend_worker_model(&guide, &claude);
        assert_eq!(rec_c.complexity, TaskComplexity::Simple);
        assert_eq!(rec_c.model, "sonnet");
    }

    #[test]
    fn word_boundary_prevents_false_rust_match_on_trust() {
        let anti = anti();
        let t = task(
            "standards/issues/glossary-copy.md",
            "todo",
            Some("standards"),
            "Clarify glossary wording on user trust in README.",
        );
        let rec = recommend_worker_model(&t, &anti);
        assert_eq!(rec.complexity, TaskComplexity::Simple);
        assert_eq!(rec.model, "flash");
    }

    #[test]
    fn unclassified_fix_defaults_to_complex() {
        let anti = anti();
        let t = task(
            "homer/issues/edge-case.md",
            "fix",
            Some("homer"),
            "Fix zero-price rounding.",
        );
        let rec = recommend_worker_model(&t, &anti);
        assert_eq!(rec.complexity, TaskComplexity::Complex);
        assert_eq!(rec.model, "pro");
    }
}
