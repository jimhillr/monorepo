//! `jimhillr-gate [reviewers.toml]`: the GitLab CI gate job, from the
//! `CI_*` variables and `GATE_READ_TOKEN`.
//!
//! `jimhillr-gate --github OWNER/REPO SHA [reviewers.toml]`: the same rule
//! on a GitHub pull request's reviews, read only, with `GATE_GITHUB_TOKEN`,
//! `GITHUB_TOKEN` or `GH_TOKEN` when set.
//!
//! Exits 0 with the pass message, or 1 with why it failed closed.

#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

use std::process::ExitCode;
use std::time::Duration;

use ci_gate::policy::{self, Policy};
use ci_gate::{GateError, Result, github, gitlab};
use serde_json::Value;

const MAX_NOTE_PAGES: u32 = 20;
const MAX_REVIEW_PAGES: u32 = 10;
const MAX_FILE_PAGES: u32 = 30;
const MAX_COLLABORATOR_PAGES: u32 = 10;

fn fail(why: impl Into<String>) -> GateError {
    GateError(why.into())
}

fn env(name: &str) -> Result<String> {
    std::env::var(name).map_err(|_| fail(format!("{name} is not set")))
}

struct Api {
    agent: ureq::Agent,
    base: String,
    headers: Vec<(&'static str, String)>,
}

impl Api {
    fn new(base: String, headers: Vec<(&'static str, String)>) -> Self {
        let agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(20)))
            .user_agent("jimhillr-gate")
            // The system's CA store, so it works behind a runner's proxy too.
            .tls_config(
                ureq::tls::TlsConfig::builder()
                    .root_certs(ureq::tls::RootCerts::PlatformVerifier)
                    .build(),
            )
            .build()
            .into();
        Self {
            agent,
            base,
            headers,
        }
    }

    /// One GET. Any failure, a rate limit included, fails closed.
    fn get(&self, path: &str) -> Result<Value> {
        let mut req = self.agent.get(&format!("{}/{path}", self.base));
        for (k, v) in &self.headers {
            req = req.header(*k, v);
        }
        let what = path.split('?').next().unwrap_or(path);
        req.call()
            .map_err(|e| fail(format!("could not read {what}: {e}")))?
            .body_mut()
            .read_json::<Value>()
            .map_err(|e| fail(format!("could not read {what}: {e}")))
    }

    /// One file's text, or `None` when the host answers 404. `accept`
    /// replaces the Accept header (GitHub's raw media type). Any other
    /// failure fails closed.
    fn text_or_none(&self, path: &str, accept: Option<&str>) -> Result<Option<String>> {
        let mut req = self.agent.get(&format!("{}/{path}", self.base));
        for (k, v) in &self.headers {
            if !(accept.is_some() && *k == "Accept") {
                req = req.header(*k, v);
            }
        }
        if let Some(a) = accept {
            req = req.header("Accept", a);
        }
        let what = path.split('?').next().unwrap_or(path);
        match req.call() {
            Ok(mut r) => r
                .body_mut()
                .read_to_string()
                .map(Some)
                .map_err(|e| fail(format!("could not read {what}: {e}"))),
            Err(ureq::Error::StatusCode(404)) => Ok(None),
            Err(e) => Err(fail(format!("could not read {what}: {e}"))),
        }
    }

    fn list(&self, path: &str) -> Result<Vec<Value>> {
        match self.get(path)? {
            Value::Array(a) => Ok(a),
            _ => Err(fail(format!(
                "{} is not a list",
                path.split('?').next().unwrap_or(path)
            ))),
        }
    }

    /// Every page of a list of up to `max` pages of 100.
    fn pages(&self, path: &str, max: u32) -> Result<Vec<Value>> {
        let sep = if path.contains('?') { '&' } else { '?' };
        let mut out = vec![];
        for page in 1..=max {
            let batch = self.list(&format!("{path}{sep}per_page=100&page={page}"))?;
            let n = batch.len();
            out.extend(batch);
            if n < 100 {
                return Ok(out);
            }
        }
        Err(fail(format!(
            "{} has more than {} entries",
            path.split('?').next().unwrap_or(path),
            max * 100
        )))
    }
}

fn policy(path: &str) -> Result<Policy> {
    let text =
        std::fs::read_to_string(path).map_err(|e| fail(format!("could not read {path}: {e}")))?;
    Policy::parse(&text)
}

/// Reads, from main, the `docs/project.toml` of every project `paths`
/// touches, so the policy knows each one's plane (decision 0022).
fn read_planes(
    policy: &mut Policy,
    paths: &[String],
    read: impl Fn(&str) -> Result<Option<String>>,
) -> Result<()> {
    for project in policy.unread_projects(paths) {
        let text = read(&project)?;
        policy.set_project_file(&project, text.as_deref())?;
    }
    Ok(())
}

fn run_gitlab(reviewers: &str) -> Result<String> {
    let token = env("GATE_READ_TOKEN")?;
    let base = format!(
        "{}/projects/{}",
        env("CI_API_V4_URL")?,
        env("CI_PROJECT_ID")?
    );
    let sha = env("CI_COMMIT_SHA")?;
    let api = Api::new(base, vec![("PRIVATE-TOKEN", token)]);
    let mut policy = policy(reviewers)?;
    let mrs = api.list(&format!("repository/commits/{sha}/merge_requests"))?;
    let iid = gitlab::mr_for_head(&mrs, &sha)?
        .get("iid")
        .and_then(Value::as_u64)
        .ok_or_else(|| fail("the merge request has no iid"))?;
    let versions = api.list(&format!("merge_requests/{iid}/versions"))?;
    let newest = gitlab::newest_version(&versions, &sha)
        .ok_or_else(|| fail(format!("!{iid} never showed {sha} as its head")))?;
    let version = api.get(&format!("merge_requests/{iid}/versions/{newest}"))?;
    // A diff too big to list fails in decide, so read what it lists.
    let paths = gitlab::touched_paths(&version).unwrap_or_default();
    read_planes(&mut policy, &paths, |project| {
        let file = policy::project_file(project).replace('/', "%2F");
        api.text_or_none(&format!("repository/files/{file}/raw?ref=main"), None)
    })?;
    let notes = api.pages(
        &format!("merge_requests/{iid}/notes?sort=asc&order_by=created_at"),
        MAX_NOTE_PAGES,
    )?;
    // A user namespace is its owner's login.
    let owner = std::env::var("CI_PROJECT_ROOT_NAMESPACE").ok();
    let collaborators = gitlab::collaborators(&api.list("members/all?per_page=100")?);
    gitlab::decide(
        &policy,
        &sha,
        &mrs,
        &versions,
        &version,
        &notes,
        owner.as_deref(),
        &collaborators,
    )
}

fn valid_repo(repo: &str) -> bool {
    let ok = |s: &str| {
        !s.is_empty()
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
    };
    matches!(repo.split_once('/'), Some((o, r)) if ok(o) && ok(r))
}

fn valid_sha(sha: &str) -> bool {
    sha.len() == 40
        && sha
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

fn run_github(repo: &str, sha: &str, reviewers: &str) -> Result<String> {
    if !valid_repo(repo) || !valid_sha(sha) {
        return Err(fail("use --github OWNER/REPO <40-character head sha>"));
    }
    let base = format!(
        "{}/repos/{repo}",
        std::env::var("GITHUB_API_URL").unwrap_or_else(|_| "https://api.github.com".into())
    );
    let mut headers = vec![
        ("Accept", "application/vnd.github+json".to_string()),
        ("X-GitHub-Api-Version", "2022-11-28".to_string()),
    ];
    let token = ["GATE_GITHUB_TOKEN", "GITHUB_TOKEN", "GH_TOKEN"]
        .iter()
        .find_map(|k| std::env::var(k).ok().filter(|v| !v.is_empty()));
    if let Some(t) = token {
        headers.push(("Authorization", format!("Bearer {t}")));
    }
    let api = Api::new(base, headers);
    let mut policy = policy(reviewers)?;
    let number = github::pr_for_head(&api.list(&format!("commits/{sha}/pulls"))?, sha)?
        .get("number")
        .and_then(Value::as_u64)
        .ok_or_else(|| fail("the pull request has no number"))?;
    // The list leaves out changed_files, so read the pull request itself.
    let pulls = vec![api.get(&format!("pulls/{number}"))?];
    let reviews = api.pages(&format!("pulls/{number}/reviews"), MAX_REVIEW_PAGES)?;
    let files = api.pages(&format!("pulls/{number}/files"), MAX_FILE_PAGES)?;
    read_planes(&mut policy, &github::listed_paths(&files), |project| {
        let file = policy::project_file(project);
        api.text_or_none(
            &format!("contents/{file}?ref=main"),
            Some("application/vnd.github.raw+json"),
        )
    })?;
    // Only needed when a grant names `collaborators`; it needs push access.
    let collaborators: Vec<String> = if policy
        .grants
        .iter()
        .any(|g| g.members.iter().any(|m| m == "collaborators"))
    {
        api.pages(
            "collaborators?permission=push&affiliation=all",
            MAX_COLLABORATOR_PAGES,
        )?
        .iter()
        .filter(|u| u.get("type").and_then(Value::as_str) == Some("User"))
        .filter_map(|u| u.get("login").and_then(Value::as_str).map(str::to_string))
        .collect()
    } else {
        vec![]
    };
    github::decide(&policy, sha, &pulls, &reviews, &files, &collaborators)
}

fn run(args: &[String]) -> Result<String> {
    const DEFAULT: &str = "standards/reviewers.toml";
    match args {
        [flag, repo, sha] if flag == "--github" => run_github(repo, sha, DEFAULT),
        [flag, repo, sha, r] if flag == "--github" => run_github(repo, sha, r),
        [flag, ..] if flag == "--github" => {
            Err(fail("use --github OWNER/REPO SHA [reviewers.toml]"))
        }
        [] => run_gitlab(DEFAULT),
        [r] => run_gitlab(r),
        _ => Err(fail(
            "use: jimhillr-gate [reviewers.toml] | --github OWNER/REPO SHA [reviewers.toml]",
        )),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(msg) => {
            println!("jimhillr-gate: {msg}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            println!("jimhillr-gate: {e}, failing closed");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bad_arguments_fail_before_any_call() {
        assert!(!valid_repo("jimhillr/monorepo; rm"));
        assert!(!valid_repo("jimhillr"));
        assert!(valid_repo("jimhillr/monorepo"));
        assert!(!valid_sha("HEAD"));
        assert!(valid_sha(&"a".repeat(40)));
        assert!(!valid_sha(&"A".repeat(40)));
        let args = |v: &[&str]| v.iter().map(|s| (*s).to_string()).collect::<Vec<_>>();
        assert!(run(&args(&["--github", "x"])).is_err());
        assert!(run(&args(&["--github", "a/b", "HEAD"])).is_err());
        assert!(run(&args(&["a", "b"])).is_err());
    }
}
