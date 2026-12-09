//! Open GitHub PR inventory, active forge-writer counting, and collision checks.

use std::collections::BTreeSet;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::Result;
use serde::Serialize;

use genai_model::pacing::parse_rfc3339_utc_secs;

use crate::repo::{self, GitHubPull, GitHubPullsResult, SecretToken};

const ACTIVE_PR_WINDOW_SECS: u64 = 2 * 3600;
const AGENT_LOGINS: &[&str] = &["jimhillr-agt", "jimhillr-agt-app[bot]"];

/// Summary of an active `jimhillr-agt` draft PR updated within the last 2 hours.
#[derive(Debug, Serialize)]
pub struct ActiveDraftPr {
    pub number: u64,
    pub title: String,
    pub url: String,
    pub head_ref: String,
    pub updated_at: String,
    pub projects: Vec<String>,
    pub hot_files: Vec<String>,
}

/// Collected GitHub forge budget and open-PR state.
#[derive(Debug, Default)]
pub struct ForgeInventory {
    pub status_override: Option<String>,
    pub forge_budget: Option<String>,
    pub active_forge_writers: usize,
    pub active_draft_prs: Vec<ActiveDraftPr>,
    pub open_pr_issues: Vec<String>,
    pub conflicting_projects: Vec<String>,
    pub hot_files_in_flight: Vec<String>,
}

struct InventoryAcc {
    open_issues: BTreeSet<String>,
    conflicting: BTreeSet<String>,
    hot_files: BTreeSet<String>,
    active_prs: Vec<ActiveDraftPr>,
}

/// Check `chores forge budget --repo github` and inspect open GitHub PRs.
///
/// # Errors
///
/// Returns an error if executing `chores` or querying GitHub fails.
pub fn collect_forge_inventory(root: &Path, token: &SecretToken) -> Result<ForgeInventory> {
    let budget_out = repo::run_chores(root, &["forge", "budget", "--repo", "github"])?;
    let forge_budget = Some(
        format!(
            "{}{}",
            String::from_utf8_lossy(&budget_out.stdout),
            String::from_utf8_lossy(&budget_out.stderr)
        )
        .trim()
        .to_string(),
    );
    if !budget_out.status.success() {
        return Ok(ForgeInventory {
            status_override: Some("stopped".to_string()),
            forge_budget,
            ..ForgeInventory::default()
        });
    }

    let pulls = match repo::fetch_open_pulls(token)? {
        GitHubPullsResult::Ok(list) => list,
        GitHubPullsResult::RateLimited { status, message } => {
            return Ok(ForgeInventory {
                status_override: Some("rate_limited".to_string()),
                forge_budget: Some(format!("GitHub HTTP {status}: {message}")),
                ..ForgeInventory::default()
            });
        }
    };

    let now_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    Ok(analyze_open_pulls(root, &pulls, now_secs, forge_budget))
}

fn analyze_open_pulls(
    root: &Path,
    pulls: &[GitHubPull],
    now_secs: u64,
    forge_budget: Option<String>,
) -> ForgeInventory {
    let mut acc = InventoryAcc {
        open_issues: BTreeSet::new(),
        conflicting: BTreeSet::new(),
        hot_files: BTreeSet::new(),
        active_prs: Vec::new(),
    };
    for pr in pulls {
        inspect_pull(root, pr, now_secs, &mut acc);
    }
    ForgeInventory {
        status_override: None,
        forge_budget,
        active_forge_writers: acc.active_prs.len(),
        active_draft_prs: acc.active_prs,
        open_pr_issues: acc.open_issues.into_iter().collect(),
        conflicting_projects: acc.conflicting.into_iter().collect(),
        hot_files_in_flight: acc.hot_files.into_iter().collect(),
    }
}

fn inspect_pull(root: &Path, pr: &GitHubPull, now_secs: u64, acc: &mut InventoryAcc) {
    let diff_ref = resolve_branch_ref(root, &pr.head.ref_name);
    if let Some(ref_name) = &diff_ref
        && let Ok(ns) = diff_name_status(root, ref_name)
    {
        for issue in extract_open_pr_issues(&ns) {
            acc.open_issues.insert(issue);
        }
    }
    if !is_active_agent_draft(pr, now_secs) {
        return;
    }
    let (projects, hot) = match &diff_ref {
        Some(ref_name) => match diff_name_only(root, ref_name) {
            Ok(files) => classify_conflicts(&files),
            Err(_) => (Vec::new(), Vec::new()),
        },
        None => (Vec::new(), Vec::new()),
    };
    for p in &projects {
        acc.conflicting.insert(p.clone());
    }
    for h in &hot {
        acc.hot_files
            .insert(format!("{h} (#{} {})", pr.number, pr.head.ref_name));
    }
    acc.active_prs.push(ActiveDraftPr {
        number: pr.number,
        title: pr.title.clone(),
        url: pr.html_url.clone(),
        head_ref: pr.head.ref_name.clone(),
        updated_at: pr.updated_at.clone(),
        projects,
        hot_files: hot,
    });
}

fn is_active_agent_draft(pr: &GitHubPull, now_secs: u64) -> bool {
    if !AGENT_LOGINS.contains(&pr.user.login.as_str()) || !pr.draft {
        return false;
    }
    parse_rfc3339_utc_secs(&pr.updated_at)
        .is_ok_and(|updated| now_secs.saturating_sub(updated) <= ACTIVE_PR_WINDOW_SECS)
}

fn resolve_branch_ref(root: &Path, branch: &str) -> Option<String> {
    for candidate in [format!("github/{branch}"), format!("origin/{branch}")] {
        let rev = format!("refs/remotes/{candidate}");
        if let Ok(out) = repo::git(root, &["rev-parse", "--verify", "--quiet", &rev])
            && out.status.success()
        {
            return Some(candidate);
        }
    }
    None
}

fn diff_name_status(root: &Path, target_ref: &str) -> Result<String> {
    let range = format!("origin/main...{target_ref}");
    let out = repo::git(root, &["diff", "--name-status", &range])?;
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn diff_name_only(root: &Path, target_ref: &str) -> Result<Vec<String>> {
    let range = format!("origin/main...{target_ref}");
    let out = repo::git(root, &["diff", "--name-only", &range])?;
    Ok(String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(str::to_string)
        .collect())
}

/// Extract issue files deleted or modified in a `git diff --name-status` output.
pub fn extract_open_pr_issues(name_status: &str) -> Vec<String> {
    let mut out = BTreeSet::new();
    for line in name_status.lines() {
        let mut cols = line.split('\t');
        let Some(status) = cols.next() else { continue };
        let Some(path) = cols.next() else { continue };
        if !(status.starts_with('D') || status.starts_with('M')) {
            continue;
        }
        if is_issue_file_path(path) {
            out.insert(path.to_string());
        }
    }
    out.into_iter().collect()
}

fn is_issue_file_path(path: &str) -> bool {
    let p = Path::new(path);
    let is_md = p.extension().is_some_and(|e| e.eq_ignore_ascii_case("md"));
    let is_readme = p.file_name().is_some_and(|n| n == "README.md");
    is_md && !is_readme && (path.starts_with("issues/") || path.contains("/issues/"))
}

/// Collect top-level conflicting projects and shared hot files from changed paths.
pub fn classify_conflicts(paths: &[String]) -> (Vec<String>, Vec<String>) {
    let mut projects = BTreeSet::new();
    let mut hot = BTreeSet::new();
    for path in paths {
        if path == "AGENTS.md" {
            hot.insert("AGENTS.md".to_string());
            projects.insert("repo".to_string());
            continue;
        }
        if path == "chores/src/main.rs" {
            hot.insert("chores/src/main.rs".to_string());
            projects.insert("chores".to_string());
            continue;
        }
        if let Some((top, _)) = path.split_once('/') {
            if top == "issues" {
                projects.insert("repo".to_string());
            } else if !top.starts_with('.') {
                projects.insert(top.to_string());
            }
        }
    }
    (projects.into_iter().collect(), hot.into_iter().collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_deleted_and_modified_issues_only() {
        let diff = "D\tissues/a.md\nM\tcookbook/issues/b.md\nA\tissues/new.md\nD\tissues/README.md\nM\tgenai/README.md\n";
        assert_eq!(
            extract_open_pr_issues(diff),
            vec![
                "cookbook/issues/b.md".to_string(),
                "issues/a.md".to_string(),
            ]
        );
    }

    #[test]
    fn classifies_conflicting_projects_and_hot_files() {
        let files = vec![
            "AGENTS.md".to_string(),
            "chores/src/main.rs".to_string(),
            "genai/src/lib.rs".to_string(),
            ".github/dependabot.yml".to_string(),
        ];
        let (projects, hot) = classify_conflicts(&files);
        assert_eq!(
            projects,
            vec![
                "chores".to_string(),
                "genai".to_string(),
                "repo".to_string()
            ]
        );
        assert_eq!(
            hot,
            vec!["AGENTS.md".to_string(), "chores/src/main.rs".to_string()]
        );
    }

    #[test]
    fn active_agent_draft_requires_agent_draft_and_two_hour_window() {
        use crate::repo::{GitHubHead, GitHubUser};
        let now = 1_796_600_834;
        let fresh = GitHubPull {
            number: 1,
            title: "draft".to_string(),
            html_url: "https://github.com/jimhillr/monorepo/pull/1".to_string(),
            draft: true,
            updated_at: "2026-12-06T23:00:00Z".to_string(),
            user: GitHubUser {
                login: "jimhillr-agt".to_string(),
            },
            head: GitHubHead {
                ref_name: "antigravity/x".to_string(),
            },
        };
        assert!(is_active_agent_draft(&fresh, now));

        let mut bot = fresh.clone();
        bot.user.login = "jimhillr-agt-app[bot]".to_string();
        assert!(is_active_agent_draft(&bot, now));

        let mut ready = fresh.clone();
        ready.draft = false;
        assert!(!is_active_agent_draft(&ready, now));

        let mut stale = fresh.clone();
        stale.updated_at = "2026-12-06T20:00:00Z".to_string();
        assert!(!is_active_agent_draft(&stale, now));

        let mut human = fresh;
        human.user.login = "jimhillr".to_string();
        assert!(!is_active_agent_draft(&human, now));
    }

    fn pull(number: u64, login: &str, branch: &str, updated_at: &str) -> GitHubPull {
        use crate::repo::{GitHubHead, GitHubUser};
        GitHubPull {
            number,
            title: format!("PR {number}"),
            html_url: format!("https://github.com/jimhillr/monorepo/pull/{number}"),
            draft: true,
            updated_at: updated_at.to_string(),
            user: GitHubUser {
                login: login.to_string(),
            },
            head: GitHubHead {
                ref_name: branch.to_string(),
            },
        }
    }

    /// A repo whose `origin/main` has two issue files, and whose
    /// `origin/<branch>` closes one, edits AGENTS.md and touches genai.
    fn repo_with_branch(dir: &Path, branch: &str) {
        use crate::test_git::{commit_all, git, init_repo, write};
        init_repo(dir, "jimhillr-agt", "agt@jimhillr.com");
        write(dir, "AGENTS.md", "rules\n");
        write(dir, "issues/a.md", "a\n");
        write(dir, "cookbook/issues/b.md", "b\n");
        commit_all(dir, "main");
        git(dir, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
        git(dir, &["checkout", "--quiet", "-b", branch]);
        git(dir, &["rm", "--quiet", "issues/a.md"]);
        write(dir, "AGENTS.md", "rules, changed\n");
        write(dir, "genai/cli/src/new.rs", "// new\n");
        commit_all(dir, "work");
        let remote = format!("refs/remotes/origin/{branch}");
        git(dir, &["update-ref", &remote, "HEAD"]);
        git(dir, &["checkout", "--quiet", "main"]);
    }

    #[test]
    fn open_pulls_mark_their_issues_projects_and_hot_files()
    -> Result<(), Box<dyn std::error::Error>> {
        let dir = tempfile::tempdir()?;
        repo_with_branch(dir.path(), "agent/work");
        let updated = "2026-12-09T06:00:00Z";
        let now = parse_rfc3339_utc_secs(updated)? + 600;
        let pulls = vec![
            pull(7, "jimhillr-agt-app[bot]", "agent/work", updated),
            // A person's PR on the same branch still claims its issues,
            // but is not an agent writer.
            pull(8, "jimhillr", "agent/work", updated),
            // An agent draft whose branch was never fetched counts as a
            // writer with nothing known about its files.
            pull(9, "jimhillr-agt", "agent/unfetched", updated),
        ];
        let inv = analyze_open_pulls(dir.path(), &pulls, now, Some("budget ok".to_string()));
        assert_eq!(inv.forge_budget.as_deref(), Some("budget ok"));
        assert!(inv.status_override.is_none());
        assert_eq!(inv.open_pr_issues, vec!["issues/a.md".to_string()]);
        assert_eq!(inv.active_forge_writers, 2);
        assert_eq!(
            inv.conflicting_projects,
            vec!["genai".to_string(), "repo".to_string()]
        );
        assert_eq!(
            inv.hot_files_in_flight,
            vec!["AGENTS.md (#7 agent/work)".to_string()]
        );
        let first = &inv.active_draft_prs[0];
        assert_eq!(first.number, 7);
        assert_eq!(first.url, "https://github.com/jimhillr/monorepo/pull/7");
        assert_eq!(first.hot_files, vec!["AGENTS.md".to_string()]);
        let unfetched = &inv.active_draft_prs[1];
        assert_eq!(unfetched.number, 9);
        assert!(unfetched.projects.is_empty() && unfetched.hot_files.is_empty());
        Ok(())
    }

    #[test]
    fn github_remote_branch_is_preferred_over_origin() -> Result<(), Box<dyn std::error::Error>> {
        use crate::test_git::git;
        let dir = tempfile::tempdir()?;
        repo_with_branch(dir.path(), "x");
        assert_eq!(
            resolve_branch_ref(dir.path(), "x").as_deref(),
            Some("origin/x")
        );
        git(dir.path(), &["update-ref", "refs/remotes/github/x", "main"]);
        assert_eq!(
            resolve_branch_ref(dir.path(), "x").as_deref(),
            Some("github/x")
        );
        assert_eq!(resolve_branch_ref(dir.path(), "nope"), None);
        Ok(())
    }

    #[test]
    fn issue_paths_exclude_readmes_and_non_markdown() {
        assert!(is_issue_file_path("issues/x.md"));
        assert!(is_issue_file_path("genai/issues/human/y.MD"));
        assert!(!is_issue_file_path("issues/README.md"));
        assert!(!is_issue_file_path("issues/data.toml"));
        assert!(!is_issue_file_path("genai/docs/x.md"));
    }
}
