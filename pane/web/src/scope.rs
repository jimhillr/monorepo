//! The filter bar above every page (pane decision 0007): which planes and
//! which projects pane is showing. Nothing chosen is everything, the
//! roll-up. The choice is kept in `localStorage`, so it stays as Jim moves
//! between pages and comes back. The rules are `pane_model::scope`.

use std::rc::Rc;

use dioxus::prelude::*;
use pane_model::scope::{self, Choice, PLANES, Scope};

use crate::Loaded;

/// Where the browser keeps the scope.
pub const STORAGE_KEY: &str = "pane.scope.v1";

/// The stored scope, or everything when there is none or it doesn't parse.
pub fn load() -> Scope {
    crate::storage()
        .and_then(|s| s.get_item(STORAGE_KEY).ok().flatten())
        .and_then(|json| serde_json::from_str(&json).ok())
        .unwrap_or_default()
}

/// Keep `scope` for the next page and the next visit. A browser without
/// storage only loses the choice on reload.
fn save(scope: &Scope) {
    let Some(storage) = crate::storage() else {
        return;
    };
    if scope.is_all() {
        let _ = storage.remove_item(STORAGE_KEY);
    } else if let Ok(json) = serde_json::to_string(scope) {
        let _ = storage.set_item(STORAGE_KEY, &json);
    }
}

/// The scope every page reads, from the app's context.
pub fn use_scope() -> Signal<Scope> {
    use_context::<Signal<Scope>>()
}

/// Whether the scope leaves out what belongs to no project (privacy@ mail,
/// repo health checks, a human task that names none), so a page says so.
pub fn repo_wide_hidden(scope: &Scope) -> bool {
    !scope.has(scope::REPO_WIDE, scope::ROOT_PLANE)
}

/// The bar: what is shown in words, a button per plane, the project picker
/// and, when anything is narrowed, a way back to everything. On a phone the
/// picker is a sheet over the page: Done, a tap beside it or Escape closes it.
#[component]
pub fn ScopeBar() -> Element {
    let loaded = use_context::<Memo<Loaded>>();
    let mut scope = use_scope();
    let mut open = use_signal(|| false);
    let mut opener = use_signal(|| None::<Rc<MountedData>>);
    // Closes the picker and puts the focus back on the button that opens it,
    // since what had it is no longer shown.
    let mut close = move || {
        open.set(false);
        if let Some(button) = opener() {
            spawn(async move {
                let _ = button.set_focus(true).await;
            });
        }
    };
    let choices: Vec<Choice> = match &*loaded.read() {
        Some(Ok(s)) => scope::choices(s),
        _ => return rsx! {},
    };
    let current = scope.read().clone();
    let summary = current.describe(&choices);
    let chosen = current.projects.len();
    let picker = if chosen == 0 {
        "Projects".to_owned()
    } else {
        format!("Projects ({chosen})")
    };
    // The picker offers the planes shown, each with its projects.
    let groups: Vec<(&str, Vec<Choice>)> = PLANES
        .iter()
        .filter(|p| current.planes.is_empty() || current.planes.contains(**p))
        .map(|p| {
            let of: Vec<Choice> = choices.iter().filter(|c| c.plane == *p).cloned().collect();
            (*p, of)
        })
        .collect();
    let for_planes = choices.clone();
    rsx! {
        div { class: "scope-bar", role: "group", "aria-label": "Show", "data-testid": "scope-bar",
            p { class: "scope-summary",
                span { class: "muted", "Showing " }
                strong { "data-testid": "scope-summary", "{summary}" }
            }
            div { class: "scope-planes", role: "group", "aria-label": "Planes",
                for plane in PLANES {
                    button {
                        key: "{plane}",
                        r#type: "button",
                        class: "scope-plane",
                        "aria-pressed": "{current.planes.contains(plane)}",
                        onclick: {
                            let choices = for_planes.clone();
                            move |_| {
                                scope.write().toggle_plane(plane, &choices);
                                save(&scope.read());
                            }
                        },
                        "{scope::plane_label(plane)}"
                    }
                }
            }
            details {
                class: "scope-projects",
                "data-testid": "scope-projects",
                open: open(),
                onkeydown: move |event| {
                    if open() && event.key() == Key::Escape {
                        close();
                    }
                },
                summary {
                    onmounted: move |event| opener.set(Some(event.data())),
                    // The signal opens it, not the browser, so the two agree.
                    onclick: move |event| {
                        event.prevent_default();
                        open.toggle();
                    },
                    "{picker}"
                }
                // Shown only on a phone, where the sheet covers the button.
                div {
                    class: "scope-backdrop",
                    "data-testid": "scope-backdrop",
                    onclick: move |_| close(),
                }
                div { class: "scope-menu",
                    div { class: "scope-menu-head",
                        strong { "{picker}" }
                        button {
                            r#type: "button",
                            class: "scope-done",
                            "data-testid": "scope-done",
                            onclick: move |_| close(),
                            "Done"
                        }
                    }
                    for (plane , of) in groups {
                        fieldset { key: "{plane}",
                            legend { "{scope::plane_label(plane)} plane" }
                            for c in of {
                                label { key: "{c.name}",
                                    input {
                                        r#type: "checkbox",
                                        name: "project",
                                        value: "{c.name}",
                                        checked: current.projects.contains(&c.name),
                                        onchange: {
                                            let name = c.name.clone();
                                            move |_| {
                                                scope.write().toggle_project(&name);
                                                save(&scope.read());
                                            }
                                        },
                                    }
                                    "{scope::label(&c.name)}"
                                }
                            }
                        }
                    }
                }
            }
            if !current.is_all() {
                button {
                    r#type: "button",
                    class: "scope-clear",
                    "data-testid": "scope-clear",
                    onclick: move |_| {
                        scope.set(Scope::default());
                        save(&scope.read());
                    },
                    "Show everything"
                }
            }
        }
    }
}

/// On a page, or a part of one, that the scope can't narrow yet: says so
/// when a scope is chosen, so a full list is never read as the scope's.
#[component]
pub fn NotNarrowed(what: String, why: String) -> Element {
    if use_scope().read().is_all() {
        return rsx! {};
    }
    rsx! {
        p { class: "scope-note muted", role: "note", "data-testid": "scope-note",
            "{what} can't be narrowed to the projects shown yet: {why} This is all of them."
        }
    }
}
