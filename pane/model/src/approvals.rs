//! Auto-approved PRs for a second pass (Jim, 2026-12-05): "We should
//! update pane to show all of the PRs that are auto-approved so that I can
//! review them as a second pass. I don't want to stop merges but still need
//! a process to review them."
//!
//! The gate writes who approved each landed PR into its commit on `main`
//! (`Approved-by:` trailers, forge decision 0001 point 7), so one read of
//! `main`'s commits says which merged PRs no person approved. The rule that
//! approved one is in the reviewer's review body, read once per PR and kept
//! in the browser. Nothing here can slow or stop a merge: pane only reads.
//! This module does no I/O.

use std::collections::BTreeMap;

use serde::Deserialize;

/// Commits per page, GitHub's maximum.
pub const PER_PAGE: usize = 100;

/// The most pages of `main`'s commits read in one load.
pub const MAX_PAGES: usize = 5;

/// The most review lists read in one load, to stay well inside GitHub's 60
/// calls an hour without signing in. Rules already read are kept, so the
/// rest come on the next load.
pub const MAX_RULE_READS: usize = 10;

/// `main`'s commits since the start of `since` (`YYYY-MM-DD`), page `page`
/// (from 1).
#[must_use]
pub fn main_commits_url(since: &str, page: usize) -> String {
    format!(
        "https://api.github.com/repos/jimhillr/monorepo/commits?sha=main&since={since}T00%3A00%3A00Z&per_page={PER_PAGE}&page={page}"
    )
}

/// The reviews on PR `number`.
#[must_use]
pub fn reviews_url(number: u64) -> String {
    format!("https://api.github.com/repos/jimhillr/monorepo/pulls/{number}/reviews?per_page=100")
}

/// Whether a forge login is a machine (the reviewer, an agent, the gate or
/// a bot) rather than a person. A person's approval is the first pass, so
/// only PRs that no person approved need the second.
#[must_use]
pub fn is_machine(login: &str) -> bool {
    let login = login.trim().to_ascii_lowercase();
    login.ends_with("[bot]")
        || login.ends_with("-agt")
        || login.contains("-agt-")
        || login.starts_with("jimhillr-reviewer")
        || login.starts_with("jimhillr-gate")
        || login.starts_with("dependabot")
        || login.starts_with("service_account")
}

#[derive(Deserialize)]
struct CommitItem {
    commit: CommitBody,
}

#[derive(Deserialize)]
struct CommitBody {
    message: String,
}

/// The PR a landing commit names and the logins that approved it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Landing {
    pub number: u64,
    pub approvers: Vec<String>,
}

impl Landing {
    /// Approved, and only by machines.
    #[must_use]
    pub fn auto(&self) -> bool {
        !self.approvers.is_empty() && self.approvers.iter().all(|a| is_machine(a))
    }
}

/// Parse one page of [`main_commits_url`] into the gate's landings. A
/// commit without a GitHub `Merge-request:` trailer (a direct push, or a
/// merge from before the gate) is left out.
///
/// # Errors
///
/// When the JSON is not a list of commits.
pub fn parse_landings(json: &str) -> Result<Vec<Landing>, String> {
    let items: Vec<CommitItem> =
        serde_json::from_str(json).map_err(|e| format!("GitHub commits: {e}"))?;
    Ok(items
        .iter()
        .filter_map(|c| landing(&c.commit.message))
        .collect())
}

/// The landing a commit message records, from its trailers.
#[must_use]
pub fn landing(message: &str) -> Option<Landing> {
    let mut number = None;
    let mut approvers = Vec::new();
    for line in message.lines().map(str::trim) {
        if let Some(url) = line.strip_prefix("Merge-request:") {
            let url = url.trim();
            if let Some(n) = url
                .strip_prefix(crate::REPO_URL)
                .and_then(|rest| rest.strip_prefix("/pull/"))
                .and_then(|n| n.parse().ok())
            {
                number = Some(n);
            }
        } else if let Some(rest) = line.strip_prefix("Approved-by:") {
            // `Name <forge:login> at TIME`
            if let Some(login) = rest
                .split_once('<')
                .and_then(|(_, r)| r.split_once('>'))
                .map(|(inside, _)| inside.split_once(':').map_or(inside, |(_, l)| l))
            {
                approvers.push(login.trim().to_owned());
            }
        }
    }
    Some(Landing {
        number: number?,
        approvers,
    })
}

/// The PRs in `landings` that only machines approved, with their approvers.
#[must_use]
pub fn auto_approved(landings: &[Landing]) -> BTreeMap<u64, Vec<String>> {
    landings
        .iter()
        .filter(|l| l.auto())
        .map(|l| (l.number, l.approvers.clone()))
        .collect()
}

#[derive(Deserialize)]
struct Review {
    #[serde(default)]
    state: String,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    user: Option<ReviewUser>,
}

#[derive(Deserialize)]
struct ReviewUser {
    login: String,
}

/// The rule a machine approval names, from [`reviews_url`]'s list: the
/// latest approving review by a machine. `"no rule given"` when that
/// review names none, and `None` when no machine approved.
///
/// # Errors
///
/// When the JSON is not a list of reviews.
pub fn parse_rule(json: &str) -> Result<Option<String>, String> {
    let reviews: Vec<Review> =
        serde_json::from_str(json).map_err(|e| format!("GitHub reviews: {e}"))?;
    Ok(reviews
        .iter()
        .rev()
        .find(|r| r.state == "APPROVED" && r.user.as_ref().is_some_and(|u| is_machine(&u.login)))
        .map(|r| rule_of(r.body.as_deref().unwrap_or_default())))
}

/// The rule named in a reviewer's approval body: `` rule: `name` `` from the
/// reviewer App (forge/reviewer), `rules vN` from the reviewer account's
/// script (standards/scripts/auto-review.sh), else `"no rule given"`.
#[must_use]
pub fn rule_of(body: &str) -> String {
    if let Some(name) = body
        .split_once("rule: `")
        .and_then(|(_, r)| r.split_once('`'))
        .map(|(name, _)| name.trim())
        .filter(|n| !n.is_empty())
    {
        return name.to_owned();
    }
    if let Some(version) = body
        .split_once(" rules ")
        .and_then(|(_, r)| r.split_whitespace().next())
        .filter(|v| !v.starts_with('('))
    {
        return format!("auto-review {version}");
    }
    "no rule given".to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    const COMMITS: &str = r#"[
      {"commit":{"message":"forge: a reviewer approval (#12)\n\nMerge-request: https://github.com/jimhillr/monorepo/pull/12\nApproved-by: jimhillr-reviewer-app[bot] <github:jimhillr-reviewer-app[bot]> at 2026-12-05T10:00:00Z\nGate: #12 approved\nGate-run: lease 1"}},
      {"commit":{"message":"pane: Jim approved (#13)\n\nMerge-request: https://github.com/jimhillr/monorepo/pull/13\nApproved-by: jimhillr <github:jimhillr> at 2026-12-05T11:00:00Z\nApproved-by: jimhillr-reviewer <github:jimhillr-reviewer> at 2026-12-05T10:30:00Z"}},
      {"commit":{"message":"deps: bump (#14)\n\nMerge-request: https://github.com/jimhillr/monorepo/pull/14\nApproved-by: Jim's agent <github:jimhillr-agt> at 2026-12-05T12:00:00Z"}},
      {"commit":{"message":"a direct push"}},
      {"commit":{"message":"old merge (#9)\n\nMerge-request: https://github.com/jimhillr/monorepo/pull/9"}}
    ]"#;

    #[test]
    fn only_prs_no_person_approved_need_a_second_pass() -> Result<(), String> {
        let landings = parse_landings(COMMITS)?;
        assert_eq!(landings.len(), 4, "the direct push has no Merge-request");
        let auto = auto_approved(&landings);
        assert_eq!(auto.keys().copied().collect::<Vec<_>>(), vec![12, 14]);
        assert_eq!(auto[&12], vec!["jimhillr-reviewer-app[bot]".to_owned()]);
        assert_eq!(auto[&14], vec!["jimhillr-agt".to_owned()]);
        Ok(())
    }

    #[test]
    fn people_and_machines() {
        for machine in [
            "jimhillr-reviewer",
            "jimhillr-reviewer-app[bot]",
            "jimhillr-agt",
            "jimhillr-agt-app[bot]",
            "jimhillr-gate",
            "dependabot[bot]",
        ] {
            assert!(is_machine(machine), "{machine}");
        }
        for person in ["jimhillr", "jim.hill.r", "someone"] {
            assert!(!is_machine(person), "{person}");
        }
    }

    #[test]
    fn a_gitlab_merge_request_alone_is_not_a_github_pr() {
        let m = "x (!3)\n\nMerge-request: https://gitlab.com/jim.hill.r/monorepo/-/merge_requests/3\nApproved-by: Jim <gitlab:jim.hill.r> at T";
        assert_eq!(landing(m), None);
    }

    #[test]
    fn rules_from_both_reviewers() {
        assert_eq!(
            rule_of(
                "Approved by `jimhillr-reviewer-app` (rule: `dependabot-patch-minor`, v3): all checks green"
            ),
            "dependabot-patch-minor"
        );
        assert_eq!(
            rule_of("jimhillr-reviewer rules v2 (decision 0014): checks green on abc1234"),
            "auto-review v2"
        );
        assert_eq!(rule_of("LGTM"), "no rule given");
    }

    #[test]
    fn the_rule_comes_from_the_latest_machine_approval() -> Result<(), String> {
        let json = r#"[
          {"state":"APPROVED","body":"rule: `old`","user":{"login":"jimhillr-reviewer-app[bot]"}},
          {"state":"COMMENTED","body":"rule: `nope`","user":{"login":"jimhillr-reviewer-app[bot]"}},
          {"state":"APPROVED","body":"(rule: `product-plane-agent`, v1)","user":{"login":"jimhillr-reviewer-app[bot]"}},
          {"state":"APPROVED","body":"rule: `person`","user":{"login":"jimhillr"}}
        ]"#;
        assert_eq!(parse_rule(json)?, Some("product-plane-agent".to_owned()));
        assert_eq!(parse_rule("[]")?, None);
        Ok(())
    }

    #[test]
    fn urls() {
        assert!(
            main_commits_url("2026-12-05", 2).contains("sha=main&since=2026-12-05T00%3A00%3A00Z")
        );
        assert!(main_commits_url("2026-12-05", 2).ends_with("&page=2"));
        assert!(reviews_url(7).ends_with("/pulls/7/reviews?per_page=100"));
    }
}
