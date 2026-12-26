//! The Priorities page: Jim's work priorities from `genai/priorities.toml`
//! (genai decision 0002), editable. Jim sets each project to focus (with a
//! usage slider), active, low or hold; each half shows its total against
//! its cap and every focus row its weeks to finish, recomputed as he drags.
//! The repo file stays the source of truth: the page writes the whole new
//! file, which lands through a pull request Jim approves.

use std::fmt::Write as _;

use dioxus::prelude::*;
use pane_model::Snapshot;
use pane_model::backlog::Half;
use pane_model::priorities::{self, Priorities, PrioritiesPage, ProjectRef, Setting};

use crate::backlog::issues_url;

/// Today in UTC, `YYYY-MM-DD`, from the browser's clock.
fn today() -> String {
    let iso: String = js_sys::Date::new_0().to_iso_string().into();
    iso.get(..10).unwrap_or_default().to_owned()
}

/// Which half `name` is in, from the snapshot's project list (other work
/// when unknown, like the root `issues/` folder).
pub fn half_in(projects: &[ProjectRef]) -> impl Fn(&str) -> Half + '_ {
    move |name| {
        projects
            .iter()
            .find(|p| p.name == name)
            .map_or(Half::Other, |p| p.half)
    }
}

/// The message Jim pastes into the project chat so an agent opens the pull
/// request: what changes, then the whole new file.
pub fn chat_request(changes: &[String], toml: &str) -> String {
    let mut out = String::from(
        "Please open a PR that changes genai/priorities.toml to this, from pane's Priorities page:\n\n",
    );
    for c in changes {
        let _ = writeln!(out, "- {c}");
    }
    let _ = writeln!(out, "\n```toml\n{toml}```");
    out
}

/// Weeks to finish as the table shows it.
pub fn weeks_text(workable: u32, setting: Setting, threads_a_week: u32) -> String {
    match setting {
        Setting::Focus(u) => priorities::weeks_to_finish(workable, u, threads_a_week)
            .map_or_else(String::new, |w| format!("{w:.1}")),
        _ => String::new(),
    }
}

#[component]
pub fn PrioritiesView() -> Element {
    rsx! {
        h1 { "Priorities" }
        crate::WithSnapshot { body: move |s: Snapshot| rsx! { PrioritiesBody { snapshot: s } } }
    }
}

#[component]
fn PrioritiesBody(snapshot: Snapshot) -> Element {
    let page = snapshot.priorities.clone();
    // The projects the filter bar shows, or `None` for all of them. Only
    // the rows are narrowed: the file stays whole, since saving writes all
    // of it back.
    let shown: Option<Vec<String>> = (!crate::scope::use_scope().read().is_all()).then(|| {
        snapshot
            .projects
            .iter()
            .map(|p| pane_model::scope::top_level(&p.path).to_owned())
            .collect()
    });
    let Some(file) = page.file.clone() else {
        return rsx! {
            p { class: "error", role: "alert",
                "genai/priorities.toml is missing from this snapshot or doesn't parse, so it can't be edited here. "
                "mise run //:audit says why."
            }
        };
    };
    rsx! {
        Editor {
            page,
            shown,
            file,
            threads_a_week: snapshot.backlog.threads_a_week,
            commit: snapshot.commit.clone(),
        }
    }
}

#[component]
fn Editor(
    page: PrioritiesPage,
    shown: Option<Vec<String>>,
    file: Priorities,
    threads_a_week: u32,
    commit: String,
) -> Element {
    let original = file.clone();
    let mut draft = use_signal(move || file);
    let mut copied = use_signal(|| false);
    let half_of = half_in(&page.projects);
    let d = draft.read().clone();
    let errors = d.errors(&half_of);
    let changes = priorities::changes(&original, &d);
    let mut saved = d.clone();
    saved.updated = Some(today());
    let toml = saved.to_toml(&half_of);
    let request = chat_request(&changes, &toml);
    let review = d
        .review_by
        .clone()
        .filter(|r| r.as_str() < today().as_str());
    rsx! {
        p {
            "How the week's Claude usage splits across projects. Focus projects get the percentage you set and are worked first; "
            "active ones share what their half leaves over; low ones get only priority fixes; held ones get nothing. "
            "Changes land as a pull request you approve, since genai/priorities.toml is the source of truth."
        }
        if let Some(r) = review {
            p { class: "warning", role: "status", "data-testid": "review-due",
                "These priorities were due for review on {r}: confirm or change them."
            }
        }
        for half in [Half::Product, Half::Other] {
            HalfTable {
                key: "{half:?}",
                half,
                rows: page
                    .projects
                    .iter()
                    .filter(|p| half_of(&p.name) == half && shown.as_ref().is_none_or(|s| s.contains(&p.name)))
                    .cloned()
                    .collect::<Vec<_>>(),
                draft,
                used: d.half_use(half, &half_of),
                threads_a_week,
                commit: commit.clone(),
            }
        }
        section { class: "group", "data-testid": "priorities-save",
            h2 { "Save" }
            if changes.is_empty() {
                p { class: "muted", "No changes yet. Move a slider or change a status." }
            } else {
                ul { "data-testid": "priorities-changes",
                    for c in changes.iter() {
                        li { key: "{c}", "{c}" }
                    }
                }
                if errors.is_empty() {
                    p {
                        "Copy the request and paste it in the project chat; an agent opens the pull request and links it for your approval."
                    }
                    div { class: "deck-actions",
                        button {
                            r#type: "button",
                            "data-testid": "copy-request",
                            onclick: move |_| {
                                let text = serde_json::to_string(&request).unwrap_or_default();
                                document::eval(&format!("navigator.clipboard?.writeText({text})"));
                                copied.set(true);
                            },
                            "Copy the request"
                        }
                        button {
                            r#type: "button",
                            onclick: {
                                let original = original.clone();
                                move |_| {
                                    draft.set(original.clone());
                                    copied.set(false);
                                }
                            },
                            "Undo all"
                        }
                    }
                    if copied() {
                        p { role: "status", "Copied. Paste it in the project chat." }
                    }
                    details {
                        summary { "The new genai/priorities.toml" }
                        pre { "data-testid": "priorities-toml", "{toml}" }
                    }
                }
            }
            if !errors.is_empty() {
                div { class: "error", role: "alert", "data-testid": "priorities-errors",
                    for e in errors {
                        p { key: "{e}", "{e}" }
                    }
                }
            }
        }
    }
}

#[component]
fn HalfTable(
    half: Half,
    rows: Vec<ProjectRef>,
    draft: Signal<Priorities>,
    used: priorities::HalfUse,
    threads_a_week: u32,
    commit: String,
) -> Element {
    let id = match half {
        Half::Product => "product-priorities",
        Half::Other => "other-priorities",
    };
    let label = half.label();
    let total_class = if used.over() { "num error" } else { "num" };
    rsx! {
        section { class: "group backlog", id, "data-testid": "{id}",
            h2 { "{label} " span { class: "muted count", "{used.used()}% of {used.cap}%" } }
            div { class: "table-scroll",
                table {
                    thead {
                        tr {
                            th { scope: "col", "Project" }
                            th { scope: "col", "Status" }
                            th { scope: "col", "Usage" }
                            th { scope: "col", class: "num", "Pickable" }
                            th { scope: "col", class: "num", "Weeks" }
                            th { scope: "col", "Until" }
                            th { scope: "col", "Note" }
                        }
                    }
                    tbody {
                        for row in rows {
                            Row { key: "{row.name}", row: row.clone(), draft, cap: used.cap, threads_a_week, commit: commit.clone() }
                        }
                    }
                    tfoot {
                        tr {
                            th { scope: "row", "Spikes" }
                            td {}
                            td { class: "num", "{used.spikes}%" }
                            td {} td {} td {} td {}
                        }
                        tr {
                            th { scope: "row", "Left for active projects" }
                            td {}
                            td { class: "num", "{used.unallocated()}%" }
                            td {} td {} td {} td {}
                        }
                        tr {
                            th { scope: "row", "Total" }
                            td {}
                            td { class: total_class, "data-testid": "{id}-total", "{used.used()}% of {used.cap}%" }
                            td {} td {} td {} td {}
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn Row(
    row: ProjectRef,
    draft: Signal<Priorities>,
    cap: u32,
    threads_a_week: u32,
    commit: String,
) -> Element {
    let entry = draft.read().entry(&row.name).cloned().unwrap_or_default();
    let setting = entry.setting;
    let usage = setting.usage();
    let weeks = weeks_text(row.workable, setting, threads_a_week);
    let until = entry.until.clone().unwrap_or_default();
    let note = entry.note.clone().unwrap_or_default();
    let name = row.name.clone();
    let (n1, n2, n3, n4) = (name.clone(), name.clone(), name.clone(), name.clone());
    let (e1, e2, e3, e4) = (entry.clone(), entry.clone(), entry.clone(), entry);
    let max = cap.max(1);
    rsx! {
        tr { "data-testid": "priority-{name}",
            th { scope: "row", a { href: "{issues_url(&commit, &name)}", "{name}" } }
            td {
                select {
                    "aria-label": "Status of {name}",
                    value: "{setting.name()}",
                    onchange: move |ev| {
                        // Focus starts at 5% so the slider has something to move.
                        let start = if usage == 0 { 5 } else { usage };
                        if let Some(s) = Setting::from_name(&ev.value(), start) {
                            draft.write().set(&n1, s, e1.until.clone(), e1.note.clone());
                        }
                    },
                    for s in ["focus", "active", "low", "hold"] {
                        option { key: "{s}", value: s, selected: setting.name() == s, "{s}" }
                    }
                }
            }
            td { class: "usage",
                if let Setting::Focus(_) = setting {
                    input {
                        r#type: "range",
                        min: "1",
                        max: "{max}",
                        value: "{usage}",
                        "aria-label": "Usage of {name}, percent",
                        oninput: move |ev| {
                            if let Ok(u) = ev.value().parse::<u32>() {
                                draft.write().set(&n2, Setting::Focus(u), e2.until.clone(), e2.note.clone());
                            }
                        },
                    }
                    " {usage}%"
                }
            }
            td { class: "num", "{row.workable}" }
            td { class: "num", "{weeks}" }
            td {
                if setting != Setting::Active {
                    input {
                        r#type: "date",
                        value: "{until}",
                        "aria-label": "Until, for {name}",
                        onchange: move |ev| {
                            let v = ev.value();
                            let until = (!v.is_empty()).then_some(v);
                            draft.write().set(&n3, e3.setting, until, e3.note.clone());
                        },
                    }
                }
            }
            td {
                if setting != Setting::Active {
                    input {
                        r#type: "text",
                        value: "{note}",
                        "aria-label": "Note for {name}",
                        placeholder: "Why, who said it and when",
                        onchange: move |ev| {
                            let v = ev.value();
                            let note = (!v.trim().is_empty()).then(|| v.trim().to_owned());
                            draft.write().set(&n4, e4.setting, e4.until.clone(), note);
                        },
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn halves_default_to_other_work() {
        let projects = vec![ProjectRef {
            name: "app".into(),
            half: Half::Product,
            workable: 3,
        }];
        let half_of = half_in(&projects);
        assert_eq!(half_of("app"), Half::Product);
        assert_eq!(half_of("repo-wide"), Half::Other);
    }

    #[test]
    fn chat_request_lists_changes_then_the_file() {
        let text = chat_request(&["app: active -> focus 5%".into()], "x = 1\n");
        assert_eq!(
            text,
            "Please open a PR that changes genai/priorities.toml to this, from pane's Priorities page:\n\n\
             - app: active -> focus 5%\n\n```toml\nx = 1\n```\n"
        );
    }

    #[test]
    fn weeks_only_for_focus() {
        assert_eq!(weeks_text(12, Setting::Focus(20), 60), "1.0");
        assert_eq!(weeks_text(12, Setting::Low, 60), "");
    }
}
