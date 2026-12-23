//! The in-app user guide (phase 3 of the
//! [plan](../../../standards/docs/plans/2026-11-user-feedback.md#in-app-user-guides)): [`HelpPanel`] shows a project's
//! `docs/user` guide, compiled in with `feedback_help`, and [`HelpLink`] is
//! the small "?" an app puts beside a setting to open help at its section.
//!
//! ```ignore
//! feedback_help::include_guide!();
//!
//! #[component]
//! fn Help(section: String) -> Element {
//!     rsx! { HelpPanel { guide: GUIDE, open_at: section } }
//! }
//! // beside a setting:
//! rsx! { HelpLink { to: "/help#blue-eel-how-to-set-up-a-learner", label: "Setting up a learner" } }
//! ```
//!
//! Everything here sends nothing and fetches nothing (FDBK-001,
//! FDBK-005): the guide is in the app, and the panel's links within it are
//! `#anchor` links. It is styled only with inline `style` attributes on
//! the design system's custom properties, with plain fallbacks for an app
//! that doesn't load them, so a Content Security Policy of
//! `style-src 'self'` holds (FDBK-004). All apps are on Dioxus 0.7, so
//! there is no Dioxus 0.6 build.

use dioxus::prelude::*;
use feedback_help::{Entry, Guide};
use std::collections::HashMap;
use std::rc::Rc;

/// The words on the search field.
pub const SEARCH_LABEL: &str = "Search the help";

const PANEL: &str = "max-width: 720px; margin: 0 auto; display: flex; flex-direction: column; gap: 16px; line-height: 1.5;";
const CONTENTS: &str = "border: var(--ds-border-width, 2px) solid var(--ds-color-border, #9DB4C0); border-radius: var(--ds-radius-md, 12px); padding: 12px 16px; display: flex; flex-direction: column; gap: 8px;";
const FIELD: &str = "box-sizing: border-box; width: 100%; min-height: 44px; padding: 8px 12px; font: inherit; border: var(--ds-border-width, 2px) solid var(--ds-color-border-strong, #5A6B78); border-radius: var(--ds-radius-sm, 8px);";
const LIST: &str =
    "list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column;";
const ENTRY: &str =
    "display: flex; align-items: center; min-height: 44px; color: var(--ds-color-link, inherit);";
const HEADING: &str =
    "margin: 16px 0 0; scroll-margin-top: 16px; line-height: var(--ds-leading-heading, 1.25);";
const BODY: &str = "overflow-wrap: anywhere;";
const LINK: &str = "box-sizing: border-box; display: inline-flex; align-items: center; justify-content: center; min-width: 44px; min-height: 44px; border: var(--ds-border-width, 2px) solid currentColor; border-radius: var(--ds-radius-pill, 999px); font-weight: 700; text-decoration: none; color: var(--ds-color-link, inherit);";

/// What the contents list shows for `query`: every page and the Getting
/// help section when it's empty, otherwise every heading that matches.
#[must_use]
pub fn contents(guide: &Guide, query: &str) -> Vec<Entry> {
    if query.trim().is_empty() {
        guide
            .in_help_order()
            .into_iter()
            .filter(|e| e.heading == 2)
            .collect()
    } else {
        guide.search(query)
    }
}

/// The guide, with Getting help first, a search over its headings and a
/// deep link to every section (`#id`). `open_at` is the section to show
/// first (an address's fragment, such as `blue-eel-getting-help`); an
/// empty one opens the top.
#[component]
pub fn HelpPanel(
    guide: Guide,
    #[props(default)] open_at: String,
    #[props(default = "Help".to_string())] title: String,
) -> Element {
    let mut query = use_signal(String::new);
    // Each section heading once it's on the page, so `open_at` can scroll
    // to it, now or when the address's fragment changes.
    let mut headings = use_signal(HashMap::<&'static str, Rc<MountedData>>::new);
    use_effect(use_reactive!(|open_at| {
        if let Some(heading) = headings.peek().get(open_at.as_str()).cloned() {
            spawn(async move {
                let _ = heading.scroll_to(ScrollBehavior::Instant).await;
            });
        }
    }));
    let listed = contents(&guide, &query.read());
    let searching = !query.read().trim().is_empty();
    rsx! {
        article { class: "help-panel", style: PANEL,
            h1 { style: "margin: 0;", "{title}" }
            nav { class: "help-contents", aria_label: "Help contents", style: CONTENTS,
                label { style: "display: flex; flex-direction: column; gap: 4px; font-weight: 600;",
                    "{SEARCH_LABEL}"
                    input {
                        r#type: "search",
                        class: "help-search",
                        style: FIELD,
                        autocomplete: "off",
                        value: "{query}",
                        oninput: move |e| query.set(e.value()),
                    }
                }
                if searching {
                    p { role: "status", style: "margin: 0;",
                        if listed.is_empty() {
                            "No heading has those words."
                        } else if listed.len() == 1 {
                            "1 heading matches."
                        } else {
                            "{listed.len()} headings match."
                        }
                    }
                }
                ul { style: LIST,
                    for entry in listed {
                        li { key: "{entry.section.id}",
                            style: if entry.heading > 2 { "padding-left: 16px;" } else { "" },
                            a {
                                href: "#{entry.section.id}",
                                class: "help-contents-link",
                                style: ENTRY,
                                "{entry.section.title}"
                            }
                        }
                    }
                }
            }
            for entry in guide.in_help_order() {
                div { key: "{entry.section.id}", class: "help-section",
                    SectionHeading {
                        entry,
                        on_mounted: {
                            let open_at = open_at.clone();
                            move |data: Rc<MountedData>| {
                                let id = entry.section.id;
                                if id == open_at {
                                    let data = data.clone();
                                    spawn(async move {
                                        let _ = data.scroll_to(ScrollBehavior::Instant).await;
                                    });
                                }
                                headings.write().insert(id, data);
                            }
                        },
                    }
                    if !entry.section.html.is_empty() {
                        div {
                            class: "help-body",
                            style: BODY,
                            dangerous_inner_html: entry.section.html,
                        }
                    }
                }
            }
        }
    }
}

/// A section's heading at its help level, with its anchor.
#[component]
fn SectionHeading(entry: Entry, on_mounted: EventHandler<Rc<MountedData>>) -> Element {
    let id = entry.section.id;
    let title = entry.section.title;
    let mounted = move |e: MountedEvent| on_mounted.call(e.data());
    match entry.heading {
        2 => rsx! { h2 { id, style: HEADING, onmounted: mounted, "{title}" } },
        3 => rsx! { h3 { id, style: HEADING, onmounted: mounted, "{title}" } },
        4 => rsx! { h4 { id, style: HEADING, onmounted: mounted, "{title}" } },
        5 => rsx! { h5 { id, style: HEADING, onmounted: mounted, "{title}" } },
        _ => rsx! { h6 { id, style: HEADING, onmounted: mounted, "{title}" } },
    }
}

/// The small "?" beside a setting: opens help at `to` (such as
/// `/help#blue-eel-how-to-set-up-a-learner`) inside the app. `label` names
/// what it helps with, for screen readers and as its tooltip. At least 44
/// px square, a child's finger's size.
#[component]
pub fn HelpLink(to: String, label: String) -> Element {
    rsx! {
        Link {
            to,
            class: "help-link",
            aria_label: "Help: {label}",
            title: "Help: {label}",
            style: LINK,
            "?"
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use feedback_help::{Page, Section};

    static README: [Section; 3] = [
        Section {
            id: "guide",
            level: 1,
            title: "A guide",
            html: "<p>Read <a href=\"#app\">the app</a>.</p>",
        },
        Section {
            id: "getting-help",
            level: 2,
            title: "Getting help",
            html: "<p>Ask us.</p>",
        },
        Section {
            id: "who-its-for",
            level: 2,
            title: "Who it's for",
            html: "",
        },
    ];
    static APP: [Section; 2] = [
        Section {
            id: "app",
            level: 1,
            title: "Using the app",
            html: "",
        },
        Section {
            id: "app-how-to-practice",
            level: 2,
            title: "How to practice",
            html: "<p>Trace.</p>",
        },
    ];
    static PAGES: [Page; 2] = [
        Page {
            file: "README.md",
            sections: &README,
        },
        Page {
            file: "app.md",
            sections: &APP,
        },
    ];
    const GUIDE: Guide = Guide { pages: &PAGES };

    fn render(app: fn() -> Element) -> String {
        let mut dom = VirtualDom::new(app);
        dom.rebuild_in_place();
        dioxus_ssr::render(&dom)
    }

    #[test]
    fn the_panel_shows_getting_help_first_then_every_page() {
        let html = render(|| rsx! { HelpPanel { guide: GUIDE } });
        assert!(
            html.contains("<h1 style=\"margin: 0;\">Help</h1>"),
            "{html}"
        );
        let order: Vec<usize> = [
            "id=\"getting-help\"",
            "id=\"guide\"",
            "id=\"who-its-for\"",
            "id=\"app\"",
            "id=\"app-how-to-practice\"",
        ]
        .iter()
        .map(|id| html.find(id).unwrap_or_else(|| panic!("{id}: {html}")))
        .collect();
        assert!(order.windows(2).all(|w| w[0] < w[1]), "{html}");
        assert!(html.contains("<h2 id=\"getting-help\""), "{html}");
        assert!(html.contains("<h3 id=\"who-its-for\""), "{html}");
        assert!(html.contains("<p>Ask us.</p>"), "{html}");
        // One h1: the panel's own.
        assert_eq!(html.matches("<h1").count(), 1);
    }

    #[test]
    fn the_contents_list_each_page_and_link_to_its_anchor() {
        let html = render(|| rsx! { HelpPanel { guide: GUIDE } });
        for (id, title) in [
            ("getting-help", "Getting help"),
            ("guide", "A guide"),
            ("app", "Using the app"),
        ] {
            assert!(html.contains(&format!("href=\"#{id}\"")), "{id}: {html}");
            assert!(html.contains(&format!(">{title}</a>")), "{title}: {html}");
        }
        assert!(!html.contains("href=\"#app-how-to-practice\""), "{html}");
        assert!(html.contains(SEARCH_LABEL));
        assert!(html.contains("type=\"search\""));
        assert!(!html.contains("role=\"status\""), "nothing to report yet");
    }

    #[test]
    fn searching_lists_every_matching_heading() {
        let found = contents(&GUIDE, "practice");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].section.id, "app-how-to-practice");
        assert_eq!(contents(&GUIDE, "zebra"), []);
        let pages: Vec<&str> = contents(&GUIDE, " ").iter().map(|e| e.section.id).collect();
        assert_eq!(pages, ["getting-help", "guide", "app"]);
    }

    #[test]
    fn a_help_link_opens_help_at_its_section_and_says_what_for() {
        #[derive(Clone, Routable, Debug, PartialEq)]
        enum Route {
            #[route("/")]
            Home {},
        }
        #[component]
        fn Home() -> Element {
            rsx! { HelpLink { to: "/help#app-how-to-practice", label: "Practice" } }
        }
        let html = render(|| rsx! { Router::<Route> {} });
        assert!(
            html.contains("href=\"/help#app-how-to-practice\""),
            "{html}"
        );
        assert!(html.contains("aria-label=\"Help: Practice\""), "{html}");
        assert!(html.contains(">?</a>"), "{html}");
    }
}
