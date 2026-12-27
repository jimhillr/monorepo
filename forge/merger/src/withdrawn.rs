//! A change pulled back after its approval: moved to draft, closed, pushed
//! again or (on GitLab) unapproved. Moving a pull request to draft is how
//! agents and Jim take it back (forge/AGENTS.md), so it wins over an
//! approval the gate already read. 2026-12-13: #1576 landed as 8e3e2e6
//! about 70 seconds after it went back to draft.
//!
//! Two places look:
//!
//! 1. Every forge read names the open changes that can't land
//!    ([`github_drafts`], [`gitlab_not_up`]), and the coordinator forgets
//!    that forge's approval of them ([`crate::coord::State::observe`]).
//!    A read used to leave drafts out and say nothing of them, so a change
//!    once seen ready stayed in the line as a draft.
//! 2. Right before a landing writes the first main, each forge that
//!    approved the change is asked once more ([`github`], [`gitlab`]), for
//!    a change pulled back since the last read.
//!
//! Pure: [`crate::coord_glue`] and [`crate::land_glue`] read the forges.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The most merge requests one GitLab list call answers. A full list may
/// have left some out.
pub const GITLAB_PAGE: usize = 100;

/// One forge's pull request or MR that no longer stands, in a landing's
/// report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Withdrawn {
    pub forge: String,
    /// Such as "#12 is a draft".
    pub why: String,
}

fn text<'a>(v: &'a Value, at: &str) -> Option<&'a str> {
    v.pointer(at).and_then(Value::as_str)
}

fn is_draft(v: &Value) -> bool {
    v["draft"].as_bool() == Some(true)
}

/// Heads of the open GitHub pull requests in `pulls` that are drafts,
/// except one that another pull request offers out of draft.
#[must_use]
pub fn github_drafts(pulls: &[Value]) -> Vec<String> {
    let heads = |draft: bool| {
        pulls
            .iter()
            .filter(move |p| is_draft(p) == draft)
            .filter_map(|p| text(p, "/head/sha"))
    };
    heads(true)
        .filter(|h| !heads(false).any(|r| r == *h))
        .map(str::to_string)
        .collect()
}

/// Heads of the open GitLab MRs in `open` that can't land: not in
/// `approved`, GitLab's list of the approved ones out of draft. When that
/// list is full it may have left some out, so then only drafts count.
#[must_use]
pub fn gitlab_not_up(open: &[Value], approved: &[Value]) -> Vec<String> {
    let full = approved.len() >= GITLAB_PAGE;
    open.iter()
        .filter(|m| !full || is_draft(m))
        .filter_map(|m| text(m, "/sha"))
        .filter(|h| !approved.iter().any(|a| text(a, "/sha") == Some(*h)))
        .map(str::to_string)
        .collect()
}

/// Whether a pull request or MR still offers `head`, as its forge says now:
/// `Ok(None)` when it does, `Ok(Some(why))` when it was pulled back.
fn standing(
    reference: &str,
    pr: &Value,
    open: &str,
    now: Option<&str>,
    head: &str,
) -> Result<Option<String>, String> {
    let (Some(state), Some(draft), Some(now)) = (text(pr, "/state"), pr["draft"].as_bool(), now)
    else {
        return Err(format!("{reference} can't be read"));
    };
    Ok(if state != open {
        Some(format!("{reference} is {state}"))
    } else if draft {
        Some(format!("{reference} is a draft"))
    } else if now != head {
        Some(format!("{reference} has a newer head, {now}"))
    } else {
        None
    })
}

/// [`standing`] for a GitHub pull request (`GET pulls/{number}`).
///
/// # Errors
///
/// The answer isn't a pull request.
pub fn github(reference: &str, pr: &Value, head: &str) -> Result<Option<String>, String> {
    standing(reference, pr, "open", text(pr, "/head/sha"), head)
}

/// [`standing`] for a GitLab MR (`GET merge_requests/{iid}`).
///
/// # Errors
///
/// The answer isn't an MR.
pub fn gitlab(reference: &str, mr: &Value, head: &str) -> Result<Option<String>, String> {
    standing(reference, mr, "opened", text(mr, "/sha"), head)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn pull(head: &str, draft: bool) -> Value {
        json!({ "state": "open", "draft": draft, "head": { "sha": head } })
    }

    fn mr(head: &str, draft: bool) -> Value {
        json!({ "state": "opened", "draft": draft, "sha": head })
    }

    #[test]
    fn a_github_read_names_its_drafts() {
        let pulls = [pull("h1", true), pull("h2", false), pull("h3", true)];
        assert_eq!(github_drafts(&pulls), ["h1", "h3"]);
        // The same commit offered out of draft in another pull request.
        assert!(github_drafts(&[pull("h1", true), pull("h1", false)]).is_empty());
    }

    #[test]
    fn a_gitlab_read_names_what_is_not_approved_or_a_draft() {
        let open = [mr("h1", true), mr("h2", false), mr("h3", false)];
        assert_eq!(gitlab_not_up(&open, &[mr("h2", false)]), ["h1", "h3"]);
        // A full list may have left h3 out: only the draft is sure.
        let full: Vec<Value> = (0..GITLAB_PAGE)
            .map(|i| mr(&format!("a{i}"), false))
            .collect();
        assert_eq!(gitlab_not_up(&open, &full), ["h1"]);
    }

    #[test]
    fn only_an_open_change_out_of_draft_at_its_head_stands() {
        assert_eq!(github("#12", &pull("h1", false), "h1"), Ok(None));
        assert_eq!(
            github("#12", &pull("h1", true), "h1"),
            Ok(Some("#12 is a draft".into()))
        );
        assert_eq!(
            github("#12", &pull("h2", false), "h1"),
            Ok(Some("#12 has a newer head, h2".into()))
        );
        let mut closed = pull("h1", false);
        closed["state"] = "closed".into();
        assert_eq!(
            github("#12", &closed, "h1"),
            Ok(Some("#12 is closed".into()))
        );
        assert_eq!(gitlab("!7", &mr("h1", false), "h1"), Ok(None));
        assert_eq!(
            gitlab("!7", &mr("h1", true), "h1"),
            Ok(Some("!7 is a draft".into()))
        );
    }

    #[test]
    fn an_answer_that_leaves_something_out_never_stands() {
        for gone in ["state", "draft", "head"] {
            let mut p = pull("h1", false);
            p.as_object_mut().unwrap().remove(gone);
            assert!(github("#12", &p, "h1").is_err(), "{gone}");
        }
        assert!(gitlab("!7", &json!({ "message": "401" }), "h1").is_err());
    }
}
