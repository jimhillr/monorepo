//! Today's roll-up (pane decision 0007): one row per project shown, with
//! its plane, the worst of its health signals and its open work, so Today
//! with every project shown is the health of the whole repo and with one
//! plane or a few projects is the health of those.
//!
//! The lights are the signals pane can light from the snapshot alone
//! (`pane_model::signals`): review, retros, open issues, standards and
//! requirements, and the project's own health checks
//! (`pane_model::lights::project_signal`) once their lights have loaded.

use dioxus::prelude::*;
use pane_model::health::roll_up;
use pane_model::lights::{self, Report};
use pane_model::scope::{self, ROOT_PLANE};
use pane_model::{Health, ProjectStatus, Snapshot, signals};

use crate::address::Link;
use crate::requirements::{health_class, health_label};
use crate::{Route, view};

/// One project's line of the roll-up.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RollRow {
    pub project: String,
    pub plane: String,
    pub status: ProjectStatus,
    pub health: Health,
    /// The signal behind the light and why, such as `Standards: 2 audit
    /// errors`; how many signals have data when none is worse than green.
    pub why: String,
    pub todo: usize,
    pub fix: usize,
}

/// The roll-up's rows: each top-level project of `shown` (the snapshot the
/// filter bar narrowed), worst light first, then by name. Signals are read
/// from `whole`, since some compare a project with all the others. `report`
/// is the health checks' lights, `None` until they load or when they can't.
pub fn rows(whole: &Snapshot, shown: &Snapshot, report: Option<&Report>) -> Vec<RollRow> {
    let mut rows: Vec<RollRow> = shown
        .projects
        .iter()
        .filter(|p| !p.path.contains('/'))
        .map(|p| {
            let mut found = signals::project_signals(whole, &p.path);
            found.extend(
                report.and_then(|r| lights::project_signal(&whole.repo_health, r, &p.path)),
            );
            let rollup = roll_up(&found);
            let worst = found
                .iter()
                .filter(|s| s.health == rollup.health && s.health > Health::Green)
                .map(|s| format!("{}: {}", s.name, s.reason))
                .next();
            let work: Vec<_> = view::project_work(shown, &p.path);
            let (todo, fix) = view::kind_counts(&work);
            RollRow {
                project: p.path.clone(),
                plane: p.plane.clone().unwrap_or_else(|| ROOT_PLANE.to_owned()),
                status: p.status,
                health: rollup.health,
                why: worst.unwrap_or_else(|| rollup.coverage()),
                todo,
                fix,
            }
        })
        .collect();
    rows.sort_by(|a, b| {
        b.health
            .cmp(&a.health)
            .then_with(|| a.project.cmp(&b.project))
    });
    rows
}

/// How many rows have each light, as `[green, amber, red, grey]`.
pub fn counts(rows: &[RollRow]) -> [usize; 4] {
    let of = |h: Health| rows.iter().filter(|r| r.health == h).count();
    [
        of(Health::Green),
        of(Health::Amber),
        of(Health::Red),
        of(Health::Grey),
    ]
}

/// The roll-up as a group on Today.
#[component]
pub fn ProjectRollUp(whole: Snapshot, shown: Snapshot, report: Option<Report>) -> Element {
    let rows = rows(&whole, &shown, report.as_ref());
    let [green, amber, red, grey] = counts(&rows);
    rsx! {
        section { class: "group backlog", "data-testid": "today-rollup",
            h2 { "Projects " span { class: "muted count", "{rows.len()}" } }
            if rows.is_empty() {
                p { class: "muted", "No project is shown. Repo-wide work has no project of its own." }
            } else {
                p { "data-testid": "rollup-summary",
                    "{green} healthy, {amber} to look at soon, {red} needing work, {grey} with no signal yet. "
                    span { class: "muted",
                        "From each project's review, retros, open issues, audit findings and requirements, as of this snapshot, and its own health checks now."
                    }
                }
                div { class: "table-scroll",
                    table {
                        thead {
                            tr {
                                th { scope: "col", "Project" }
                                th { scope: "col", "Plane" }
                                th { scope: "col", "Status" }
                                th { scope: "col", "Health" }
                                th { scope: "col", "Why" }
                                th { scope: "col", class: "num", "TODOs" }
                                th { scope: "col", class: "num", "FIXes" }
                            }
                        }
                        tbody {
                            for row in rows {
                                tr { key: "{row.project}", "data-testid": "rollup-row",
                                    th { scope: "row",
                                        Link {
                                            to: Route::ProjectPage { path: vec![row.project.clone()] },
                                            "{row.project}"
                                        }
                                    }
                                    td { "{scope::plane_label(&row.plane)}" }
                                    td {
                                        span { class: "badge status-{view::status_class(row.status)}",
                                            "{view::status_label(row.status)}"
                                        }
                                    }
                                    td {
                                        span { class: "badge health-{health_class(row.health)}",
                                            "{health_label(row.health)}"
                                        }
                                    }
                                    td { class: "rollup-why", "{row.why}" }
                                    td { class: "num", "{row.todo}" }
                                    td { class: "num", "{row.fix}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pane_model::lights::Lookup;
    use pane_model::repo_health::{Domain, Row};
    use pane_model::scope::Scope;
    use pane_model::{Project, WorkItem, WorkKind, WorkSource};

    fn project(path: &str, plane: &str) -> Project {
        Project {
            path: path.into(),
            kind: "rust".into(),
            deploy_url: None,
            summary: None,
            status: ProjectStatus::Active,
            plane: Some(plane.into()),
        }
    }

    fn fix(project: &str) -> WorkItem {
        WorkItem {
            kind: WorkKind::Fix,
            text: "Mend it.".into(),
            project: Some(project.into()),
            file: format!("{project}/issues/x.md"),
            line: 1,
            source: WorkSource::IssuesFile,
            section: None,
            epic: None,
            tags: vec![],
            added: Some("2026-01-01".into()),
        }
    }

    fn snapshot() -> Snapshot {
        let mut s = Snapshot::new("abc", "2026-12-26T12:00:00Z");
        s.projects = vec![
            project("app", "product"),
            project("app/web", "product"),
            project("tool", "dev"),
        ];
        s.work_items = vec![fix("app/web")];
        s
    }

    #[test]
    fn one_row_per_top_level_project_with_its_sub_projects_work() {
        let s = snapshot();
        let rows = rows(&s, &s, None);
        let names: Vec<&str> = rows.iter().map(|r| r.project.as_str()).collect();
        assert_eq!(names.len(), 2);
        assert!(names.contains(&"app") && names.contains(&"tool"));
        let app = rows.iter().find(|r| r.project == "app");
        assert_eq!(app.map(|r| (r.fix, r.plane.as_str())), Some((1, "product")));
    }

    #[test]
    fn a_scope_leaves_only_its_projects_and_counts_match() {
        let s = snapshot();
        let scope = Scope {
            planes: ["dev".to_owned()].into(),
            ..Scope::default()
        };
        let rows = rows(&s, &scope.apply(&s), None);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].project, "tool");
        assert_eq!(counts(&rows).iter().sum::<usize>(), 1);
    }

    #[test]
    fn the_worst_light_comes_first() {
        let s = snapshot();
        let rows = rows(&s, &s, None);
        assert!(rows.windows(2).all(|w| w[0].health >= w[1].health));
    }

    #[test]
    fn a_projects_own_red_check_turns_its_light_red() {
        let mut s = snapshot();
        s.repo_health.domain = vec![Domain {
            name: "Data".into(),
            summary: "s".into(),
            row: vec![Row {
                area: "Tool live".into(),
                by_hand: None,
                project: Some("tool".into()),
                runs: "Daily".into(),
                checks: "c".into(),
                red: "r".into(),
                pane: None,
                service: Some("https://e.x/infoz".into()),
                job: vec![],
                review: None,
                badge: vec![],
            }],
        }];
        let broken = |_: &str| Lookup::Answered {
            light: Health::Red,
            reason: "the queue is stuck".into(),
        };
        let report = lights::report(&s.repo_health, &broken, 0);
        let tool = |report| {
            rows(&s, &s, report)
                .into_iter()
                .find(|r| r.project == "tool")
                .map(|r| (r.health, r.why))
        };
        assert_ne!(tool(None).map(|(h, _)| h), Some(Health::Red));
        assert_eq!(
            tool(Some(&report)),
            Some((
                Health::Red,
                "Health checks: Tool live: the queue is stuck".to_owned()
            ))
        );
    }
}
