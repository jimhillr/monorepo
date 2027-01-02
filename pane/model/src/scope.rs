//! The scope every pane page is read in: some planes, some projects, or
//! everything (pane decision 0007; Jim, 2026-12-26: "Every dashboard, every
//! page, every list should be filterable by one or many projects as well as
//! by plane. The main landing view should be a roll-up of everything").
//!
//! A scope narrows a [`Snapshot`] to the projects it names, so every page
//! that reads the snapshot shows, counts and sums only those, with no
//! filter code of its own. An empty scope is everything: the roll-up.
//!
//! Projects here are top-level folders (`bear_down`, not `bear_down/web`):
//! a sub-project is in its top-level project's scope. What belongs to no
//! project (a root file, a human task or a health check that names none)
//! belongs to [`REPO_WIDE`], which is in the dev plane as the root plane is
//! (`standards/docs/planes.md`).

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::Snapshot;
pub use crate::backlog::REPO_WIDE;

/// Every plane, in the order pane lists them.
pub const PLANES: [&str; 3] = ["dev", "shared", "product"];

/// The plane of a project that names none, and of [`REPO_WIDE`].
pub const ROOT_PLANE: &str = "dev";

/// The label pane shows for a plane.
#[must_use]
pub fn plane_label(plane: &str) -> &str {
    match plane {
        "dev" => "Dev",
        "shared" => "Shared",
        "product" => "Product",
        other => other,
    }
}

/// The top-level folder of a project path: `pane` for `pane/web`.
#[must_use]
pub fn top_level(path: &str) -> &str {
    path.split('/').next().unwrap_or(path)
}

/// The top-level project an item belongs to, [`REPO_WIDE`] when it has none.
#[must_use]
pub fn owner(project: Option<&str>) -> &str {
    project.map_or(REPO_WIDE, top_level)
}

/// One thing the filter offers: a top-level project, or [`REPO_WIDE`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Choice {
    pub name: String,
    pub plane: String,
}

/// Every choice the snapshot has: its top-level projects by name, then
/// [`REPO_WIDE`].
#[must_use]
pub fn choices(snapshot: &Snapshot) -> Vec<Choice> {
    let mut planes: BTreeMap<&str, &str> = BTreeMap::new();
    for p in &snapshot.projects {
        let top = top_level(&p.path);
        let plane = p.plane.as_deref().unwrap_or(ROOT_PLANE);
        // The top-level entry itself decides; a sub-project only fills in.
        if p.path == top {
            planes.insert(top, plane);
        } else {
            planes.entry(top).or_insert(plane);
        }
    }
    let mut all: Vec<Choice> = planes
        .into_iter()
        .map(|(name, plane)| Choice {
            name: name.to_owned(),
            plane: plane.to_owned(),
        })
        .collect();
    all.push(Choice {
        name: REPO_WIDE.to_owned(),
        plane: ROOT_PLANE.to_owned(),
    });
    all
}

/// The planes and projects pane is showing. Empty sets mean all of them.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Scope {
    #[serde(default)]
    pub planes: BTreeSet<String>,
    #[serde(default)]
    pub projects: BTreeSet<String>,
}

impl Scope {
    /// Whether nothing is narrowed: the roll-up of everything.
    #[must_use]
    pub fn is_all(&self) -> bool {
        self.planes.is_empty() && self.projects.is_empty()
    }

    /// Whether a project in `plane` is shown.
    #[must_use]
    pub fn has(&self, name: &str, plane: &str) -> bool {
        (self.planes.is_empty() || self.planes.contains(plane))
            && (self.projects.is_empty() || self.projects.contains(name))
    }

    /// Add `plane` to the planes shown, or take it out. Chosen projects
    /// outside the planes left are dropped, so the scope is never empty by
    /// accident.
    pub fn toggle_plane(&mut self, plane: &str, choices: &[Choice]) {
        if !self.planes.remove(plane) {
            self.planes.insert(plane.to_owned());
        }
        if !self.planes.is_empty() {
            let planes = &self.planes;
            self.projects.retain(|name| {
                choices
                    .iter()
                    .any(|c| &c.name == name && planes.contains(&c.plane))
            });
        }
    }

    /// Add `project` to the projects shown, or take it out.
    pub fn toggle_project(&mut self, project: &str) {
        if !self.projects.remove(project) {
            self.projects.insert(project.to_owned());
        }
    }

    /// The names shown, out of `choices`.
    #[must_use]
    pub fn shown<'a>(&self, choices: &'a [Choice]) -> BTreeSet<&'a str> {
        choices
            .iter()
            .filter(|c| self.has(&c.name, &c.plane))
            .map(|c| c.name.as_str())
            .collect()
    }

    /// What the scope is, in words: `All projects`, `Product plane`,
    /// `bear_down`, `3 projects`, `2 projects in the dev plane`.
    #[must_use]
    pub fn describe(&self, choices: &[Choice]) -> String {
        if self.is_all() {
            return "All projects".to_owned();
        }
        let planes = match self.planes.len() {
            0 => None,
            _ => Some(
                PLANES
                    .iter()
                    .filter(|p| self.planes.contains(**p))
                    .map(|p| plane_label(p).to_lowercase())
                    .collect::<Vec<_>>()
                    .join(" and "),
            ),
        };
        let plural = if self.planes.len() == 1 { "" } else { "s" };
        if self.projects.is_empty() {
            let planes = planes.unwrap_or_default();
            let mut text = format!("{planes} plane{plural}");
            if let Some(first) = text.get(..1).map(str::to_uppercase) {
                text.replace_range(..1, &first);
            }
            return text;
        }
        let shown = self.shown(choices);
        let projects = match shown.len() {
            1 => shown.iter().next().map_or(String::new(), |n| label(n)),
            n => format!("{n} projects"),
        };
        match planes {
            Some(planes) if shown.len() != 1 => {
                format!("{projects} in the {planes} plane{plural}")
            }
            _ => projects,
        }
    }

    /// `snapshot` with only what the scope shows, so counts and sums made
    /// from it are the scope's. Everything when the scope is all.
    ///
    /// Left whole on purpose: `priorities` (its page writes the whole file
    /// back), `thresholds`, `landed` ([`Scope::pulls`] reads it), the
    /// scale levels (priced for the suite;
    /// [`crate::scale::ScalePage::shown_cents`] is the scope's part), the
    /// account-wide limits' ceilings and the resource sweep's notes.
    #[must_use]
    pub fn apply(&self, snapshot: &Snapshot) -> Snapshot {
        if self.is_all() {
            return snapshot.clone();
        }
        let choices = choices(snapshot);
        let shown = self.shown(&choices);
        let keep = |project: Option<&str>| shown.contains(owner(project));
        let repo_wide = shown.contains(REPO_WIDE);
        let mut s = snapshot.clone();

        s.projects.retain(|p| keep(Some(&p.path)));
        s.work_items.retain(|i| keep(i.project.as_deref()));
        s.deliverables.retain(|d| keep(d.project.as_deref()));
        s.reviews.retain(|r| keep(Some(&r.project)));
        s.retros.retain(|r| keep(r.project.as_deref()));
        s.human_issues.retain(|h| keep(h.project.as_deref()));
        if !repo_wide {
            // A setting belongs to no project.
            s.settings.clear();
        }
        s.backlog.human = u32::try_from(s.human_issues.len()).unwrap_or(u32::MAX);
        for domain in &mut s.repo_health.domain {
            domain.row.retain(|r| keep(r.project.as_deref()));
        }
        s.repo_health.domain.retain(|d| !d.row.is_empty());

        s.costs.projects.retain(|c| keep(Some(&c.project)));
        for month in &mut s.costs.history {
            month.projects.retain(|m| keep(Some(&m.project)));
        }
        for usage in &mut s.costs.account {
            usage.by_project.retain(|a| keep(Some(&a.project)));
            usage.expected = usage
                .by_project
                .iter()
                .fold(0, |sum, a| sum.saturating_add(a.amount));
        }
        for budget in &mut s.costs.budgets {
            budget.by_project.retain(|a| keep(Some(&a.project)));
            budget.spend_cents = budget
                .by_project
                .iter()
                .fold(0, |sum, a| sum.saturating_add(a.amount));
        }

        if let Some(audit) = &mut s.audit {
            audit.findings.retain(|f| keep(f.project.as_deref()));
        }
        if let Some(requirements) = &mut s.requirements {
            requirements.projects.retain(|p| keep(Some(&p.project)));
        }
        s.backlog.rows.retain(|r| keep(Some(&r.project)));
        s.resources.rows.retain(|r| {
            if r.projects.is_empty() {
                repo_wide
            } else {
                r.projects.iter().any(|p| keep(Some(p)))
            }
        });
        s.scale.products.retain(|p| keep(Some(&p.project)));
        s.scale.services.retain(|p| keep(Some(&p.project)));
        s.scale.not_yet.retain(|(project, _)| keep(Some(project)));
        s
    }
}

/// The name pane shows for a choice: the folder, or `Repo-wide`.
#[must_use]
pub fn label(name: &str) -> String {
    if name == REPO_WIDE {
        "Repo-wide".to_owned()
    } else {
        name.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backlog::BacklogRow;
    use crate::costs::{ProjectAmount, VendorBudget};
    use crate::repo_health::{Domain, Row};
    use crate::{HumanIssue, Project, ProjectStatus, WorkItem, WorkKind, WorkSource};

    fn project(path: &str, plane: Option<&str>) -> Project {
        Project {
            path: path.into(),
            kind: "rust".into(),
            deploy_url: None,
            summary: None,
            status: ProjectStatus::Active,
            plane: plane.map(str::to_owned),
        }
    }

    fn todo(project: Option<&str>) -> WorkItem {
        WorkItem {
            kind: WorkKind::Todo,
            text: "Do it.".into(),
            project: project.map(str::to_owned),
            file: "x.md".into(),
            line: 1,
            source: WorkSource::IssuesFile,
            section: None,
            epic: None,
            tags: vec![],
            added: None,
        }
    }

    fn human(project: Option<&str>) -> HumanIssue {
        HumanIssue {
            id: None,
            project: project.map(str::to_owned),
            low_priority: false,
            blocked: None,
            on_hold: None,
            title: None,
            text: "Sign up.".into(),
            file: "issues/human/x.md".into(),
            line: 1,
            added: None,
            unblocks: None,
            why: None,
            runbook: None,
        }
    }

    fn check(area: &str, project: Option<&str>) -> Row {
        Row {
            area: area.into(),
            project: project.map(str::to_owned),
            runs: "Daily".into(),
            checks: "c".into(),
            red: "r".into(),
            pane: None,
            service: None,
            job: vec![],
            review: None,
            by_hand: None,
            badge: vec![],
        }
    }

    fn snapshot() -> Snapshot {
        let mut s = Snapshot::new("abc", "2026-12-26T12:00:00Z");
        s.projects = vec![
            project("bear_down", Some("product")),
            project("bear_down/web", Some("product")),
            project("pane", Some("dev")),
            project("auth_sdk", Some("shared")),
            project("old", None),
        ];
        s.work_items = vec![
            todo(Some("bear_down/web")),
            todo(Some("pane")),
            todo(Some("auth_sdk")),
            todo(None),
        ];
        s.human_issues = vec![human(None), human(Some("bear_down")), human(Some("pane"))];
        s.backlog.human = 3;
        s.repo_health.domain = vec![
            Domain {
                name: "Build".into(),
                summary: "s".into(),
                row: vec![
                    check("Main CI", None),
                    check("Pane redeploy", Some("pane")),
                    check("Game day", Some("bear_down")),
                ],
            },
            Domain {
                name: "Data".into(),
                summary: "s".into(),
                row: vec![check("Bear Down live", Some("bear_down"))],
            },
        ];
        s.backlog.rows = ["bear_down", "pane", REPO_WIDE]
            .into_iter()
            .map(|p| BacklogRow {
                project: p.into(),
                open: 2,
                ..BacklogRow::default()
            })
            .collect();
        s.costs.budgets.push(VendorBudget {
            vendor: "Cloudflare".into(),
            ring: "Adopt".into(),
            budget_cents: 1000,
            spend_cents: 700,
            by_project: vec![
                ProjectAmount {
                    project: "bear_down".into(),
                    amount: 500,
                },
                ProjectAmount {
                    project: "pane".into(),
                    amount: 200,
                },
            ],
        });
        s
    }

    fn scope(planes: &[&str], projects: &[&str]) -> Scope {
        Scope {
            planes: planes.iter().map(|p| (*p).to_owned()).collect(),
            projects: projects.iter().map(|p| (*p).to_owned()).collect(),
        }
    }

    #[test]
    fn choices_are_top_level_projects_then_repo_wide() {
        let all = choices(&snapshot());
        let names: Vec<(&str, &str)> = all
            .iter()
            .map(|c| (c.name.as_str(), c.plane.as_str()))
            .collect();
        assert_eq!(
            names,
            [
                ("auth_sdk", "shared"),
                ("bear_down", "product"),
                ("old", "dev"),
                ("pane", "dev"),
                (REPO_WIDE, "dev"),
            ]
        );
    }

    #[test]
    fn an_empty_scope_is_everything() {
        let s = snapshot();
        assert!(Scope::default().is_all());
        assert_eq!(Scope::default().apply(&s), s);
    }

    #[test]
    fn a_project_scope_keeps_its_sub_projects_and_drops_the_rest() {
        let s = scope(&[], &["bear_down"]).apply(&snapshot());
        let paths: Vec<&str> = s.projects.iter().map(|p| p.path.as_str()).collect();
        assert_eq!(paths, ["bear_down", "bear_down/web"]);
        assert_eq!(s.work_items.len(), 1);
        assert_eq!(s.human_issues, [human(Some("bear_down"))]);
        assert_eq!(s.backlog.human, 1);
        assert_eq!(s.backlog.totals(None).open, 2);
        assert_eq!(s.costs.budgets[0].spend_cents, 500);
    }

    #[test]
    fn a_plane_scope_takes_repo_wide_with_the_dev_plane() {
        let dev = scope(&["dev"], &[]).apply(&snapshot());
        let paths: Vec<&str> = dev.projects.iter().map(|p| p.path.as_str()).collect();
        assert_eq!(paths, ["pane", "old"]);
        assert_eq!(dev.work_items.len(), 2);
        assert_eq!(dev.human_issues, [human(None), human(Some("pane"))]);
        assert_eq!(dev.backlog.human, 2);
        assert_eq!(dev.backlog.totals(None).open, 4);

        let product = scope(&["product"], &[]).apply(&snapshot());
        assert_eq!(product.work_items.len(), 1);
        assert_eq!(product.human_issues, [human(Some("bear_down"))]);
    }

    #[test]
    fn a_scope_keeps_the_human_tasks_of_its_projects() {
        let kept = |projects: &[&str]| {
            let s = scope(&[], projects).apply(&snapshot());
            assert_eq!(s.backlog.human as usize, s.human_issues.len());
            s.human_issues
        };
        assert_eq!(kept(&["pane"]), [human(Some("pane"))]);
        assert_eq!(kept(&["auth_sdk"]), []);
        // One that names no project is Repo-wide.
        assert_eq!(kept(&[REPO_WIDE]), [human(None)]);
    }

    #[test]
    fn settings_made_by_hand_show_only_with_repo_wide() {
        let mut s = snapshot();
        s.settings = vec![crate::settings::Setting::default()];
        let kept = |projects: &[&str]| scope(&[], projects).apply(&s).settings.len();
        assert_eq!((kept(&["pane"]), kept(&["pane", REPO_WIDE])), (0, 1));
    }

    #[test]
    fn a_scope_keeps_the_health_checks_of_its_projects() {
        let kept = |planes: &[&str], projects: &[&str]| -> Vec<(String, Vec<String>)> {
            scope(planes, projects)
                .apply(&snapshot())
                .repo_health
                .domain
                .into_iter()
                .map(|d| (d.name, d.row.into_iter().map(|r| r.area).collect()))
                .collect()
        };
        let build = |areas: &[&str]| {
            (
                "Build".to_owned(),
                areas.iter().map(|a| (*a).to_owned()).collect::<Vec<_>>(),
            )
        };
        let live = ("Data".to_owned(), vec!["Bear Down live".to_owned()]);
        assert_eq!(kept(&[], &["bear_down"]), [build(&["Game day"]), live]);
        // A domain with nothing left to show goes too.
        assert_eq!(kept(&[], &["pane"]), [build(&["Pane redeploy"])]);
        assert_eq!(kept(&[], &["auth_sdk"]), []);
        // One that names no project is Repo-wide, in the dev plane.
        assert_eq!(kept(&[], &[REPO_WIDE]), [build(&["Main CI"])]);
        assert_eq!(kept(&["dev"], &[]), [build(&["Main CI", "Pane redeploy"])]);
    }

    #[test]
    fn planes_and_projects_narrow_together() {
        let none = scope(&["product"], &["pane"]).apply(&snapshot());
        assert!(none.projects.is_empty());
        let one = scope(&["product", "dev"], &["pane"]).apply(&snapshot());
        assert_eq!(one.projects.len(), 1);
    }

    #[test]
    fn choosing_a_plane_drops_projects_outside_it() {
        let all = choices(&snapshot());
        let mut s = scope(&[], &["pane", "bear_down"]);
        s.toggle_plane("product", &all);
        assert_eq!(s, scope(&["product"], &["bear_down"]));
        s.toggle_plane("product", &all);
        assert_eq!(s, scope(&[], &["bear_down"]));
        s.toggle_project("bear_down");
        assert!(s.is_all());
    }

    #[test]
    fn describes_itself() {
        let all = choices(&snapshot());
        let say = |planes: &[&str], projects: &[&str]| scope(planes, projects).describe(&all);
        assert_eq!(say(&[], &[]), "All projects");
        assert_eq!(say(&["product"], &[]), "Product plane");
        assert_eq!(say(&["dev", "shared"], &[]), "Dev and shared planes");
        assert_eq!(say(&[], &["bear_down"]), "bear_down");
        assert_eq!(say(&[], &[REPO_WIDE]), "Repo-wide");
        assert_eq!(say(&[], &["bear_down", "pane"]), "2 projects");
        assert_eq!(
            say(&["dev"], &["pane", "old"]),
            "2 projects in the dev plane"
        );
    }

    #[test]
    fn round_trips_and_reads_an_empty_object() -> Result<(), serde_json::Error> {
        let s = scope(&["dev"], &["pane"]);
        let back: Scope = serde_json::from_str(&serde_json::to_string(&s)?)?;
        assert_eq!(back, s);
        assert!(serde_json::from_str::<Scope>("{}")?.is_all());
        Ok(())
    }
}
