//! `chores badges`: the Attention section at the top of a PR description
//! (Jim, 2026-11-27), telling a reviewer how closely to look:
//!
//! - **Requirements**: a project's `docs/requirements.md`, or a file in its
//!   `docs/requirements/`, changed. Red when
//!   a `must` requirement is added, removed or edited (or one stops or
//!   starts being a `must`), amber for `should` and `could` ones.
//! - **Cost**: a file that sets what the repo uses or costs changed (the
//!   cost files of the PR cost summary).
//! - **Threat/risk**: a file that sets what is exposed or trusted changed:
//!   the security files of the PR security summary (threat models,
//!   `_headers`, `wrangler` configs, workflows, gitleaks, cargo-deny and
//!   zizmor configs) plus sign-in, secrets and credential code and docs.
//! - **Docs**: whether the PR changes only docs (Jim, 2026-11-28: "i want
//!   the attention section to state if it is only docs being updated which
//!   includes plans"). Docs are Markdown anywhere (plans, decisions, retros,
//!   user guides, READMEs, issue files, skills) and images in a `docs/`
//!   folder. A docs-only PR is the `docs-reviewer`'s (decision 0019).
//!
//! Whether a risk change *weakens* security is the Security summary job's
//! call (`threat summary`, `needs-human`); this line only says where to
//! look. The rules are under "Attention tags" in
//! `standards/docs/pull-requests.md`.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail};
use serde::Serialize;

/// The heading of the Attention section, the first section of every PR
/// description (Jim, 2026-11-27).
pub const HEADING: &str = "## Attention";

/// The attention tags: a closed set, so the PR-001 check can reject any
/// other. Each Attention section has exactly one requirements tag, one cost
/// tag, one risk tag and one docs tag. Keep in step with `standards/scripts/pr-summary-check.sh`
/// and "Attention tags" in `standards/docs/pull-requests.md`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Tag {
    /// A `must` requirement was added, removed or edited.
    MustRequirementChanged,
    /// A `should` or `could` requirement, or text outside any, changed.
    RequirementChanged,
    /// No requirements file changed.
    RequirementsUnchanged,
    /// A cost file changed.
    CostChanged,
    /// No cost file changed.
    CostUnchanged,
    /// A risk file (threat model, risk docs) changed.
    RiskChanged,
    /// No risk file changed.
    RiskUnchanged,
    /// Every changed file is docs.
    DocsOnly,
    /// Docs changed alongside other files.
    DocsChanged,
    /// No docs changed.
    DocsUnchanged,
}

/// Which question a tag answers; a section has one tag per group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Group {
    Requirements,
    Cost,
    Risk,
    Docs,
}

impl Tag {
    pub const ALL: [Tag; 10] = [
        Tag::MustRequirementChanged,
        Tag::RequirementChanged,
        Tag::RequirementsUnchanged,
        Tag::CostChanged,
        Tag::CostUnchanged,
        Tag::RiskChanged,
        Tag::RiskUnchanged,
        Tag::DocsOnly,
        Tag::DocsChanged,
        Tag::DocsUnchanged,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Tag::MustRequirementChanged => "must-requirement-changed",
            Tag::RequirementChanged => "requirement-changed",
            Tag::RequirementsUnchanged => "requirements-unchanged",
            Tag::CostChanged => "cost-changed",
            Tag::CostUnchanged => "cost-unchanged",
            Tag::RiskChanged => "risk-changed",
            Tag::RiskUnchanged => "risk-unchanged",
            Tag::DocsOnly => "docs-only",
            Tag::DocsChanged => "docs-changed",
            Tag::DocsUnchanged => "docs-unchanged",
        }
    }

    pub fn emoji(self) -> &'static str {
        match self {
            Tag::MustRequirementChanged => "🔴",
            Tag::RequirementChanged => "🟡",
            Tag::CostChanged | Tag::RiskChanged => "🟠",
            Tag::DocsOnly => "🔵",
            Tag::RequirementsUnchanged
            | Tag::CostUnchanged
            | Tag::RiskUnchanged
            | Tag::DocsChanged
            | Tag::DocsUnchanged => "🟢",
        }
    }

    pub fn group(self) -> Group {
        match self {
            Tag::MustRequirementChanged | Tag::RequirementChanged | Tag::RequirementsUnchanged => {
                Group::Requirements
            }
            Tag::CostChanged | Tag::CostUnchanged => Group::Cost,
            Tag::RiskChanged | Tag::RiskUnchanged => Group::Risk,
            Tag::DocsOnly | Tag::DocsChanged | Tag::DocsUnchanged => Group::Docs,
        }
    }

    /// The tag a name means. The old `threat-risk-*` names (renamed
    /// 2026-12-12; Jim: "we can drop threat anywhere") still parse, so PRs
    /// opened before the rename keep passing.
    pub fn parse(s: &str) -> Option<Tag> {
        let s = s.strip_prefix("threat-").unwrap_or(s);
        Tag::ALL.into_iter().find(|t| t.as_str() == s)
    }
}

/// The tag name on one bullet of an Attention section
/// (`- 🔴 must-requirement-changed: ...`): the first word after the dash
/// that isn't an emoji, without a trailing colon or backticks.
pub fn bullet_tag(line: &str) -> Option<&str> {
    let rest = line.trim().strip_prefix("- ")?;
    rest.split_whitespace()
        .find(|w| w.chars().any(|c| c.is_ascii_alphanumeric()))
        .map(|w| w.trim_end_matches(':').trim_matches('`'))
}

/// What the badges say.
#[derive(Debug, Default, Clone, Serialize, PartialEq, Eq)]
pub struct Attention {
    /// IDs of changed `must` requirements, with the file.
    pub must: Vec<String>,
    /// IDs of other changed requirements.
    pub other: Vec<String>,
    /// Changed files that affect a threat or risk.
    pub risk: Vec<String>,
    /// Changed files that set what the repo uses or costs.
    #[serde(default)]
    pub cost: Vec<String>,
    /// Changed docs files.
    #[serde(default)]
    pub docs: Vec<String>,
    /// How many changed files are not docs.
    #[serde(default)]
    pub non_docs: usize,
    /// Plans and decision records the PR adds or edits (not ones it only
    /// deletes). Their PR's Cost changes section gives the plan's cost now,
    /// at 5x and at 100x the projects (Jim, 2026-11-28; PR-001).
    #[serde(default)]
    pub plans: Vec<String>,
    /// Files that change what users see ([`crate::screenshots::ui`]).
    /// Their PR has a Screenshots section (Jim, 2026-12-09; PR-001).
    #[serde(default)]
    pub ui: Vec<String>,
}

/// Files whose change affects a threat or risk. Keep the first group in
/// step with `is_security_file` in `risk/model/src/summary.rs`.
pub fn is_risk_file(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    let security_file = is_threat_file(path)
        || (path.starts_with(".github/workflows/")
            && (name.ends_with(".yml") || name.ends_with(".yaml")))
        || path == ".github/zizmor.yml"
        || matches!(
            name,
            "_headers"
                | "wrangler.toml"
                | "wrangler.json"
                | "wrangler.jsonc"
                | ".gitleaksignore"
                | ".gitleaks.toml"
                | "deny.toml"
        );
    // Sign-in, secrets, credentials and the rules about them.
    let auth_or_secrets = path.starts_with("auth_sdk/src/")
        || path.starts_with("infra/scripts/")
        || path.starts_with("infra/src/")
        || matches!(
            path,
            "standards/settings.toml"
                | "standards/docs/security.md"
                | "standards/docs/secret-rotation.md"
                | "standards/scripts/secrets-check.sh"
                | "standards/scripts/security-check.sh"
                | "SECURITY.md"
                | ".github/CODEOWNERS"
        );
    security_file || auth_or_secrets
}

/// Files whose change can move money or free-tier usage: the cost files of
/// the PR cost summary (`cost summary` in `standards/docs/cost.md`). That
/// job also reads workflow schedules and dependency lines; this tag only
/// says where to look, and the job's `cost` label stays the authority.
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

/// Docs: Markdown anywhere (plans, decisions, retros, user guides, READMEs,
/// issue files, skills, review decks) and images in a `docs/` folder. A
/// file's other tags still apply, so a changed `docs/requirements.md` or
/// `standards/docs/security.md` is docs and also flags its own group.
pub fn is_docs_file(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path).to_ascii_lowercase();
    let ext = name.rsplit_once('.').map_or("", |(_, e)| e);
    let in_docs = path.starts_with("docs/") || path.contains("/docs/");
    matches!(ext, "md" | "markdown" | "mdx")
        || (in_docs && matches!(ext, "png" | "jpg" | "jpeg" | "gif" | "svg" | "webp"))
}

/// A project's risk model: `docs/threat.toml`, or a TOML file in
/// `docs/risks/`. Keep in step with `is_model_file` in
/// `risk/model/src/entries.rs`.
fn is_threat_file(path: &str) -> bool {
    let Some((project, rest)) = path.split_once('/') else {
        return false;
    };
    let entry = rest
        .strip_prefix("docs/risks/")
        .is_some_and(|name| name.ends_with(".toml"));
    !project.is_empty() && (rest == "docs/threat.toml" || entry)
}

/// A plan or decision record: Markdown in a `plans/` or `decisions/`
/// folder (`standards/docs/plans/`, `<project>/docs/decisions/`), other than
/// the folder's README and test fixtures. A PR that adds or edits one is a
/// planning PR, so its Cost changes section needs the three scaled
/// estimates (Jim, 2026-11-28). Keep in step with `is_plan_file` in
/// `standards/scripts/pr-summary-check.sh`.
pub fn is_plan_file(path: &str) -> bool {
    let Some((dir, name)) = path.rsplit_once('/') else {
        return false;
    };
    let name = name.to_ascii_lowercase();
    let dirs: Vec<&str> = dir.split('/').collect();
    std::path::Path::new(&name)
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("md"))
        && name != "readme.md"
        && dirs.iter().any(|d| matches!(*d, "plans" | "decisions"))
        && !dirs.contains(&"fixtures")
}

/// A project's requirements file: `<project>/docs/requirements.md`, or any
/// file in `<project>/docs/requirements/`, its README included.
pub fn is_requirements_file(path: &str) -> bool {
    path.split_once("/docs/requirements")
        .is_some_and(|(project, rest)| {
            !project.is_empty()
                && !project.contains('/')
                && (rest == ".md" || rest.starts_with('/'))
        })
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

/// Requirements by ID: (priority, its full text).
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

/// The requirement IDs that changed between two versions of `path`, split
/// into (must, other). A requirement counts as `must` when it is a `must`
/// on either side.
pub fn changed_requirements(path: &str, before: &str, after: &str) -> (Vec<String>, Vec<String>) {
    let (b, a) = (requirements(path, before), requirements(path, after));
    let mut must = Vec::new();
    let mut other = Vec::new();
    let ids: std::collections::BTreeSet<&String> = b.keys().chain(a.keys()).collect();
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
        } else {
            other.push(id.clone());
        }
    }
    (must, other)
}

/// Works out the badges from the changed files and a way to read a file
/// before and after the change.
pub fn attention(changed: &[String], read: impl Fn(&str, bool) -> Option<String>) -> Attention {
    let mut out = Attention::default();
    for path in changed {
        if is_risk_file(path) {
            out.risk.push(path.clone());
        }
        if is_cost_file(path) {
            out.cost.push(path.clone());
        }
        if is_docs_file(path) {
            out.docs.push(path.clone());
        } else {
            out.non_docs += 1;
        }
        if is_plan_file(path) && read(path, true).is_some() {
            out.plans.push(path.clone());
        }
        if crate::screenshots::ui::is_ui_file(path) && read(path, true).is_some() {
            out.ui.push(path.clone());
        }
        if is_requirements_file(path) {
            let before = read(path, false).unwrap_or_default();
            let after = read(path, true).unwrap_or_default();
            let (must, other) = changed_requirements(path, &before, &after);
            if must.is_empty() && other.is_empty() && before != after {
                // Prose outside any requirement, such as the intro.
                out.other
                    .push(format!("{path} (text outside requirements)"));
            }
            out.must.extend(must);
            out.other.extend(other);
        }
    }
    // A move to one file each changes a requirement in two files.
    for ids in [&mut out.must, &mut out.other] {
        let mut seen = std::collections::BTreeSet::new();
        ids.retain(|id| seen.insert(id.clone()));
    }
    out
}

pub fn list(items: &[String], max: usize) -> String {
    let shown: Vec<String> = items.iter().take(max).map(|i| format!("`{i}`")).collect();
    let more = items.len().saturating_sub(max);
    if more > 0 {
        format!("{} and {more} more", shown.join(", "))
    } else {
        shown.join(", ")
    }
}

impl Attention {
    /// Whether the PR changes only docs (and changes something).
    pub fn docs_only(&self) -> bool {
        !self.docs.is_empty() && self.non_docs == 0
    }

    /// The four tags: requirements, cost, risk, docs.
    pub fn tags(&self) -> [Tag; 4] {
        let req = if !self.must.is_empty() {
            Tag::MustRequirementChanged
        } else if !self.other.is_empty() {
            Tag::RequirementChanged
        } else {
            Tag::RequirementsUnchanged
        };
        let cost = if self.cost.is_empty() {
            Tag::CostUnchanged
        } else {
            Tag::CostChanged
        };
        let risk = if self.risk.is_empty() {
            Tag::RiskUnchanged
        } else {
            Tag::RiskChanged
        };
        let docs = if self.docs_only() {
            Tag::DocsOnly
        } else if self.docs.is_empty() {
            Tag::DocsUnchanged
        } else {
            Tag::DocsChanged
        };
        [req, cost, risk, docs]
    }
}

/// The Attention section, in Markdown: always every group's tag, so a green
/// section says "nothing fundamental here" too.
pub fn render(a: &Attention) -> String {
    let mut s = format!("{HEADING}\n\n");
    for tag in a.tags() {
        let what = match tag {
            Tag::MustRequirementChanged => format!(": {}", list(&a.must, 5)),
            Tag::RequirementChanged => format!(": {}", list(&a.other, 5)),
            Tag::CostChanged => format!(
                ": {} (the Cost summary check says what moved)",
                list(&a.cost, 4)
            ),
            Tag::RiskChanged => format!(
                ": {} (the Security summary check says whether it weakens anything)",
                list(&a.risk, 4)
            ),
            Tag::DocsOnly => format!(
                ": only docs change, {} (a docs-reviewer's call)",
                list(&a.docs, 4)
            ),
            Tag::DocsChanged => format!(": {} alongside other files", list(&a.docs, 4)),
            Tag::RequirementsUnchanged
            | Tag::CostUnchanged
            | Tag::RiskUnchanged
            | Tag::DocsUnchanged => String::new(),
        };
        s.push_str(&format!("- {} {}{what}\n", tag.emoji(), tag.as_str()));
    }
    s
}

fn git(root: &Path, args: &[&str]) -> Result<std::process::Output> {
    Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .with_context(|| format!("running git {}", args.join(" ")))
}

/// The attention tags for the working tree against the merge base with
/// `base` (such as `origin/main`), counting uncommitted changes too.
pub fn for_repo(root: &Path, base: &str) -> Result<Attention> {
    let mb = git(root, &["merge-base", base, "HEAD"])?;
    if !mb.status.success() {
        bail!(
            "no merge base with {base}: {}",
            String::from_utf8_lossy(&mb.stderr).trim()
        );
    }
    let mb = String::from_utf8_lossy(&mb.stdout).trim().to_string();
    let mut changed: Vec<String> = Vec::new();
    for args in [
        // Both names of a moved file, so moving one out of a folder a rule
        // names still counts.
        vec!["diff", "--name-only", "--no-renames", mb.as_str()],
        vec!["ls-files", "--others", "--exclude-standard"],
    ] {
        let out = git(root, &args)?;
        if !out.status.success() {
            bail!("git {} failed", args.join(" "));
        }
        changed.extend(
            String::from_utf8_lossy(&out.stdout)
                .lines()
                .map(String::from),
        );
    }
    changed.sort();
    changed.dedup();
    Ok(attention(&changed, |path, after| {
        if after {
            std::fs::read_to_string(root.join(path)).ok()
        } else {
            git(root, &["show", &format!("{mb}:{path}")])
                .ok()
                .filter(|o| o.status.success())
                .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        }
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    const REQS_FILE: &str = "cookbook/docs/requirements.md";
    const REQS: &str = "# Cookbook requirements\n\nIntro.\n\n## COOK-001: A recipe every day\n\n- Priority: must\n- Accept: days 1 to 365.\n\n## COOK-003: The list adds up\n\n- Priority: should\n- Accept: summed.\n";

    #[test]
    fn risk_files() {
        for p in [
            "cookbook/docs/threat.toml",
            "cookbook/docs/risks/COOK-T9.toml",
            "cookbook/docs/risks/surfaces/api.toml",
            "cookbook/web/public/_headers",
            "pane/cloudflare/wrangler.toml",
            ".github/workflows/pull-request-ci.yml",
            "deny.toml",
            "standards/deny.toml",
            "auth_sdk/src/lib.rs",
            "infra/src/mint/mod.rs",
            "standards/settings.toml",
        ] {
            assert!(is_risk_file(p), "{p}");
        }
        for p in [
            "cookbook/src/main.rs",
            "cookbook/web/docs/threat.toml",
            "README.md",
            ".github/dependabot.yml",
        ] {
            assert!(!is_risk_file(p), "{p}");
        }
    }

    #[test]
    fn cost_files() {
        for p in [
            "cookbook/docs/cost.toml",
            "standards/radar/limits.toml",
            "standards/radar/radar.json",
            "pane/cloudflare/wrangler.toml",
            "cost/detectors.toml",
        ] {
            assert!(is_cost_file(p), "{p}");
        }
        for p in ["cookbook/src/main.rs", "standards/docs/cost.md"] {
            assert!(!is_cost_file(p), "{p}");
        }
    }

    #[test]
    fn docs_files() {
        for p in [
            "README.md",
            "cookbook/docs/plans/2026-11-x.md",
            "standards/docs/decisions/0019-review-roles.md",
            "pane/issues/fix-x.md",
            ".agents/skills/code-review/SKILL.md",
            "cookbook/docs/user/shot.png",
            "docs/reviews/x/diagram.svg",
        ] {
            assert!(is_docs_file(p), "{p}");
        }
        for p in [
            "cookbook/docs/cost.toml",
            "cookbook/src/main.rs",
            "cookbook/web/public/logo.png",
            "AGENTS",
        ] {
            assert!(!is_docs_file(p), "{p}");
        }
    }

    #[test]
    fn plan_files() {
        for p in [
            "cost/docs/plans/2026-11-cost-check.md",
            "standards/docs/decisions/0028-web-checks.md",
            "bear_down/docs/decisions/0003-x.MD",
            "pane/docs/plans/roadmap.md",
        ] {
            assert!(is_plan_file(p), "{p}");
        }
        for p in [
            "standards/docs/decisions/README.md",
            "standards/docs/cost.md",
            "infra/tests/fixtures/plans/apply.json",
            "pane/snapshot/tests/fixtures/repo/app/docs/plans/x.md",
            "plans.md",
            "docs/plans.md",
        ] {
            assert!(!is_plan_file(p), "{p}");
        }
        let changed: Vec<String> = [
            "standards/docs/plans/new.md",
            "standards/docs/plans/gone.md",
        ]
        .iter()
        .map(|f| (*f).to_string())
        .collect();
        let a = attention(&changed, |p, after| {
            (after && p.ends_with("new.md")).then(String::new)
        });
        assert_eq!(a.plans, ["standards/docs/plans/new.md"]);
    }

    #[test]
    fn docs_only_tag() {
        let tag = |files: &[&str]| {
            let changed: Vec<String> = files.iter().map(|f| (*f).to_string()).collect();
            attention(&changed, |_, _| None).tags()[3]
        };
        let plan = "pane/docs/plans/2026-11-x.md";
        assert_eq!(tag(&[plan, "README.md"]), Tag::DocsOnly);
        assert_eq!(tag(&[plan, "pane/src/lib.rs"]), Tag::DocsChanged);
        assert_eq!(tag(&["pane/src/lib.rs"]), Tag::DocsUnchanged);
        assert_eq!(tag(&[]), Tag::DocsUnchanged);
        let only = attention(&[plan.to_string()], |_, _| None);
        assert!(render(&only).contains(
            "- 🔵 docs-only: only docs change, `pane/docs/plans/2026-11-x.md` (a docs-reviewer's call)\n"
        ));
    }

    #[test]
    fn must_and_other_changes() {
        let edited_must = REQS.replace("days 1 to 365.", "days 1 to 366.");
        assert_eq!(
            changed_requirements(REQS_FILE, REQS, &edited_must),
            (vec!["COOK-001".to_string()], vec![])
        );
        let edited_should = REQS.replace("summed.", "summed per unit.");
        assert_eq!(
            changed_requirements(REQS_FILE, REQS, &edited_should),
            (vec![], vec!["COOK-003".to_string()])
        );
        let promoted = REQS.replace("Priority: should", "Priority: must");
        assert_eq!(
            changed_requirements(REQS_FILE, REQS, &promoted).0,
            vec!["COOK-003"]
        );
        let added = format!("{REQS}\n## COOK-009: New\n\n- Priority: could\n");
        assert_eq!(
            changed_requirements(REQS_FILE, REQS, &added).1,
            vec!["COOK-009"]
        );
        assert_eq!(
            changed_requirements(REQS_FILE, "", REQS).0,
            vec!["COOK-001"]
        );
        let intro = REQS.replace("Intro.", "New intro.");
        assert_eq!(
            changed_requirements(REQS_FILE, REQS, &intro),
            (vec![], vec![])
        );
    }

    /// A requirement in its own file (standards decision 0054).
    fn own(priority: &str, accept: &str) -> String {
        format!(
            "---\npriority: {priority}\nadded: 2026-12-01\n---\n\n# COOK-001: T\n\n## Why\n\nw\n\n## Accept\n\n{accept}\n"
        )
    }

    #[test]
    fn a_requirement_in_its_own_file_gets_the_same_tags() {
        let file = "cookbook/docs/requirements/COOK-001.md";
        let tag = |file: &str, before: Option<String>, after: Option<String>| {
            attention(&[file.to_string()], |_, new| {
                if new { after.clone() } else { before.clone() }
            })
            .tags()[0]
        };
        let (must, should) = (own("must", "a"), own("should", "a"));
        let red = Tag::MustRequirementChanged;
        // Added, edited, deleted, and promoted or demoted.
        assert_eq!(tag(file, None, Some(must.clone())), red);
        assert_eq!(tag(file, Some(must.clone()), Some(own("must", "b"))), red);
        assert_eq!(tag(file, Some(must.clone()), None), red);
        assert_eq!(tag(file, Some(should.clone()), Some(must.clone())), red);
        assert_eq!(tag(file, Some(must), Some(should.clone())), red);
        // One whose priority can't be read waits for a person too.
        assert_eq!(tag(file, None, Some("# COOK-001: T\n".into())), red);
        let amber = Tag::RequirementChanged;
        assert_eq!(tag(file, None, Some(should)), amber);
        let readme = "cookbook/docs/requirements/README.md";
        assert_eq!(tag(readme, None, Some("# Cookbook\n".into())), amber);
        for other in [
            "cookbook/docs/requirements-notes.md",
            "cookbook/web/docs/requirements/COOK-001.md",
        ] {
            assert!(!is_requirements_file(other), "{other}");
        }
    }

    #[test]
    fn a_split_names_each_requirement_once() {
        let changed: Vec<String> = [REQS_FILE, "cookbook/docs/requirements/COOK-001.md"]
            .map(String::from)
            .to_vec();
        let a = attention(&changed, |path, after| {
            (after != (path == REQS_FILE)).then(|| {
                if path == REQS_FILE {
                    REQS.to_string()
                } else {
                    own("must", "a")
                }
            })
        });
        assert_eq!(a.must, ["COOK-001"]);
    }

    #[test]
    fn renders_the_line() {
        assert_eq!(
            render(&Attention::default()),
            "## Attention\n\n- 🟢 requirements-unchanged\n- 🟢 cost-unchanged\n- 🟢 risk-unchanged\n- 🟢 docs-unchanged\n"
        );
        let changed = vec![
            "cookbook/docs/requirements.md".to_string(),
            "cookbook/docs/threat.toml".to_string(),
            "cookbook/docs/cost.toml".to_string(),
            "cookbook/src/lib.rs".to_string(),
        ];
        let a = attention(&changed, |_, after| {
            Some(if after {
                REQS.replace("days 1 to 365.", "most days.")
            } else {
                REQS.to_string()
            })
        });
        assert_eq!(a.must, vec!["COOK-001"]);
        assert_eq!(a.risk, vec!["cookbook/docs/threat.toml"]);
        let line = render(&a);
        assert!(line.starts_with(HEADING));
        assert!(line.contains("- 🔴 must-requirement-changed: `COOK-001`\n"));
        assert!(line.contains("- 🟠 risk-changed: `cookbook/docs/threat.toml`"));
        assert!(line.contains("- 🟠 cost-changed: `cookbook/docs/cost.toml`"));
        assert!(line.contains(
            "- 🟢 docs-changed: `cookbook/docs/requirements.md` alongside other files\n"
        ));
        let intro_only = attention(&changed[..1], |_, after| {
            Some(if after {
                format!("{REQS}x")
            } else {
                REQS.to_string()
            })
        });
        assert!(render(&intro_only).contains("- 🟡 requirement-changed: "));
    }

    #[test]
    fn tags_round_trip_and_bullets_parse() {
        for tag in Tag::ALL {
            assert_eq!(Tag::parse(tag.as_str()), Some(tag));
            let bullet = format!("- {} {}: `x`", tag.emoji(), tag.as_str());
            assert_eq!(bullet_tag(&bullet), Some(tag.as_str()));
        }
        assert_eq!(Tag::parse("looks-fine"), None);
        assert_eq!(Tag::parse("threat-risk-changed"), Some(Tag::RiskChanged));
        assert_eq!(
            Tag::parse("threat-risk-unchanged"),
            Some(Tag::RiskUnchanged)
        );
        assert_eq!(bullet_tag("- `risk-unchanged`"), Some("risk-unchanged"));
        assert_eq!(bullet_tag("not a bullet"), None);
    }

    #[test]
    fn lists_are_capped() {
        let items: Vec<String> = (1..=7).map(|i| format!("f{i}")).collect();
        assert_eq!(list(&items, 2), "`f1`, `f2` and 5 more");
    }
}
