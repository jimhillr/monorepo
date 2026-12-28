//! Outstanding work: how many open issue files each project has, split into
//! product work and other work, so Jim sees the whole backlog at a glance.
//!
//! The snapshot counts the issue files at build time ([`Backlog::build`]);
//! the web app only shows the result. It is phase 0 of the work
//! prioritization plan (`genai/docs/plans/2026-12-work-prioritization.md`):
//! counts and a rough weeks-of-usage floor, before usage percentages exist.

use serde::{Deserialize, Serialize};

use crate::{ProjectStatus, WorkItem, WorkKind, WorkSource};

/// Threads a full week of Claude usage buys, until it is measured (the work
/// prioritization plan, section 4: "Until a week of data exists it uses 60").
pub const THREADS_A_WEEK: u32 = 60;

/// The tag that keeps an issue from being picked by agents.
pub const HELD_TAG: &str = "agent-ignore";

/// The project name used for the root `issues/` folder.
pub const REPO_WIDE: &str = "repo-wide";

/// The two halves Jim splits agent effort between (Jim, 2026-12-05: "50/50
/// split for product work versus other work").
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Half {
    Product,
    #[default]
    Other,
}

impl Half {
    /// The heading shown for the half.
    pub fn label(self) -> &'static str {
        match self {
            Self::Product => "Product work",
            Self::Other => "Other work",
        }
    }
}

/// One project's open issue files. `open` counts every agent issue file
/// (`todo` and `fix`); the others are subsets of it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BacklogRow {
    /// The top-level folder, or [`REPO_WIDE`] for the root `issues/`.
    pub project: String,
    pub half: Half,
    pub status: ProjectStatus,
    pub open: u32,
    /// `priority: priority` issues, and `priority: user-hazard` ones.
    pub priority: u32,
    /// `kind: fix` issues.
    pub fixes: u32,
    /// Issues tagged [`HELD_TAG`], which agents never pick.
    pub held: u32,
    /// The oldest `added` date, `YYYY-MM-DD`.
    #[serde(default)]
    pub oldest: Option<String>,
}

impl BacklogRow {
    /// Issues an agent could pick now: open and not held.
    pub fn workable(&self) -> u32 {
        self.open.saturating_sub(self.held)
    }
}

/// Totals over a set of rows.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Totals {
    pub projects: u32,
    pub open: u32,
    pub priority: u32,
    pub fixes: u32,
    pub held: u32,
}

impl Totals {
    pub fn workable(&self) -> u32 {
        self.open.saturating_sub(self.held)
    }

    /// Weeks of all Claude usage the workable issues take at one thread
    /// each: a floor, since it counts only work already written down.
    pub fn weeks(&self, threads_a_week: u32) -> f64 {
        if threads_a_week == 0 {
            return 0.0;
        }
        f64::from(self.workable()) / f64::from(threads_a_week)
    }
}

/// Every project with open issue files, product work first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Backlog {
    pub rows: Vec<BacklogRow>,
    /// Open tasks in `issues/human/`, which only a person can do.
    #[serde(default)]
    pub human: u32,
    /// The rate behind the weeks estimate.
    #[serde(default = "default_threads")]
    pub threads_a_week: u32,
}

fn default_threads() -> u32 {
    THREADS_A_WEEK
}

impl Default for Backlog {
    fn default() -> Self {
        Self {
            rows: Vec::new(),
            human: 0,
            threads_a_week: THREADS_A_WEEK,
        }
    }
}

/// The top-level folder an issue file belongs to: `bear_down` for
/// `bear_down/issues/x.md`, [`REPO_WIDE`] for `issues/x.md`.
pub fn top_level(file: &str) -> &str {
    match file.split_once('/') {
        Some(("issues", _)) | None => REPO_WIDE,
        Some((top, _)) => top,
    }
}

fn rank(status: ProjectStatus) -> u8 {
    match status {
        ProjectStatus::Priority => 0,
        ProjectStatus::Active => 1,
        ProjectStatus::OnHold => 2,
    }
}

impl Backlog {
    /// Count the issue files in `items` (code comments are left out) by
    /// top-level folder. `half` and `status` say where each folder stands.
    pub fn build(
        items: &[WorkItem],
        human: usize,
        half: impl Fn(&str) -> Half,
        status: impl Fn(&str) -> ProjectStatus,
    ) -> Self {
        let mut rows: Vec<BacklogRow> = Vec::new();
        for item in items.iter().filter(|i| i.source == WorkSource::IssuesFile) {
            let project = top_level(&item.file);
            let at = match rows.iter().position(|r| r.project == project) {
                Some(at) => at,
                None => {
                    rows.push(BacklogRow {
                        project: project.to_owned(),
                        half: half(project),
                        status: status(project),
                        ..BacklogRow::default()
                    });
                    rows.len() - 1
                }
            };
            let row = &mut rows[at];
            row.open += 1;
            row.priority += u32::from(matches!(
                item.section.as_deref(),
                Some("Priority Issues" | crate::USER_HAZARD)
            ));
            row.fixes += u32::from(item.kind == WorkKind::Fix);
            row.held += u32::from(item.tags.iter().any(|t| t == HELD_TAG));
            if let Some(added) = &item.added
                && row.oldest.as_ref().is_none_or(|o| added < o)
            {
                row.oldest = Some(added.clone());
            }
        }
        rows.sort_by(|a, b| {
            (
                a.half,
                rank(a.status),
                std::cmp::Reverse(a.workable()),
                &a.project,
            )
                .cmp(&(
                    b.half,
                    rank(b.status),
                    std::cmp::Reverse(b.workable()),
                    &b.project,
                ))
        });
        Self {
            rows,
            human: u32::try_from(human).unwrap_or(u32::MAX),
            threads_a_week: THREADS_A_WEEK,
        }
    }

    /// The rows of one half, or all of them.
    pub fn rows_in(&self, half: Option<Half>) -> impl Iterator<Item = &BacklogRow> {
        self.rows
            .iter()
            .filter(move |r| half.is_none_or(|h| r.half == h))
    }

    /// Totals for one half, or for everything.
    pub fn totals(&self, half: Option<Half>) -> Totals {
        self.rows_in(half).fold(Totals::default(), |t, r| Totals {
            projects: t.projects + 1,
            open: t.open + r.open,
            priority: t.priority + r.priority,
            fixes: t.fixes + r.fixes,
            held: t.held + r.held,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_user_hazard_counts_as_priority() {
        let mut hazard = item("pane/issues/h.md", WorkKind::Fix, true, &[], "2026-12-01");
        hazard.section = Some(crate::USER_HAZARD.into());
        let b = Backlog::build(&[hazard], 0, half, status);
        assert_eq!((b.rows[0].open, b.rows[0].priority), (1, 1));
    }

    fn item(file: &str, kind: WorkKind, priority: bool, tags: &[&str], added: &str) -> WorkItem {
        WorkItem {
            kind,
            text: "x".into(),
            project: None,
            file: file.into(),
            line: 1,
            source: WorkSource::IssuesFile,
            section: Some(
                if priority {
                    "Priority Issues"
                } else {
                    "Backlog"
                }
                .into(),
            ),
            epic: None,
            tags: tags.iter().map(|t| (*t).to_owned()).collect(),
            added: Some(added.into()),
        }
    }

    fn half(p: &str) -> Half {
        if p == "bear_down" || p == "luggage" {
            Half::Product
        } else {
            Half::Other
        }
    }

    fn status(p: &str) -> ProjectStatus {
        match p {
            "bear_down" => ProjectStatus::Priority,
            "luggage" => ProjectStatus::OnHold,
            _ => ProjectStatus::Active,
        }
    }

    fn sample() -> Backlog {
        let mut comment = item("pane/src/a.rs", WorkKind::Todo, false, &[], "2026-01-01");
        comment.source = WorkSource::CodeComment;
        let items = vec![
            item("issues/a.md", WorkKind::Todo, true, &[], "2026-12-01"),
            item("pane/issues/a.md", WorkKind::Fix, true, &[], "2026-11-20"),
            item(
                "pane/issues/b.md",
                WorkKind::Todo,
                false,
                &[HELD_TAG],
                "2026-11-10",
            ),
            item(
                "luggage/issues/a.md",
                WorkKind::Todo,
                false,
                &[],
                "2026-11-01",
            ),
            item(
                "bear_down/issues/a.md",
                WorkKind::Todo,
                true,
                &[],
                "2026-12-05",
            ),
            item(
                "bear_down/web/issues/b.md",
                WorkKind::Fix,
                false,
                &[],
                "2026-12-04",
            ),
            comment,
        ];
        Backlog::build(&items, 3, half, status)
    }

    #[test]
    fn top_level_folder_of_an_issue_file() {
        assert_eq!(top_level("bear_down/web/issues/x.md"), "bear_down");
        assert_eq!(top_level("issues/x.md"), REPO_WIDE);
    }

    #[test]
    fn counts_issue_files_by_project_and_leaves_out_comments() {
        let b = sample();
        let order: Vec<_> = b.rows.iter().map(|r| r.project.as_str()).collect();
        // Product first, then by status, then most workable.
        assert_eq!(order, ["bear_down", "luggage", "pane", "repo-wide"]);
        let pane = &b.rows[2];
        assert_eq!(
            (pane.open, pane.priority, pane.fixes, pane.held),
            (2, 1, 1, 1)
        );
        assert_eq!(pane.workable(), 1);
        assert_eq!(pane.oldest.as_deref(), Some("2026-11-10"));
        assert_eq!(b.rows[0].oldest.as_deref(), Some("2026-12-04"));
        assert_eq!(b.human, 3);
    }

    #[test]
    fn totals_per_half_and_weeks() {
        let b = sample();
        let product = b.totals(Some(Half::Product));
        assert_eq!(
            (product.projects, product.open, product.workable()),
            (2, 3, 3)
        );
        let all = b.totals(None);
        assert_eq!(
            (all.projects, all.open, all.held, all.workable()),
            (4, 6, 1, 5)
        );
        assert!((all.weeks(5) - 1.0).abs() < f64::EPSILON);
        assert!(all.weeks(0).abs() < f64::EPSILON);
    }

    #[test]
    fn reads_an_older_snapshot_without_the_rate() {
        let b: Backlog = serde_json::from_str(r#"{"rows":[]}"#).unwrap_or_else(|_| Backlog {
            threads_a_week: 0,
            ..Backlog::default()
        });
        assert_eq!(b.threads_a_week, THREADS_A_WEEK);
    }
}
