//! The Resources page: every live resource the repo declares (Workers,
//! Pages, D1, KV, R2, Durable Objects, Cron Triggers, Access apps, Auth0
//! and GitHub settings in the `infra` stacks, kept and retired entries),
//! beside what the weekly resource sweep found live, with drift first
//! (Jim, 2026-12-07: "we likely need a live resources inventory as a part
//! of pane so we can track what exists"). The snapshot builds the
//! inventory; this page only shows it.

use dioxus::prelude::*;
use pane_model::resources::{Counts, Declared, IacFinding, Live, Resource, Resources as Inventory};
use pane_model::{REPO_URL, Snapshot};

use crate::address::Link;

/// The one-line summary at the top of the page.
pub fn summary(inv: &Inventory) -> String {
    let c = inv.counts();
    let live = match &inv.live {
        Some(l) => format!(
            "The weekly sweep of {} found {} where the live account and the repo disagree.",
            l.date,
            plural(c.drift, "resource")
        ),
        None => "No sweep report was in this build, so nothing was checked live.".to_owned(),
    };
    format!(
        "{} in the inventory; the repo declares {}, and {} shared by more than one project. {live}",
        plural(c.total, "resource"),
        c.declared,
        plural_verb(c.shared),
    )
}

fn plural(n: usize, word: &str) -> String {
    if n == 1 {
        format!("1 {word}")
    } else {
        format!("{n} {word}s")
    }
}

fn plural_verb(n: usize) -> String {
    if n == 1 {
        "1 is".to_owned()
    } else {
        format!("{n} are")
    }
}

/// A short label for a kind: the `OpenTofu` type without its vendor prefix.
pub fn kind_label(kind: &str) -> String {
    let bare = ["cloudflare_", "github_", "auth0_"]
        .iter()
        .find_map(|p| kind.strip_prefix(p))
        .unwrap_or(kind);
    bare.replace('_', " ")
}

/// The CSS class for a row's live state.
pub fn live_class(r: &Resource) -> &'static str {
    if r.is_drift() {
        "health-red"
    } else {
        match r.live {
            Live::Found { .. } => "health-green",
            Live::Missing => "health-amber",
            Live::Unchecked | Live::Unlisted { .. } => "health-grey",
        }
    }
}

/// The stat tile on Today.
#[component]
pub fn ResourcesStat(counts: Counts, checked: bool) -> Element {
    rsx! {
        li {
            Link { to: crate::Route::Resources {}, "data-testid": "resources-stat",
                strong { "{counts.total}" }
                if checked && counts.drift > 0 {
                    " resources, {counts.drift} drifted"
                } else {
                    " live resources"
                }
            }
        }
    }
}

#[component]
pub fn Resources() -> Element {
    rsx! {
        h1 { "Resources" }
        crate::WithSnapshot { body: move |s: Snapshot| rsx! { ResourcesBody { snapshot: s } } }
    }
}

#[component]
fn ResourcesBody(snapshot: Snapshot) -> Element {
    let inv = &snapshot.resources;
    let c = inv.counts();
    let summary = summary(inv);
    let commit = snapshot.commit.clone();
    let drift: Vec<Resource> = inv.rows.iter().filter(|r| r.is_drift()).cloned().collect();
    let iac: Vec<IacFinding> = inv.live.as_ref().map_or_default(|l| l.iac.clone());
    let unlisted = inv.live.as_ref().map_or_default(|l| l.unlisted.clone());
    let groups: Vec<(&'static str, Vec<Resource>)> = inv
        .vendors()
        .into_iter()
        .map(|v| {
            (
                v,
                inv.rows
                    .iter()
                    .filter(|r| r.vendor() == v)
                    .cloned()
                    .collect(),
            )
        })
        .collect();
    rsx! {
        p { "data-testid": "resources-summary", "{summary}" }
        ul { class: "stats",
            li { a { href: "#drift", strong { "{c.drift}" } " drifted" } }
            li { span { class: "stat", strong { "{c.declared}" } " declared" } }
            li { span { class: "stat", strong { "{c.shared}" } " shared" } }
        }
        p { class: "muted",
            "Declared means a wrangler.toml, an infra stack or standards/resources.toml names it. "
            "Live comes from the weekly resource sweep; the rules are in standards/docs/resources.md."
        }
        section { class: "group", id: "drift", "data-testid": "drift",
            h2 { "Drift " span { class: "muted count", "{c.drift}" } }
            if inv.live.is_none() {
                p { class: "muted", "Not checked: this build had no sweep report." }
            } else if drift.is_empty() && iac.is_empty() {
                p { "The live accounts match the repo." }
            } else {
                ul {
                    for r in drift {
                        li { key: "{r.kind}/{r.name}",
                            strong { "{kind_label(&r.kind)} {r.name}" }
                            " — {r.declared.label()}, {r.live.label()}"
                        }
                    }
                    for f in iac {
                        li { key: "iac/{f.kind}/{f.name}/{f.finding}",
                            strong { "{f.finding}" }
                            " {kind_label(&f.kind)} {f.name} {f.note}"
                        }
                    }
                }
            }
            for u in unlisted {
                p { class: "muted", key: "{u.kind}", "Couldn't list {u.kind}: {u.why}" }
            }
        }
        for (vendor, rows) in groups {
            ResourceTable { key: "{vendor}", vendor, rows, commit: commit.clone() }
        }
    }
}

#[component]
fn ResourceTable(vendor: &'static str, rows: Vec<Resource>, commit: String) -> Element {
    let id = vendor.to_lowercase();
    let count = rows.len();
    rsx! {
        section { class: "group resources", id: "{id}", "data-testid": "resources-{id}",
            h2 { "{vendor} " span { class: "muted count", "{count}" } }
            div { class: "table-scroll",
                table {
                    thead {
                        tr {
                            th { scope: "col", "Kind" }
                            th { scope: "col", "Name" }
                            th { scope: "col", "Projects" }
                            th { scope: "col", "Declared" }
                            th { scope: "col", "Live" }
                        }
                    }
                    tbody {
                        for r in rows {
                            tr { key: "{r.kind}/{r.name}",
                                td { "{kind_label(&r.kind)}" }
                                th { scope: "row",
                                    if let Some(src) = r.sources.first() {
                                        a { href: "{REPO_URL}/blob/{commit}/{src}", "{r.name}" }
                                    } else {
                                        "{r.name}"
                                    }
                                    if r.is_shared() {
                                        " "
                                        span { class: "badge", "shared" }
                                    }
                                }
                                td { "{r.projects.join(\", \")}" }
                                td { class: if r.declared == Declared::Undeclared { "muted" } else { "" },
                                    "{r.declared.label()}"
                                }
                                td {
                                    span { class: "badge {live_class(&r)}", title: "{live_note(&r.live)}",
                                        "{r.live.label()}"
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn live_note(live: &Live) -> String {
    match live {
        Live::Found { note, .. } => note.clone(),
        Live::Unlisted { why } => why.clone(),
        Live::Missing => "Declared, but the sweep didn't find it live.".to_owned(),
        Live::Unchecked => "The sweep doesn't list this kind yet.".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pane_model::resources::{SweepReport, SweepRow};

    fn get<'a>(inv: &'a Inventory, name: &str) -> &'a Resource {
        inv.rows
            .iter()
            .find(|x| x.name == name)
            .unwrap_or_else(|| panic!("no {name}"))
    }

    fn inventory() -> Inventory {
        let mut inv = Inventory::default();
        inv.declare(
            "worker",
            "jimhillr-pane",
            Declared::Iac,
            ("pane", "pane/cloudflare/wrangler.toml"),
        );
        inv.declare(
            "d1",
            "jimhillr-store",
            Declared::Iac,
            ("pane", "pane/cloudflare/wrangler.toml"),
        );
        inv.declare(
            "d1",
            "jimhillr-store",
            Declared::Iac,
            ("cookbook", "cookbook/wrangler.toml"),
        );
        inv
    }

    #[test]
    fn summary_without_a_sweep() {
        assert_eq!(
            summary(&inventory()),
            "2 resources in the inventory; the repo declares 2, and 1 is shared by more than one project. \
             No sweep report was in this build, so nothing was checked live."
        );
    }

    #[test]
    fn summary_and_classes_with_a_sweep() {
        let mut inv = inventory();
        inv.merge_live(SweepReport {
            today: "2026-12-07".into(),
            rows: vec![SweepRow {
                kind: "worker".into(),
                name: "jimhillr-pane".into(),
                status: "claimed".into(),
                note: String::new(),
            }],
            ..SweepReport::default()
        });
        assert!(summary(&inv).ends_with("The weekly sweep of 2026-12-07 found 1 resource where the live account and the repo disagree."));
        let pane = get(&inv, "jimhillr-pane");
        let store = get(&inv, "jimhillr-store");
        assert_eq!(live_class(pane), "health-green");
        assert_eq!(live_class(store), "health-red");
    }

    #[test]
    fn kind_labels_drop_the_vendor() {
        assert_eq!(
            kind_label("cloudflare_zero_trust_access_application"),
            "zero trust access application"
        );
        assert_eq!(kind_label("durable-object"), "durable-object");
    }

    #[test]
    fn rows_without_a_sweep_are_grey() {
        let inv = inventory();
        assert!(inv.rows.iter().all(|r| live_class(r) == "health-grey"));
    }

    #[test]
    fn live_notes_explain_each_state() {
        assert_eq!(
            live_note(&Live::Found {
                status: "claimed".into(),
                note: "owned by pane".into()
            }),
            "owned by pane"
        );
        assert_eq!(
            live_note(&Live::Unlisted {
                why: "token can't list zones".into()
            }),
            "token can't list zones"
        );
        assert_eq!(
            live_note(&Live::Missing),
            "Declared, but the sweep didn't find it live."
        );
        assert_eq!(
            live_note(&Live::Unchecked),
            "The sweep doesn't list this kind yet."
        );
    }
}
