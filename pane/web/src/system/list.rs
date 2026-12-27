//! A level as a list: every box shown, with what it calls and what calls it, the
//! same as the picture, for screen readers, keyboards and anyone who
//! prefers it.

use dioxus::prelude::*;
use pane_model::system_map::page::{Level, MapBox};
use pane_model::system_map::scoped::Shows;

use super::{View, label};
use crate::address::Link;

/// The arrows out of (or into) `id`: each one's ID and the box at its other
/// end.
fn arrows(level: &Level, id: &str, out: bool) -> Vec<(String, String)> {
    let ends = level.arrows.iter().filter_map(|a| {
        let (mine, other) = if out {
            (&a.from, &a.to)
        } else {
            (&a.to, &a.from)
        };
        (mine == id).then(|| (a.id(), label(level, other).to_owned()))
    });
    ends.collect()
}

#[component]
pub fn LevelList(level: Level, view: View, shows: Shows) -> Element {
    rsx! {
        section { class: "group", "data-testid": "system-list",
            h2 { "As a list" }
            ul { class: "rows",
                for b in level.boxes.iter().filter(|b| shows.has(&b.id)) {
                    Row { key: "{b.id}", b: b.clone(), level: level.clone(), view: view.clone() }
                }
            }
        }
    }
}

#[component]
fn Row(b: MapBox, level: Level, view: View) -> Element {
    let impact = view.vendor.as_deref().map(|v| {
        b.hit_by(v)
            .unwrap_or_else(|| format!("Nothing known on {v}"))
    });
    rsx! {
        li {
            Link { class: "row-title", to: view.tap(&b).route(), "{b.label}" }
            div { class: "meta",
                span { "{b.what}" }
                if let Some(home) = &b.elsewhere {
                    span { "in {home.title}" }
                }
                for v in b.runs_on.iter() {
                    span { key: "{v}", "{v}" }
                }
                if b.unwritten {
                    span { "Arrows not written yet" }
                }
                if let Some(impact) = impact {
                    strong { "{impact}" }
                }
            }
            Arrows { words: "Calls", arrows: arrows(&level, &b.id, true), view: view.clone() }
            Arrows { words: "Called by", arrows: arrows(&level, &b.id, false), view: view.clone() }
        }
    }
}

/// `Calls a, b`, each opening the arrow's details; nothing without arrows.
#[component]
pub fn Arrows(words: &'static str, arrows: Vec<(String, String)>, view: View) -> Element {
    if arrows.is_empty() {
        return rsx! {};
    }
    rsx! {
        div { class: "calls",
            span { class: "muted", "{words}" }
            for (id, other) in arrows {
                Link { key: "{id}", to: view.open(Some(&id)).route(), "{other}" }
            }
        }
    }
}

/// Both of a box's [`Arrows`], or that it has none.
#[component]
pub fn BoxArrows(id: String, level: Level, view: View) -> Element {
    let (out, into) = (arrows(&level, &id, true), arrows(&level, &id, false));
    if out.is_empty() && into.is_empty() {
        return rsx! {
            p { class: "muted", "No arrows to or from it are known." }
        };
    }
    rsx! {
        Arrows { words: "Calls", arrows: out, view: view.clone() }
        Arrows { words: "Called by", arrows: into, view }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pane_model::system_map::page::MapArrow;

    #[test]
    fn a_box_lists_its_arrows_each_way() {
        let arrow = |from: &str, to: &str| MapArrow {
            from: from.into(),
            to: to.into(),
            links: vec![],
        };
        let level = Level {
            boxes: vec![MapBox {
                id: "c".into(),
                label: "Sea".into(),
                ..MapBox::default()
            }],
            arrows: vec![arrow("a", "b"), arrow("b", "c")],
            ..Level::default()
        };
        assert_eq!(arrows(&level, "b", true), [("b>c".into(), "Sea".into())]);
        assert_eq!(arrows(&level, "b", false), [("a>b".into(), "a".into())]);
        assert_eq!(arrows(&level, "c", true), []);
    }
}
