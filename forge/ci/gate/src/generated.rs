//! Generated changes (forge decision 0010): pull requests a well-known code
//! path, such as pane writing its data into the repo, opens under its own
//! GitHub App identity. The reviewer Worker approves one, and the gate
//! counts that approval, only when the diff itself is safe: every file is a
//! data file under a path the generator declared in `standards/reviewers.toml`
//! (read from main, Jim-only), the change is small, and it touches only the
//! plain `change` domain, and every commit is signed with a 15-minute
//! certificate the secrets broker issued ([`check_signatures`]). Who opened it
//! only picks which rule applies. Because such a change can't touch code, CI on it runs
//! main's own checks and validators.
//!
//! The reviewer and the gate both call [`check`], so a generated change the
//! reviewer approves is one the gate counts.

use serde::Deserialize;

use crate::policy::{Policy, glob, project_of};
use crate::{Result, no};

/// Branch prefix every generated change uses: `generated/<name>/...`.
pub const BRANCH_PREFIX: &str = "generated/";

/// Line in the description that flags a change as generated: `Generated-by: <name>`.
pub const MARKER: &str = "Generated-by:";

/// The only file types a generator may write (AGENTS.md "Files before
/// databases"). Markdown is left out: it is in the `docs` domain.
const DATA_EXTENSIONS: [&str; 4] = ["toml", "json", "jsonl", "csv"];

/// Top-level folders no generator may ever write, whatever it declares.
const FORBIDDEN_PROJECTS: [&str; 10] = [
    "standards",
    "forge",
    "infra",
    "tofu_state",
    "secrets",
    "risk",
    "threat",
    "auth_sdk",
    "deploy",
    "issues",
];

/// File names no generator may write: build, deploy, policy and money files.
const FORBIDDEN_NAMES: [&str; 14] = [
    "Cargo.toml",
    "Cargo.lock",
    "package.json",
    "package-lock.json",
    "mise.toml",
    "wrangler.toml",
    "wrangler.json",
    "evals.toml",
    "royalty.toml",
    "secrets.toml",
    "threat.toml",
    "cost.toml",
    "quality.toml",
    "health.toml",
];

const fn default_max_files() -> usize {
    20
}

const fn default_max_lines() -> u64 {
    500
}

/// One `[generators.<name>]` entry in `standards/reviewers.toml`.
#[derive(Debug, Clone, Deserialize)]
pub struct Generator {
    /// The generator's own GitHub App login, `NAME[bot]`.
    pub github: String,
    /// Globs (`*`, `**`) of the only files it may write, each inside one
    /// project folder, such as `pane/data/claims/*.toml`.
    pub paths: Vec<String>,
    #[serde(default = "default_max_files")]
    pub max_files: usize,
    #[serde(default = "default_max_lines")]
    pub max_lines: u64,
}

/// What [`check`] needs from a pull request, whichever host or caller.
#[derive(Debug, Clone, Default)]
pub struct GeneratedPr<'a> {
    pub author: &'a str,
    pub head_ref: &'a str,
    /// The head branch is in the same repository as the base (not a fork).
    pub same_repo: bool,
    pub body: &'a str,
    pub additions: u64,
    pub deletions: u64,
}

/// The generator whose identity opened the change, if any. Agent, gate and
/// reviewer accounts are never generators, whatever the file says.
#[must_use]
pub fn generator_for<'p>(policy: &'p Policy, author: &str) -> Option<(&'p str, &'p Generator)> {
    if !author.ends_with("[bot]") || is_reserved(author) {
        return None;
    }
    policy
        .generators
        .iter()
        .find(|(_, g)| g.github == author)
        .map(|(name, g)| (name.as_str(), g))
}

fn is_reserved(login: &str) -> bool {
    let lower = login.to_ascii_lowercase();
    lower.starts_with("jimhillr-agt")
        || lower.starts_with("jimhillr-reviewer")
        || lower.starts_with("jimhillr-gate")
        || lower == "dependabot[bot]"
}

/// Whether a declared glob is one a generator may hold: inside one real,
/// non-forbidden project folder, ending in a data file type.
///
/// # Errors
///
/// Says which rule the glob breaks.
pub fn check_glob(policy: &Policy, pattern: &str) -> Result<()> {
    let Some((first, rest)) = pattern.split_once('/') else {
        return no(format!(
            "generator path '{pattern}' is not inside a project folder"
        ));
    };
    if first.contains('*') || first.starts_with('.') || rest.is_empty() {
        return no(format!(
            "generator path '{pattern}' must start with a named project folder"
        ));
    }
    if FORBIDDEN_PROJECTS.contains(&first) {
        return no(format!(
            "generator path '{pattern}' is in protected folder '{first}'"
        ));
    }
    policy.plane_of(Some(first))?;
    if !DATA_EXTENSIONS
        .iter()
        .any(|ext| pattern.ends_with(&format!(".{ext}")))
    {
        return no(format!(
            "generator path '{pattern}' must end in a data file type ({})",
            DATA_EXTENSIONS.join(", ")
        ));
    }
    Ok(())
}

fn check_path(name: &str, generator: &Generator, path: &str) -> Result<()> {
    if FORBIDDEN_PROJECTS.contains(&project_of(path).unwrap_or("")) || path.contains("/docs/") {
        return no(format!("generated change touches protected path '{path}'"));
    }
    let base = path.rsplit('/').next().unwrap_or(path);
    if FORBIDDEN_NAMES.contains(&base) || base.starts_with('.') {
        return no(format!("generated change touches protected file '{path}'"));
    }
    if !generator.paths.iter().any(|g| glob(g, path)) {
        return no(format!("'{path}' is outside generator '{name}' paths"));
    }
    Ok(())
}

/// Whether a change opened by generator `name` is safe to approve without a
/// person: flagged on its branch and description, from the same repository,
/// within its size caps, and every path (renames' old names included) is a
/// data file under the generator's declared, valid globs.
///
/// The caller still requires green checks, no blocking label, no
/// outstanding `CHANGES_REQUESTED` and only `change`-domain cells.
///
/// # Errors
///
/// Says why the change needs a person.
pub fn check(
    policy: &Policy,
    name: &str,
    generator: &Generator,
    pr: &GeneratedPr<'_>,
    paths: &[String],
) -> Result<()> {
    if generator.paths.is_empty() {
        return no(format!("generator '{name}' declares no paths"));
    }
    for pattern in &generator.paths {
        check_glob(policy, pattern)?;
    }
    let branch = format!("{BRANCH_PREFIX}{name}/");
    if !pr.head_ref.starts_with(&branch) {
        return no(format!(
            "generated change must come from a '{branch}*' branch"
        ));
    }
    if !pr.same_repo {
        return no("generated change comes from a fork");
    }
    let flag = format!("{MARKER} {name}");
    if !pr.body.lines().any(|l| l.trim() == flag) {
        return no(format!("description lacks the '{flag}' line"));
    }
    if paths.is_empty() {
        return no("generated change lists no files");
    }
    if paths.len() > generator.max_files {
        return no(format!(
            "{} files exceeds generator '{name}' cap of {}",
            paths.len(),
            generator.max_files
        ));
    }
    let lines = pr.additions.saturating_add(pr.deletions);
    if lines > generator.max_lines {
        return no(format!(
            "{lines} changed lines exceeds generator '{name}' cap of {}",
            generator.max_lines
        ));
    }
    for path in paths {
        check_path(name, generator, path)?;
    }
    Ok(())
}

/// Whether every commit on the change was authored by the generator's own
/// login (GitHub's `pulls/{n}/commits` shape). A second factor only: the
/// paths in [`check`] are what make the change safe.
///
/// # Errors
///
/// Names the first commit by someone else.
pub fn check_commits(generator: &Generator, commits: &[serde_json::Value]) -> Result<()> {
    if commits.is_empty() {
        return no("generated change lists no commits");
    }
    for c in commits {
        let login = c
            .pointer("/author/login")
            .and_then(serde_json::Value::as_str)
            .unwrap_or("");
        if login != generator.github {
            let sha = c
                .get("sha")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("");
            let short = &sha[..sha.len().min(7)];
            return no(format!(
                "commit {short} is by '{login}', not generator '{}'",
                generator.github
            ));
        }
    }
    Ok(())
}

/// Point 6 of forge decision 0010: every commit carries a hybrid signature
/// (Ed25519 SSH and ML-DSA-65) from a 15-minute certificate the broker
/// issued for `generator:<name>`. The verifier is phase 3 and not built
/// yet, so this refuses every change: nothing is approved on its paths
/// alone.
///
/// # Errors
///
/// Always, until the verifier lands.
pub fn check_signatures(name: &str, commits: &[serde_json::Value]) -> Result<()> {
    no(format!(
        "signatures on generator '{name}' commits ({} listed) can't be verified yet (forge decision 0010 phase 3)",
        commits.len()
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::policy::tests::real;
    use serde_json::json;

    const APP: &str = "jimhillr-pane-app[bot]";

    fn policy() -> Policy {
        let mut p = real();
        p.generators.insert(
            "pane-claims".into(),
            Generator {
                github: APP.into(),
                paths: vec!["pane/data/claims/*.toml".into()],
                max_files: 3,
                max_lines: 40,
            },
        );
        p
    }

    fn pr<'a>() -> GeneratedPr<'a> {
        GeneratedPr {
            author: APP,
            head_ref: "generated/pane-claims/cookbook-1",
            same_repo: true,
            body: "Claim cookbook.\n\nGenerated-by: pane-claims\n",
            additions: 3,
            deletions: 1,
        }
    }

    fn run(p: &Policy, input: &GeneratedPr<'_>, paths: &[&str]) -> Result<()> {
        let (name, g) = generator_for(p, input.author).expect("generator");
        let paths: Vec<String> = paths.iter().map(|s| (*s).to_string()).collect();
        check(p, name, g, input, &paths)
    }

    #[test]
    fn approves_a_flagged_data_change_inside_declared_paths() {
        let p = policy();
        assert_eq!(run(&p, &pr(), &["pane/data/claims/cookbook.toml"]), Ok(()));
    }

    #[test]
    fn only_declared_bots_are_generators() {
        let p = policy();
        assert!(generator_for(&p, "jimhillr-agt-app[bot]").is_none());
        assert!(generator_for(&p, "someone[bot]").is_none());
        let mut q = policy();
        q.generators.get_mut("pane-claims").expect("entry").github = "jimhillr-agt-app[bot]".into();
        assert!(generator_for(&q, "jimhillr-agt-app[bot]").is_none());
        q.generators.get_mut("pane-claims").expect("entry").github = "jimhillr".into();
        assert!(generator_for(&q, "jimhillr").is_none());
    }

    #[test]
    fn refuses_paths_outside_the_declaration_or_protected() {
        let p = policy();
        for path in [
            "pane/data/claims/sub/x.toml",
            "pane/data/claims/x.rs",
            "pane/src/lib.rs",
            "standards/reviewers.toml",
            "pane/Cargo.toml",
        ] {
            assert!(run(&p, &pr(), &[path]).is_err(), "{path}");
        }
    }

    #[test]
    fn refuses_unflagged_forked_wrong_branch_or_oversized_changes() {
        let p = policy();
        let ok = ["pane/data/claims/a.toml"];
        let mut x = pr();
        x.body = "no marker";
        assert!(run(&p, &x, &ok).is_err());
        let mut x = pr();
        x.head_ref = "claude/sneaky";
        assert!(run(&p, &x, &ok).is_err());
        let mut x = pr();
        x.head_ref = "generated/other/1";
        assert!(run(&p, &x, &ok).is_err());
        let mut x = pr();
        x.same_repo = false;
        assert!(run(&p, &x, &ok).is_err());
        let mut x = pr();
        x.additions = 41;
        assert!(run(&p, &x, &ok).is_err());
        let four = [
            "pane/data/claims/a.toml",
            "pane/data/claims/b.toml",
            "pane/data/claims/c.toml",
            "pane/data/claims/d.toml",
        ];
        assert!(run(&p, &pr(), &four).is_err());
        assert!(run(&p, &pr(), &[]).is_err());
    }

    #[test]
    fn refuses_declared_globs_that_reach_code_or_protected_folders() {
        let p = real();
        for g in [
            "**/*.toml",
            "*/data/*.toml",
            "standards/x/*.toml",
            "forge/data/*.json",
            ".github/x.json",
            "pane/**",
            "pane/src/*.rs",
            "nosuchproject/data/*.toml",
        ] {
            assert!(check_glob(&p, g).is_err(), "{g}");
        }
        assert_eq!(check_glob(&p, "pane/data/claims/*.toml"), Ok(()));
        assert_eq!(check_glob(&p, "cookbook/data/**/*.jsonl"), Ok(()));
    }

    #[test]
    fn a_bad_glob_in_the_declaration_fails_the_change_closed() {
        let mut p = policy();
        p.generators
            .get_mut("pane-claims")
            .expect("entry")
            .paths
            .push("pane/**".into());
        assert!(run(&p, &pr(), &["pane/data/claims/cookbook.toml"]).is_err());
    }

    #[test]
    fn signatures_fail_closed_until_the_verifier_lands() {
        let mine = json!({"sha": "aaaaaaa1", "author": {"login": APP}});
        assert!(check_signatures("pane-claims", &[mine]).is_err());
        assert!(check_signatures("pane-claims", &[]).is_err());
    }

    #[test]
    fn every_commit_must_be_the_generators_own() {
        let p = policy();
        let g = &p.generators["pane-claims"];
        let mine = json!({"sha": "aaaaaaa1", "author": {"login": APP}});
        let other = json!({"sha": "bbbbbbb2", "author": {"login": "jimhillr-agt-app[bot]"}});
        let unlinked = json!({"sha": "ccccccc3", "author": null});
        assert_eq!(check_commits(g, std::slice::from_ref(&mine)), Ok(()));
        assert!(check_commits(g, &[mine.clone(), other]).is_err());
        assert!(check_commits(g, &[mine, unlinked]).is_err());
        assert!(check_commits(g, &[]).is_err());
    }
}
