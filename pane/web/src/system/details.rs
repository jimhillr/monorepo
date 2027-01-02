//! What is open: a part or an arrow, in a sheet at the bottom of a phone
//! and beside the map on a computer.

use dioxus::prelude::*;
use pane_model::system_map::Sensitivity;
use pane_model::system_map::page::{Level, Link as Call, MadeBy, MapArrow, MapBox, PartFacts};

use super::flag::{Flag, Subject};
use super::list::BoxArrows;
use super::picture::element_id;
use super::{Opened, View, label};
use crate::address::Link;
use crate::route::Route;
use crate::{doc_route, view as links};

/// Shown for a fact nobody wrote, never "None": a gap must not read as safe.
const NOT_WRITTEN: &str = "Not written down";
const DETAILS_ID: &str = "system-details";

fn or_not_written(fact: Option<&str>) -> String {
    let fact = fact.map(str::trim).filter(|f| !f.is_empty());
    fact.unwrap_or(NOT_WRITTEN).to_owned()
}

fn sensitivity(data: Option<Sensitivity>) -> &'static str {
    match data {
        Some(Sensitivity::Public) => "Public",
        Some(Sensitivity::Internal) => "Internal",
        Some(Sensitivity::Personal) => "Personal",
        Some(Sensitivity::Secret) => "Secret",
        None => NOT_WRITTEN,
    }
}

fn element(id: &str) -> Option<web_sys::Element> {
    web_sys::window()?.document()?.get_element_by_id(id)
}

/// Scroll the open box out from under its details, which cover the bottom
/// of a phone. Beside the map, on a computer, they cover nothing.
fn uncover(box_id: &str) {
    let (Some(window), Some(open), Some(details)) = (
        web_sys::window(),
        element(&element_id(box_id)),
        element(DETAILS_ID),
    ) else {
        return;
    };
    let (open, details) = (
        open.get_bounding_client_rect(),
        details.get_bounding_client_rect(),
    );
    if open.right() > details.left() && open.bottom() > details.top() {
        // As far as it takes, but never past the box's own top.
        let hidden = open.bottom() - details.top() + 16.0;
        window.scroll_by_with_x_and_y(0.0, hidden.min(open.top()));
    }
}

/// Give the box the focus back, so a keyboard carries on where it was.
fn focus_box(id: &str) {
    if let Some(element) = element(&element_id(id)) {
        // An SVG element focuses like an HTML one; web-sys types them apart.
        let element: &web_sys::SvgElement = web_sys::wasm_bindgen::JsCast::unchecked_ref(&element);
        // Failing only leaves the focus at the top of the page.
        let _ = element.focus();
    }
}

#[component]
pub fn Details(opened: Opened, level: Level, view: View, commit: String) -> Element {
    let title = match &opened {
        Opened::Box(b) => b.label.clone(),
        Opened::Arrow(a) => format!("{} to {}", label(&level, &a.from), label(&level, &a.to)),
    };
    let back_to = match &opened {
        Opened::Box(b) => b.id.clone(),
        Opened::Arrow(a) => a.from.clone(),
    };
    let open_box = back_to.clone();
    let subject = Subject::new(&opened, &level, &view);
    let closed = view.open(None).route();
    let close = use_callback(move |()| {
        navigator().push(closed.clone());
        focus_box(&back_to);
    });
    rsx! {
        section {
            id: DETAILS_ID,
            class: "details",
            "data-testid": "system-details",
            "aria-labelledby": "details-title",
            onkeydown: move |e| {
                if e.key() == Key::Escape {
                    close.call(());
                }
            },
            div { class: "details-top",
                h2 {
                    id: "details-title",
                    tabindex: "-1",
                    onmounted: move |e| {
                        uncover(&open_box);
                        async move {
                            // Failing only leaves the focus on the box.
                            let _ = e.set_focus(true).await;
                        }
                    },
                    "{title}"
                }
                button { r#type: "button", onclick: move |_| close.call(()), "Close" }
            }
            match opened {
                Opened::Box(b) => rsx! { BoxDetails { b: *b, level, view, commit } },
                Opened::Arrow(arrow) => rsx! { ArrowDetails { arrow, commit } },
            }
            for subject in [subject] {
                Flag { key: "{subject.link}", subject }
            }
        }
    }
}

#[component]
fn BoxDetails(b: MapBox, level: Level, view: View, commit: String) -> Element {
    let vendor = or_not_written(b.runs_on.first().map(String::as_str));
    rsx! {
        p { class: "muted",
            "{b.what}"
            if b.part.is_some() || !b.runs_on.is_empty() { ", run by {vendor}" }
        }
        if let Some(part) = &b.part {
            p {
                span { class: "muted", "What it is for: " }
                span { "data-testid": "system-why", {or_not_written(part.why.as_deref())} }
            }
        }
        BoxArrows { id: b.id.clone(), level, view: view.clone() }
        if let Some(home) = &b.elsewhere {
            p { Link { to: view.level(&home.level).route(), "Open the map of {home.title}" } }
        }
        if let Some(part) = b.part.clone() {
            PartLinks { part, commit }
        }
    }
}

#[component]
fn PartLinks(part: PartFacts, commit: String) -> Element {
    rsx! {
        dl {
            dt { "Live name" }
            dd { code { "{part.name}" } }
            dt { "Decisions" }
            if part.decisions.is_empty() {
                dd { "{NOT_WRITTEN}" }
            }
            for path in part.decisions.iter() {
                dd { key: "{path}", Link { to: doc_route(path), "{path}" } }
            }
            dt { "Declared in" }
            for file in part.sources.iter() {
                dd { key: "{file}", a { href: links::github_file_url(&commit, file), "{file}" } }
            }
            if !part.projects.is_empty() {
                dt { "Open to-dos and docs" }
            }
            for project in part.projects.iter() {
                dd { key: "{project}",
                    Link { to: Route::ProjectPage { path: vec![project.clone()] }, "{project}" }
                }
            }
        }
    }
}

#[component]
fn ArrowDetails(arrow: MapArrow, commit: String) -> Element {
    rsx! {
        for (i, call) in arrow.links.iter().enumerate() {
            CallDetails { key: "{i}", call: call.clone(), commit: commit.clone() }
        }
    }
}

#[component]
fn CallDetails(call: Call, commit: String) -> Element {
    let Call { from, to, made_by } = call;
    rsx! {
        h3 { "{from} to {to}" }
        match made_by {
            MadeBy::Binding { source } => rsx! {
                p {
                    "A binding, read from "
                    a { href: links::github_file_url(&commit, &source), "{source}" }
                    "."
                }
            },
            MadeBy::Written { source, how, carries, data } => rsx! {
                dl {
                    dt { "Carries" }
                    dd { {or_not_written(carries.as_deref())} }
                    dt { "Data" }
                    dd { {sensitivity(data)} }
                    dt { "How" }
                    dd { {or_not_written(how.as_deref())} }
                    dt { "Written in" }
                    dd { a { href: links::github_file_url(&commit, &source), "{source}" } }
                }
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_fact_never_reads_as_none() {
        assert_eq!(or_not_written(None), "Not written down");
        assert_eq!(or_not_written(Some(" ")), "Not written down");
        assert_eq!(or_not_written(Some("HTTPS")), "HTTPS");
        assert_eq!(sensitivity(None), "Not written down");
        assert_eq!(sensitivity(Some(Sensitivity::Personal)), "Personal");
    }
}
