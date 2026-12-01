//! Host-neutral merge request types. GitHub calls them pull requests; here
//! they are all MRs, numbered by the host's per-repo number (GitLab's iid).

use std::fmt::Write as _;

use serde::Serialize;

#[derive(Clone, Debug, Default)]
pub struct NewMr {
    pub title: String,
    pub body: String,
    pub source: String,
    pub target: String,
    pub draft: bool,
    pub labels: Vec<String>,
    /// Host logins, already resolved from people names.
    pub assignees: Vec<String>,
    pub reviewers: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub struct Update {
    pub title: Option<String>,
    pub body: Option<String>,
    /// `Some(true)` back to draft, `Some(false)` ready for review.
    pub draft: Option<bool>,
    pub add_labels: Vec<String>,
    pub remove_labels: Vec<String>,
    pub close: bool,
}

impl Update {
    pub fn is_empty(&self) -> bool {
        self.title.is_none()
            && self.body.is_none()
            && self.draft.is_none()
            && self.add_labels.is_empty()
            && self.remove_labels.is_empty()
            && !self.close
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MrRef {
    pub number: u64,
    pub url: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    Open,
    Closed,
    Merged,
}

/// The combined CI result on the head commit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Checks {
    /// Every check finished and passed.
    Passed,
    /// At least one check failed.
    Failed,
    /// Something is still queued or running (never green).
    Pending,
    /// No checks ran on the head commit.
    None,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Check {
    pub name: String,
    /// The host's own word: success, failed, running, ...
    pub status: String,
    pub url: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Status {
    pub host: String,
    pub number: u64,
    pub url: String,
    pub title: String,
    pub state: State,
    pub draft: bool,
    pub source: String,
    pub target: String,
    pub head: String,
    pub labels: Vec<String>,
    pub checks: Checks,
    /// Checks that failed or haven't finished; passed ones are left out.
    pub open_checks: Vec<Check>,
    /// Logins that approved the head commit.
    pub approved_by: Vec<String>,
    /// The host's merge state word (GitLab `detailed_merge_status`, GitHub
    /// `mergeable_state`), when it gives one.
    pub merge_state: Option<String>,
}

impl Checks {
    /// `None` (nothing left open) reads as passed.
    pub fn or_passed(self) -> Self {
        if self == Checks::None {
            Checks::Passed
        } else {
            self
        }
    }
}

/// Folds check results into one verdict: any failure fails, then anything
/// unfinished is pending.
pub fn combine(outcomes: &[Checks]) -> Checks {
    if outcomes.is_empty() {
        Checks::None
    } else if outcomes.contains(&Checks::Failed) {
        Checks::Failed
    } else if outcomes.contains(&Checks::Pending) {
        Checks::Pending
    } else {
        Checks::Passed
    }
}

pub fn render(s: &Status) -> String {
    let mut out = format!(
        "{} !{} {}\n  {}\n  state: {}{}  checks: {}  approved by: {}\n",
        s.host,
        s.number,
        s.title,
        s.url,
        match s.state {
            State::Open => "open",
            State::Closed => "closed",
            State::Merged => "merged",
        },
        if s.draft { " (draft)" } else { "" },
        match s.checks {
            Checks::Passed => "passed",
            Checks::Failed => "failed",
            Checks::Pending => "pending",
            Checks::None => "none",
        },
        if s.approved_by.is_empty() {
            "nobody".to_string()
        } else {
            s.approved_by.join(", ")
        }
    );
    let _ = writeln!(
        out,
        "  {} -> {} at {}",
        s.source,
        s.target,
        s.head.get(..12).unwrap_or(&s.head)
    );
    if let Some(m) = &s.merge_state {
        let _ = writeln!(out, "  merge state: {m}");
    }
    if !s.labels.is_empty() {
        let _ = writeln!(out, "  labels: {}", s.labels.join(", "));
    }
    for c in &s.open_checks {
        let _ = writeln!(
            out,
            "  - {} {}{}",
            c.status,
            c.name,
            c.url.as_ref().map_or_else(String::new, |u| format!(" {u}"))
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn combines_check_outcomes() {
        assert_eq!(combine(&[]), Checks::None);
        assert_eq!(combine(&[Checks::Passed, Checks::Passed]), Checks::Passed);
        assert_eq!(combine(&[Checks::Passed, Checks::Pending]), Checks::Pending);
        assert_eq!(combine(&[Checks::Pending, Checks::Failed]), Checks::Failed);
    }
}
