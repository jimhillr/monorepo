//! The Backlog page: how much outstanding work there is, as open issue
//! files per project, product work first (Jim, 2026-12-06: "I am having a
//! hard time knowing how much outstanding work there is"). The snapshot
//! counts them at build time; this page only shows the counts.

use dioxus::prelude::*;
use pane_model::REPO_URL;
use pane_model::Snapshot;
use pane_model::backlog::{Backlog as Counts, BacklogRow, Half, Totals};

use crate::address::Link;
use crate::view;

/// Weeks rounded to one decimal, for the summary.
pub fn weeks_text(totals: &Totals, threads_a_week: u32) -> String {
    format!("{:.1}", totals.weeks(threads_a_week))
}

/// The one-line summary at the top of the page.
pub fn summary(snapshot: &Snapshot) -> String {
    let b = &snapshot.backlog;
    let all = b.totals(None);
    format!(
        "{} open issues across {} projects; {} of them an agent can pick now ({} are held with agent-ignore). \
         At about {} threads a week, the pickable ones take {} weeks of all Claude usage.",
        all.open,
        all.projects,
        all.workable(),
        all.held,
        b.threads_a_week,
        weeks_text(&all, b.threads_a_week),
    )
}

/// The stat tile on Today: pickable issues and weeks of usage.
#[component]
pub fn BacklogStat(backlog: Counts) -> Element {
    let all = backlog.totals(None);
    let weeks = weeks_text(&all, backlog.threads_a_week);
    rsx! {
        li {
            Link { to: crate::Route::Backlog {}, "data-testid": "backlog-stat",
                strong { "{all.workable()}" }
                " open issues, about {weeks} weeks of work"
            }
        }
    }
}

#[component]
pub fn Backlog() -> Element {
    rsx! {
        h1 { "Backlog" }
        crate::WithSnapshot { body: move |s: Snapshot| rsx! { BacklogBody { snapshot: s } } }
    }
}

#[component]
fn BacklogBody(snapshot: Snapshot) -> Element {
    let b = &snapshot.backlog;
    let product = b.totals(Some(Half::Product));
    let other = b.totals(Some(Half::Other));
    let human = b.human;
    let summary = summary(&snapshot);
    let commit = snapshot.commit.clone();
    let halves: Vec<(Half, Totals, Vec<BacklogRow>)> =
        [(Half::Product, product), (Half::Other, other)]
            .into_iter()
            .map(|(h, t)| (h, t, b.rows_in(Some(h)).cloned().collect()))
            .collect();
    rsx! {
        p { "data-testid": "backlog-summary", "{summary}" }
        ul { class: "stats",
            li { a { href: "#product-work", strong { "{product.workable()}" } " product issues" } }
            li { a { href: "#other-work", strong { "{other.workable()}" } " other issues" } }
            li {
                Link { to: crate::Route::HumanIssues {}, strong { "{human}" } " human tasks" }
            }
        }
        p { class: "muted",
            "A floor, not a promise: it counts one thread per issue file and only work already written down. "
            "Status comes from the lists in issues/README.md until genai/priorities.toml replaces them."
        }
        for (half, totals, rows) in halves {
            BacklogTable { key: "{half:?}", half, totals, rows, commit: commit.clone() }
        }
    }
}

#[component]
fn BacklogTable(half: Half, totals: Totals, rows: Vec<BacklogRow>, commit: String) -> Element {
    let id = match half {
        Half::Product => "product-work",
        Half::Other => "other-work",
    };
    let label = half.label();
    rsx! {
        section { class: "group backlog", id, "data-testid": "{id}",
            h2 { "{label} " span { class: "muted count", "{totals.workable()}" } }
            div { class: "table-scroll",
                table {
                    thead {
                        tr {
                            th { scope: "col", "Project" }
                            th { scope: "col", "Status" }
                            th { scope: "col", class: "num", "Pickable" }
                            th { scope: "col", class: "num", "Priority" }
                            th { scope: "col", class: "num", "Fixes" }
                            th { scope: "col", class: "num", "Held" }
                            th { scope: "col", "Oldest" }
                        }
                    }
                    tbody {
                        for row in rows {
                            tr { key: "{row.project}",
                                th { scope: "row",
                                    a { href: "{issues_url(&commit, &row.project)}", "{row.project}" }
                                }
                                td {
                                    span { class: "badge status-{view::status_class(row.status)}",
                                        "{view::status_label(row.status)}"
                                    }
                                }
                                td { class: "num", "{row.workable()}" }
                                td { class: "num", "{row.priority}" }
                                td { class: "num", "{row.fixes}" }
                                td { class: "num", "{row.held}" }
                                td { "{row.oldest.clone().unwrap_or_default()}" }
                            }
                        }
                    }
                    tfoot {
                        tr {
                            th { scope: "row", "Total ({totals.projects} projects)" }
                            td {}
                            td { class: "num", "{totals.workable()}" }
                            td { class: "num", "{totals.priority}" }
                            td { class: "num", "{totals.fixes}" }
                            td { class: "num", "{totals.held}" }
                            td {}
                        }
                    }
                }
            }
        }
    }
}

/// A project's issues folder on GitHub at the snapshot's commit.
pub fn issues_url(commit: &str, project: &str) -> String {
    if project == pane_model::backlog::REPO_WIDE {
        format!("{REPO_URL}/tree/{commit}/issues")
    } else {
        format!("{REPO_URL}/tree/{commit}/{project}/issues")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pane_model::ProjectStatus;
    use pane_model::backlog::BacklogRow;

    fn snapshot() -> Snapshot {
        let mut s = Snapshot::new("abc", "2026-12-06T00:00:00Z");
        s.backlog = Counts {
            rows: vec![
                BacklogRow {
                    project: "bear_down".into(),
                    half: Half::Product,
                    status: ProjectStatus::Priority,
                    open: 40,
                    held: 4,
                    ..BacklogRow::default()
                },
                BacklogRow {
                    project: "repo-wide".into(),
                    open: 30,
                    ..BacklogRow::default()
                },
            ],
            human: 2,
            threads_a_week: 60,
        };
        s
    }

    #[test]
    fn summary_counts_and_weeks() {
        assert_eq!(
            summary(&snapshot()),
            "70 open issues across 2 projects; 66 of them an agent can pick now (4 are held with agent-ignore). \
             At about 60 threads a week, the pickable ones take 1.1 weeks of all Claude usage."
        );
    }

    #[test]
    fn links_each_issues_folder() {
        assert_eq!(
            issues_url("abc", "repo-wide"),
            format!("{REPO_URL}/tree/abc/issues")
        );
        assert_eq!(
            issues_url("abc", "pane"),
            format!("{REPO_URL}/tree/abc/pane/issues")
        );
    }
}
