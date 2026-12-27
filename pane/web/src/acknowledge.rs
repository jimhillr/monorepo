//! The Acknowledge page: post-merge review (decision 0014). Low-risk PRs
//! merge without Jim's approval, so he acknowledges every merged PR here
//! after the fact, or flags one for a follow-up issue. It opens on the PRs
//! no person approved (Jim, 2026-12-05: "show all of the PRs that are
//! auto-approved so that I can review them as a second pass"), each with
//! the rule that approved it. Acknowledgements are kept in this browser's
//! `localStorage`. Pane only reads, so it never slows or stops a merge.

use std::collections::{BTreeMap, BTreeSet};

use dioxus::prelude::*;
use pane_model::acks::{self, AckStore, Merged};
use pane_model::approvals;

use crate::address::Link;
use crate::shown::{Shown, ShownNote, use_shown};
use crate::{Route, approve::get_text, now, storage, view};

/// Today in UTC, `YYYY-MM-DD`, from the browser's clock.
fn today() -> String {
    let iso: String = js_sys::Date::new_0().to_iso_string().into();
    iso.get(..10).unwrap_or_default().to_owned()
}

fn load_store() -> AckStore {
    let stored = storage().and_then(|s| s.get_item(acks::STORAGE_KEY).ok().flatten());
    AckStore::parse(stored.as_deref(), &today())
}

/// Save the store; false when the browser keeps no storage.
fn save_store(store: &AckStore) -> bool {
    let Some(storage) = storage() else {
        return false;
    };
    let Ok(json) = serde_json::to_string(store) else {
        return false;
    };
    storage.set_item(acks::STORAGE_KEY, &json).is_ok()
}

/// What one load reads from GitHub.
#[derive(Clone, PartialEq)]
struct Load {
    merged: Vec<Merged>,
    /// PR number to the machines that approved it, for PRs no person did.
    auto: BTreeMap<u64, Vec<String>>,
    /// Rules read in this load, to keep in the store.
    new_rules: BTreeMap<u64, String>,
    at: i64,
}

/// The PRs only machines approved, from the gate's trailers on `main`.
async fn load_auto(since: &str) -> Result<BTreeMap<u64, Vec<String>>, String> {
    let mut landings = Vec::new();
    for page in 1..=approvals::MAX_PAGES {
        let items =
            approvals::parse_landings(&get_text(&approvals::main_commits_url(since, page)).await?)?;
        let full = items.len() == approvals::PER_PAGE;
        landings.extend(items);
        if !full {
            break;
        }
    }
    Ok(approvals::auto_approved(&landings))
}

async fn load(since: String, known: BTreeSet<u64>) -> Result<Load, String> {
    let mut merged = Vec::new();
    for page in 1..=acks::MAX_PAGES {
        let items = acks::parse_merged(&get_text(&acks::merged_search_url(&since, page)).await?)?;
        let full = items.len() == acks::PER_PAGE;
        merged.extend(items);
        if !full {
            break;
        }
    }
    let auto = load_auto(&since).await?;
    // Rules are a nicety: a failed read leaves the row without one.
    let mut new_rules = BTreeMap::new();
    for number in auto
        .keys()
        .filter(|n| !known.contains(n))
        .take(approvals::MAX_RULE_READS)
    {
        match get_text(&approvals::reviews_url(*number)).await {
            Ok(json) => {
                if let Ok(Some(rule)) = approvals::parse_rule(&json) {
                    new_rules.insert(*number, rule);
                }
            }
            Err(_) => break,
        }
    }
    Ok(Load {
        merged,
        auto,
        new_rules,
        at: now(),
    })
}

/// Which merged PRs the page lists.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Show {
    /// Only PRs no person approved: the second pass.
    Auto,
    /// Every merged PR.
    All,
}

#[component]
pub fn Acknowledge() -> Element {
    let mut store = use_signal(load_store);
    let since = store.read().since.clone();
    let known: BTreeSet<u64> = {
        let s = store.read();
        s.rules.keys().chain(s.acked.iter()).copied().collect()
    };
    let mut loaded = use_resource(move || load(since.clone(), known.clone()));
    let mut show = use_signal(|| Show::Auto);
    // Keep the rules just read, so each PR's reviews are read only once.
    use_effect(move || {
        if let Some(Ok(l)) = &*loaded.read() {
            let mut next = store.peek().clone();
            let before = next.rules.len();
            for (n, rule) in &l.new_rules {
                next.rules.entry(*n).or_insert_with(|| rule.clone());
            }
            if next.rules.len() != before {
                save_store(&next);
                store.set(next);
            }
        }
    });
    let numbers = use_memo(move || match &*loaded.read() {
        Some(Ok(l)) => l.merged.iter().map(|m| m.number).collect(),
        _ => Vec::new(),
    });
    let shown = use_shown(numbers).shown.read().clone();
    let snapshot = use_context::<Memo<crate::Loaded>>();
    let projects: Vec<String> = match &*snapshot.read() {
        Some(Ok(s)) => s.projects.iter().map(|p| p.path.clone()).collect(),
        _ => Vec::new(),
    };
    let kept = storage().is_some();
    let state = loaded.read().clone();
    let since = store.read().since.clone();
    rsx! {
        h1 { "Acknowledge" }
        p { class: "muted",
            "Pull requests merged since {since}, newest first, for you to read after the fact. "
            "Auto-approved ones are the second pass: no person approved them before they merged. "
            "Acknowledge the ones that look right; flag one to open a follow-up issue file on GitHub. "
            "Nothing here holds up a merge."
        }
        if !kept {
            p { class: "error", role: "alert", "This browser isn't keeping pane's storage, so acknowledgements won't be remembered." }
        }
        match state {
            None => rsx! { p { class: "muted", "Loading merged pull requests from GitHub…" } },
            Some(Err(e)) => rsx! {
                div { class: "error", role: "alert",
                    p { "Couldn't load the merged pull requests." }
                    p { class: "muted", "{e}" }
                }
                button { r#type: "button", class: "action", onclick: move |_| loaded.restart(), "Try again" }
            },
            Some(Ok(_)) if shown == Shown::Reading => rsx! { ShownNote { shown } },
            Some(Ok(l)) => {
                let merged: Vec<Merged> = l.merged.iter().filter(|m| shown.has(m.number)).cloned().collect();
                let left = acks::unacknowledged(&merged, &store.read());
                let auto_left: Vec<Merged> = left.iter().filter(|m| l.auto.contains_key(&m.number)).cloned().collect();
                let auto_count = auto_left.len();
                let all_count = left.len();
                let done = merged.len() - all_count;
                let current = *show.read();
                let rows = if current == Show::Auto { auto_left } else { left };
                let count = rows.len();
                let numbers: Vec<u64> = rows.iter().map(|m| m.number).collect();
                let rules = store.read().rules.clone();
                let today = today();
                rsx! {
                    ShownNote { shown }
                    ul { class: "stats", "data-testid": "ack-counts",
                        li {
                            button {
                                r#type: "button",
                                class: "stat",
                                "aria-pressed": "{current == Show::Auto}",
                                onclick: move |_| show.set(Show::Auto),
                                strong { "{auto_count}" }
                                " auto-approved to review"
                            }
                        }
                        li {
                            button {
                                r#type: "button",
                                class: "stat",
                                "aria-pressed": "{current == Show::All}",
                                onclick: move |_| show.set(Show::All),
                                strong { "{all_count}" }
                                " merged to acknowledge"
                            }
                        }
                        li { span { class: "stat", strong { "{done}" } " acknowledged" } }
                    }
                    if rows.is_empty() {
                        p {
                            if current == Show::Auto {
                                "Every auto-approved pull request is reviewed."
                            } else {
                                "Every merged pull request is acknowledged."
                            }
                        }
                    } else {
                        button {
                            r#type: "button",
                            class: "action",
                            onclick: move |_| {
                                let mut next = store.read().clone();
                                next.acked.extend(numbers.iter().copied());
                                save_store(&next);
                                store.set(next);
                            },
                            "Acknowledge all {count}"
                        }
                    }
                    ul { class: "rows", "data-testid": "ack-list",
                        for m in rows {
                            AckRow {
                                key: "{m.number}",
                                flag: acks::flag_url(&m, &projects, &today),
                                approval: l.auto.get(&m.number).map(|by| approval_text(by, rules.get(&m.number))),
                                m,
                                on_ack: move |n: u64| {
                                    let mut next = store.read().clone();
                                    next.acked.insert(n);
                                    save_store(&next);
                                    store.set(next);
                                },
                            }
                        }
                    }
                    p { class: "muted", "Loaded from GitHub {view::age(l.at, now())}." }
                    button { r#type: "button", class: "action", onclick: move |_| loaded.restart(), "Refresh" }
                }
            }
        }
    }
}

/// "Auto-approved by X, rule Y" for a row.
fn approval_text(by: &[String], rule: Option<&String>) -> String {
    let who = by.join(", ");
    match rule {
        Some(rule) => format!("Auto-approved by {who}, rule {rule}"),
        None => format!("Auto-approved by {who}"),
    }
}

#[component]
fn AckRow(m: Merged, flag: String, approval: Option<String>, on_ack: EventHandler<u64>) -> Element {
    let word = m.attention.word();
    let merged_on = m.merged_at.get(..10).unwrap_or_default().to_owned();
    let number = m.number;
    rsx! {
        li { "data-attention": "{word}",
            a { class: "row-title", href: "{m.url}", "#{m.number} {m.title}" }
            if !m.summary.is_empty() {
                p { class: "row-text", "{m.summary}" }
            }
            if let Some(text) = approval {
                p { class: "row-text", "data-testid": "ack-approval", "{text}" }
            }
            div { class: "meta",
                span { class: "badge attention-{word}", "{word}" }
                for label in m.badges.iter() {
                    span { class: "badge attention-{word}", "{label}" }
                }
                span { "Merged {merged_on}" }
                span { "{m.author}" }
                a { href: "{m.url}/files", "Changes" }
                a { href: "{flag}", "Flag for follow-up" }
                button { r#type: "button", class: "ack", onclick: move |_| on_ack.call(number), "Acknowledge" }
            }
        }
    }
}

/// Today's tile for the second pass: how many auto-approved PRs in the
/// projects shown wait on Jim's review, linking to the Acknowledge page.
/// Hidden when GitHub can't be read, so Today never shows an error for it.
#[component]
pub fn AutoApprovedStat() -> Element {
    let store = load_store();
    let since = store.since.clone();
    let auto = use_resource(move || {
        let since = since.clone();
        async move { load_auto(&since).await }
    });
    let left = use_memo(move || match &*auto.read() {
        Some(Ok(map)) => map
            .keys()
            .copied()
            .filter(|n| !store.acked.contains(n))
            .collect(),
        _ => Vec::new(),
    });
    let shown = use_shown(left).shown.read().clone();
    let count = match (&*auto.read(), &shown) {
        (Some(Ok(_)), Shown::All | Shown::Only(_)) => {
            Some(left.read().iter().filter(|n| shown.has(**n)).count())
        }
        _ => None,
    };
    rsx! {
        if let Some(n) = count {
            li { "data-testid": "today-auto-approved",
                Link { to: Route::Acknowledge {},
                    strong { "{n}" }
                    " auto-approved to review"
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn approval_text_names_the_machines_and_the_rule() {
        let by = vec!["jimhillr-reviewer".to_owned(), "dependabot".to_owned()];
        assert_eq!(
            approval_text(&by, Some(&"low-risk-docs".to_owned())),
            "Auto-approved by jimhillr-reviewer, dependabot, rule low-risk-docs"
        );
    }

    #[test]
    fn approval_text_without_a_rule_names_only_the_machines() {
        assert_eq!(
            approval_text(&["jimhillr-reviewer".to_owned()], None),
            "Auto-approved by jimhillr-reviewer"
        );
    }
}
