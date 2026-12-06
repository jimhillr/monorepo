//! GitHub pull requests land through GitLab (interim, Jim 2026-11-29:
//! "Lets use gitlab MRs only until our minutes run out then move over to
//! GitHub from there").
//!
//! GitLab stays the only writer of main and mirrors it to GitHub, so both
//! forges keep the same SHAs. A thread pushes its branch to both forges
//! (GitLab with `-o ci.skip`) and opens only the GitHub pull request; Jim
//! approves it there and GitHub Actions runs its checks. The merger then
//! opens a draft GitLab MR for the same branch (a draft starts no pipeline),
//! marks it ready, rebases it with `skip_ci` when main moved, squash-merges
//! it with the GitHub approval in its trailers, and closes the pull request
//! with the landed commit. One step per run, so every run fits in Workers
//! Free's 50 subrequests.
//!
//! This module is the pure part: which step comes next. Phase 3 of forge
//! plan 2026-11-two-forges-no-primary.md replaces the GitLab steps with a
//! coordinator lease; finding the pull request and closing it stay.

use serde::Deserialize;

use crate::coord::{Change, Seen, landing_message};

/// The bridge takes the coordinator's minute cron at minutes 2, 7, 12 and
/// so on, so it gets its own 50 subrequests.
#[must_use]
pub fn due(minute: u64) -> bool {
    minute % 5 == 2
}

/// The label on every GitLab MR the merger opens for a pull request.
pub const LABEL: &str = "github-pr";

/// Where a pull request's GitLab MR says it came from, in its description.
#[must_use]
pub fn marker(url: &str) -> String {
    format!("GitHub pull request: {url}")
}

/// A GitLab MR for the pull request's branch, as GitLab's list shows it.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct GlMr {
    pub iid: u64,
    #[serde(default)]
    pub state: String,
    #[serde(default)]
    pub draft: bool,
    #[serde(default)]
    pub sha: String,
    #[serde(default)]
    pub detailed_merge_status: String,
    #[serde(default)]
    pub has_conflicts: bool,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub labels: Vec<String>,
    #[serde(default)]
    pub squash_commit_sha: Option<String>,
    #[serde(default)]
    pub merge_commit_sha: Option<String>,
    #[serde(default)]
    pub web_url: String,
}

impl GlMr {
    fn ours(&self, pr_url: &str) -> bool {
        self.labels.iter().any(|l| l == LABEL)
            && self
                .description
                .as_deref()
                .is_some_and(|d| d.contains(&marker(pr_url)))
    }
}

/// The next step for one approved, green pull request.
#[derive(Debug, PartialEq, Eq)]
pub enum Step {
    Wait(String),
    /// Open a draft GitLab MR for the branch.
    Create,
    /// Take the MR out of draft (starts no pipeline).
    MarkReady(u64),
    /// Rebase onto main with `skip_ci`.
    Rebase(u64),
    /// Squash-merge exactly this head.
    Merge {
        iid: u64,
        sha: String,
    },
    /// It landed: comment on the pull request and close it.
    Close {
        sha: String,
        mr_url: String,
    },
}

/// Decide the next step.
///
/// - `seen`: the pull request, read by the coordinator's GitHub reader.
/// - `mrs`: GitLab MRs whose source branch is the pull request's, any state.
/// - `branch_head`: the branch's commit on GitLab, if it is there.
/// - `carries`: whether the open MR's head is the pull request's head, or a
///   GitLab rebase of it with the same patch (`decide::github_ci_heads`).
#[must_use]
pub fn next(seen: &Seen, mrs: &[GlMr], branch_head: Option<&str>, carries: bool) -> Step {
    if let Some(m) = mrs
        .iter()
        .find(|m| m.state == "merged" && m.ours(&seen.url))
    {
        let sha = m
            .squash_commit_sha
            .clone()
            .or_else(|| m.merge_commit_sha.clone())
            .unwrap_or_else(|| m.sha.clone());
        return Step::Close {
            sha,
            mr_url: m.web_url.clone(),
        };
    }
    if !seen.ready() {
        return Step::Wait("not approved on its head with green checks and gate rules".into());
    }
    let open: Vec<&GlMr> = mrs.iter().filter(|m| m.state == "opened").collect();
    let Some(m) = open.first() else {
        return match branch_head {
            None => {
                Step::Wait("the branch is not on GitLab: push it there too, with -o ci.skip".into())
            }
            Some(h) if h != seen.head_sha => Step::Wait(format!(
                "GitLab has the branch at {h}, GitHub at {}: push the same commit to both",
                seen.head_sha
            )),
            Some(_) => Step::Create,
        };
    };
    if open.len() > 1 {
        return Step::Wait("more than one open GitLab MR for this branch".into());
    }
    if !m.ours(&seen.url) {
        return Step::Wait(format!(
            "!{} is a GitLab MR for this branch that the merger did not open: land one or close the other",
            m.iid
        ));
    }
    if !carries {
        return Step::Wait(format!(
            "!{} is at {}, which is not the pull request's head {}",
            m.iid, m.sha, seen.head_sha
        ));
    }
    if m.draft {
        return Step::MarkReady(m.iid);
    }
    if m.has_conflicts {
        return Step::Wait(format!(
            "!{} conflicts with main: merge main into the pull request",
            m.iid
        ));
    }
    match m.detailed_merge_status.as_str() {
        "mergeable" => Step::Merge {
            iid: m.iid,
            sha: m.sha.clone(),
        },
        "need_rebase" => Step::Rebase(m.iid),
        s => Step::Wait(format!("!{} is {s}", m.iid)),
    }
}

/// The squash commit's message: the coordinator's landing message for the
/// pull request plus its GitLab MR, with the head commit's author kept as a
/// co-author (GitLab names the MR's opener, the gate, as the author).
#[must_use]
pub fn message(seen: &Seen, mr: &GlMr) -> String {
    let mut c = Change {
        head_sha: seen.head_sha.clone(),
        ..Change::default()
    };
    let mut pr = seen.clone();
    let who = format!("{} <{}>", seen.author_name, seen.author_email);
    if !seen.author_email.is_empty() && !pr.co_authors.contains(&who) {
        pr.co_authors.insert(0, who);
    }
    c.seen.insert("github".into(), pr);
    c.seen.insert(
        "gitlab".into(),
        Seen {
            forge: "gitlab".into(),
            reference: format!("!{}", mr.iid),
            url: mr.web_url.clone(),
            ..Seen::default()
        },
    );
    landing_message(
        &c,
        &format!(
            "forge merger, GitHub pull request via GitLab, on {}",
            seen.head_sha
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coord::Approval;

    const URL: &str = "https://github.com/jimhillr/monorepo/pull/7";

    fn pr() -> Seen {
        Seen {
            forge: "github".into(),
            reference: "#7".into(),
            url: URL.into(),
            title: "chores: a fix".into(),
            head_sha: "aaa".into(),
            author_name: "jimhillr-agt-app[bot]".into(),
            author_email: "agt@users.noreply.github.com".into(),
            approvals: vec![Approval {
                forge: "github".into(),
                login: "jimhillr".into(),
                name: "Jim".into(),
                at: "2026-11-29T22:00:00Z".into(),
            }],
            checks_ok: true,
            verdict: Ok("forge: dev change-reviewer".into()),
            co_authors: vec![],
            branch: String::new(),
            ..Seen::default()
        }
    }

    fn mr(state: &str, status: &str) -> GlMr {
        GlMr {
            iid: 90,
            state: state.into(),
            sha: "aaa".into(),
            detailed_merge_status: status.into(),
            description: Some(format!("Body\n\n{}", marker(URL))),
            labels: vec![LABEL.into()],
            web_url: "https://gitlab.com/jim.hill.r/monorepo/-/merge_requests/90".into(),
            ..GlMr::default()
        }
    }

    #[test]
    fn runs_every_five_minutes_off_the_merger_s_minutes() {
        let due: Vec<u64> = (0..15).filter(|m| due(*m)).collect();
        assert_eq!(due, [2, 7, 12]);
    }

    #[test]
    fn opens_an_mr_only_when_gitlab_has_the_same_commit() {
        assert_eq!(next(&pr(), &[], Some("aaa"), false), Step::Create);
        assert!(matches!(next(&pr(), &[], None, false), Step::Wait(w) if w.contains("ci.skip")));
        assert!(matches!(next(&pr(), &[], Some("bbb"), false), Step::Wait(w) if w.contains("bbb")));
    }

    #[test]
    fn walks_draft_rebase_merge_close() {
        let mut m = mr("opened", "draft_status");
        m.draft = true;
        assert_eq!(next(&pr(), &[m], Some("aaa"), true), Step::MarkReady(90));
        let m = mr("opened", "need_rebase");
        assert_eq!(next(&pr(), &[m], Some("aaa"), true), Step::Rebase(90));
        let mut m = mr("opened", "mergeable");
        m.sha = "ccc".into();
        assert_eq!(
            next(&pr(), &[m], Some("ccc"), true),
            Step::Merge {
                iid: 90,
                sha: "ccc".into()
            }
        );
        let mut m = mr("merged", "");
        m.squash_commit_sha = Some("ddd".into());
        assert!(matches!(next(&pr(), &[m], None, false), Step::Close { sha, .. } if sha == "ddd"));
    }

    #[test]
    fn a_landed_pull_request_closes_even_after_its_approval_goes() {
        let mut p = pr();
        p.approvals.clear();
        let mut m = mr("merged", "");
        m.merge_commit_sha = Some("eee".into());
        assert!(matches!(next(&p, &[m], None, false), Step::Close { sha, .. } if sha == "eee"));
    }

    #[test]
    fn waits_on_anything_it_did_not_open_or_cannot_match() {
        let mut p = pr();
        p.checks_ok = false;
        assert!(matches!(next(&p, &[], Some("aaa"), false), Step::Wait(_)));
        let mut m = mr("opened", "mergeable");
        m.labels.clear();
        assert!(
            matches!(next(&pr(), &[m], Some("aaa"), true), Step::Wait(w) if w.contains("did not open"))
        );
        let m = mr("opened", "mergeable");
        assert!(
            matches!(next(&pr(), &[m], Some("aaa"), false), Step::Wait(w) if w.contains("not the pull request's head"))
        );
        let mut m = mr("opened", "mergeable");
        m.has_conflicts = true;
        assert!(
            matches!(next(&pr(), &[m], Some("aaa"), true), Step::Wait(w) if w.contains("conflicts"))
        );
        // Someone else's merged MR for the branch is not a landing.
        let mut m = mr("merged", "");
        m.description = None;
        assert_eq!(next(&pr(), &[m], Some("aaa"), false), Step::Create);
    }

    #[test]
    fn the_message_names_both_forges_jims_approval_and_the_author() {
        let m = message(&pr(), &mr("opened", "mergeable"));
        assert!(m.starts_with("chores: a fix (#7, !90)\n\n"), "{m}");
        assert!(m.contains(&format!("Merge-request: {URL}")));
        assert!(
            m.contains("Merge-request: https://gitlab.com/jim.hill.r/monorepo/-/merge_requests/90")
        );
        assert!(m.contains("Approved-by: Jim <github:jimhillr> at 2026-11-29T22:00:00Z"));
        assert!(m.contains("Gate: forge: dev change-reviewer"));
        assert!(m.contains("Gate-run: forge merger, GitHub pull request via GitLab, on aaa"));
        assert!(m.contains("Co-authored-by: jimhillr-agt-app[bot] <agt@users.noreply.github.com>"));
    }
}
