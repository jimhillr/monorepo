//! The repo health badges from `standards/repo-health.toml`, the one file
//! the root README's "Repo health" tables are written from (`chores
//! repo-health`). Pane's Repo health summary on Today and the Health page
//! shows the same badges, grouped into the same domains, so the README and
//! pane never disagree (Jim, 2026-11-28). The badge images are GitHub's own,
//! loaded live, so each shows the latest run on `main` exactly as the README
//! does.

use serde::{Deserialize, Serialize};

/// The file, from the repo root.
pub const SOURCE: &str = "standards/repo-health.toml";

/// Every domain, in the file's order. The field names match the TOML.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RepoHealth {
    #[serde(default)]
    pub domain: Vec<Domain>,
}

/// A group of checks, such as "Build and deploy" or "Risk".
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Domain {
    pub name: String,
    /// One sentence on what the domain's badges say together.
    pub summary: String,
    pub row: Vec<Row>,
}

/// One check: a workflow (or a stored result) and its badges, a service pane
/// asks itself, one of our own jobs, or a review done by hand.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Row {
    pub area: String,
    /// The top-level project it is about, or `None` for one that covers
    /// several, which is Repo-wide ([`crate::scope`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
    /// When it runs.
    pub runs: String,
    /// What it checks, Markdown with repo-root-relative links.
    pub checks: String,
    /// What a red badge means, Markdown with repo-root-relative links.
    pub red: String,
    /// The pane page that holds the detail behind it, such as `/money`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pane: Option<String>,
    /// A service pane's Worker asks how it is, such as `account-service`,
    /// for a check no workflow runs. It has no badge.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub service: Option<String>,
    /// Our own jobs whose reports pane's Worker reads, such as
    /// `dependency-audit` ([`crate::job_lights::JOBS`]). The worst report
    /// gives the light. It has no badge.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub job: Vec<String>,
    /// The day a person or agent last did this check by hand, for a check no
    /// workflow or service can do. It has no badge.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub review: Option<Review>,
    /// What starting its workflow by hand does, for a check somebody may run
    /// before its schedule: the Health page then links to GitHub's Run
    /// workflow page ([`crate::job_runs::github_page`]). Plain text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by_hand: Option<String>,
    #[serde(default)]
    pub badge: Vec<Badge>,
}

/// When a check done by hand was last done, and how old that may get.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Review {
    /// The day it was last done, `YYYY-MM-DD` UTC.
    pub last: String,
    /// Yellow from this many days after `last`.
    pub yellow_after_days: u64,
    /// Red from this many days after `last`.
    pub red_after_days: u64,
}

/// A status badge: GitHub's image and the page of runs it links to.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Badge {
    pub alt: String,
    pub image: String,
    pub link: String,
}

impl RepoHealth {
    /// How many rows there are in all.
    pub fn rows(&self) -> usize {
        self.domain.iter().map(|d| d.row.len()).sum()
    }
}

/// The page anchor for a domain or row name: lower case, with each run of
/// other characters as one `-` (`Risk: CodeQL` is `risk-codeql`).
pub fn anchor(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_end_matches('-').to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anchors_are_slugs() {
        assert_eq!(anchor("Risk: CodeQL"), "risk-codeql");
        assert_eq!(anchor("Main CI/CD"), "main-ci-cd");
        assert_eq!(anchor("tofu_state"), "tofu-state");
        assert_eq!(anchor("Build and deploy"), "build-and-deploy");
    }

    #[test]
    fn counts_rows_and_round_trips() -> Result<(), serde_json::Error> {
        let row = Row {
            area: "A".into(),
            project: None,
            runs: "Daily".into(),
            checks: "c".into(),
            red: "r".into(),
            pane: None,
            service: None,
            job: vec![],
            review: None,
            by_hand: None,
            badge: vec![Badge {
                alt: "A".into(),
                image: "https://e.x/a.svg".into(),
                link: "https://e.x/a".into(),
            }],
        };
        let health = RepoHealth {
            domain: vec![Domain {
                name: "D".into(),
                summary: "s".into(),
                row: vec![row.clone(), row],
            }],
        };
        assert_eq!(health.rows(), 2);
        let json = serde_json::to_string(&health)?;
        assert!(!json.contains("pane"));
        assert_eq!(serde_json::from_str::<RepoHealth>(&json)?, health);
        Ok(())
    }
}
