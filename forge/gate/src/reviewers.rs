//! `reviewers.toml`: who holds which review role, and which paths need
//! which role.

use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;

/// The file, built into the Worker so a request can't change it.
pub const REVIEWERS_TOML: &str = include_str!("../../reviewers.toml");

#[derive(Debug, Deserialize)]
pub struct Reviewers {
    pub default_role: String,
    #[serde(default)]
    pub never: Vec<String>,
    pub budgets: Budgets,
    #[serde(rename = "reviewer")]
    pub reviewers: Vec<Reviewer>,
    #[serde(rename = "rule", default)]
    pub rules: Vec<Rule>,
}

#[derive(Debug, Deserialize)]
pub struct Budgets {
    pub threads: u32,
    pub prs_per_day: u32,
    pub writes_per_hour: u32,
    pub gate_writes_per_hour: u32,
}

#[derive(Debug, Deserialize)]
pub struct Reviewer {
    pub name: String,
    pub roles: Vec<String>,
    /// Login on each host, by host kind (`gitlab`, `github`, `forgejo`).
    pub logins: BTreeMap<String, String>,
}

#[derive(Debug, Deserialize)]
pub struct Rule {
    pub role: String,
    pub paths: Vec<String>,
}

impl Reviewers {
    pub fn parse(text: &str) -> Result<Self, String> {
        toml::from_str(text).map_err(|e| format!("reviewers.toml: {e}"))
    }

    pub fn builtin() -> Result<Self, String> {
        Self::parse(REVIEWERS_TOML)
    }

    /// The roles a change touching `paths` needs: always the default role,
    /// plus the role of every rule a path matches.
    pub fn required_roles<S: AsRef<str>>(&self, paths: &[S]) -> BTreeSet<String> {
        let mut roles = BTreeSet::from([self.default_role.clone()]);
        for rule in &self.rules {
            if paths
                .iter()
                .any(|p| rule.paths.iter().any(|g| glob(g, p.as_ref())))
            {
                roles.insert(rule.role.clone());
            }
        }
        roles
    }

    /// The reviewer behind a host login, unless the login never counts.
    pub fn reviewer(&self, host_kind: &str, login: &str) -> Option<&Reviewer> {
        if self.is_never(login) {
            return None;
        }
        self.reviewers
            .iter()
            .find(|r| r.logins.get(host_kind).is_some_and(|l| l == login))
    }

    pub fn is_never(&self, login: &str) -> bool {
        self.never.iter().any(|n| match n.strip_suffix('*') {
            Some(prefix) => login.starts_with(prefix),
            None => login == n,
        })
    }

    /// Host logins of reviewers who hold every role in the file. The CI job
    /// accepts only these (GATE_APPROVERS), which is safe because one of
    /// them always satisfies any change.
    pub fn full_approvers(&self, host_kind: &str) -> Vec<String> {
        let all: BTreeSet<&str> = self
            .rules
            .iter()
            .map(|r| r.role.as_str())
            .chain([self.default_role.as_str()])
            .collect();
        let mut out: Vec<String> = self
            .reviewers
            .iter()
            .filter(|r| all.iter().all(|role| r.roles.iter().any(|x| x == role)))
            .filter_map(|r| r.logins.get(host_kind).cloned())
            .filter(|l| !self.is_never(l))
            .collect();
        out.sort();
        out
    }
}

/// Glob match on a whole path. `*` matches within one folder, `**` matches
/// any number of folders, and a pattern with no `/` matches the file name in
/// any folder.
pub fn glob(pattern: &str, path: &str) -> bool {
    if !pattern.contains('/') {
        let name = path.rsplit('/').next().unwrap_or(path);
        return seg_match(pattern.as_bytes(), name.as_bytes());
    }
    let pat: Vec<&str> = pattern.split('/').collect();
    let segs: Vec<&str> = path.split('/').collect();
    parts_match(&pat, &segs)
}

fn parts_match(pat: &[&str], segs: &[&str]) -> bool {
    match pat.split_first() {
        None => segs.is_empty(),
        Some((&"**", rest)) => (0..=segs.len()).any(|i| parts_match(rest, &segs[i..])),
        Some((p, rest)) => match segs.split_first() {
            Some((s, srest)) => seg_match(p.as_bytes(), s.as_bytes()) && parts_match(rest, srest),
            None => false,
        },
    }
}

fn seg_match(p: &[u8], s: &[u8]) -> bool {
    match p.split_first() {
        None => s.is_empty(),
        Some((b'*', rest)) => (0..=s.len()).any(|i| seg_match(rest, &s[i..])),
        Some((c, rest)) => s.first() == Some(c) && seg_match(rest, &s[1..]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn globs() {
        assert!(glob("infra/**", "infra/a/b.tf"));
        assert!(glob("infra/**", "infra/x"));
        assert!(!glob("infra/**", "infrastructure/x"));
        assert!(glob("**/threat.toml", "threat.toml"));
        assert!(glob("**/threat.toml", "cookbook/docs/threat.toml"));
        assert!(glob("**/docs/risks/**", "app/docs/risks/surfaces/a.toml"));
        assert!(glob("AGENTS.md", "AGENTS.md"));
        assert!(glob("AGENTS.md", "cookbook/AGENTS.md"));
        assert!(glob(".gitleaks*", ".gitleaks.toml"));
        assert!(!glob("mise.toml", "cookbook/README.md"));
    }

    #[test]
    fn the_real_file_parses_and_jim_holds_every_role() {
        let r = Reviewers::builtin().expect("parses");
        assert_eq!(r.full_approvers("gitlab"), vec!["jim.hill.r".to_string()]);
        assert_eq!(r.budgets.writes_per_hour, 150);
        assert!(r.budgets.gate_writes_per_hour < r.budgets.writes_per_hour);
    }

    #[test]
    fn required_roles_follow_the_paths() {
        let r = Reviewers::builtin().expect("parses");
        let docs = r.required_roles(&["cookbook/docs/plans/x.md"]);
        assert_eq!(
            docs.into_iter().collect::<Vec<_>>(),
            vec!["product-reviewer"]
        );
        let infra = r.required_roles(&["README.md", "infra/github/main.tf"]);
        assert!(infra.contains("credential-reviewer"));
        assert!(infra.contains("product-reviewer"));
        let ci = r.required_roles(&[".github/workflows/x.yml"]);
        assert!(ci.contains("change-reviewer"));
    }

    #[test]
    fn machine_accounts_never_count() {
        let r = Reviewers::builtin().expect("parses");
        assert!(r.reviewer("gitlab", "project_89596302_bot_abc").is_none());
        assert!(r.reviewer("gitlab", "jimhillr-agt").is_none());
        assert!(r.reviewer("gitlab", "jim.hill.r").is_some());
        assert!(r.reviewer("github", "jim.hill.r").is_none());
    }

    #[test]
    fn the_ci_job_names_the_same_approvers() {
        let ci = include_str!("../../conformance/gitlab-ci.yml");
        let line = ci
            .lines()
            .find_map(|l| l.trim().strip_prefix("GATE_APPROVERS:"))
            .expect("the jimhillr-gate job sets GATE_APPROVERS");
        let mut in_ci: Vec<String> = line
            .trim()
            .trim_matches('"')
            .split_whitespace()
            .map(str::to_string)
            .collect();
        in_ci.sort();
        let r = Reviewers::builtin().expect("parses");
        assert_eq!(
            in_ci,
            r.full_approvers("gitlab"),
            "update GATE_APPROVERS in conformance/gitlab-ci.yml"
        );
    }
}
