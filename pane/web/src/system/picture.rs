//! One picture of a level, as SVG. Where everything goes was worked out at
//! build time (`pane_model`'s layout).

use dioxus::prelude::*;
use pane_model::system_map::page::{Level, MapBox, Placed, Point, Sheet};
use pane_model::system_map::scoped::Shows;

use super::{View, label};

/// A box's element ID, to give it the focus back when its details close.
pub fn element_id(id: &str) -> String {
    format!("box-{id}")
}

/// An SVG path through `points`.
fn path(points: &[Point]) -> String {
    let mut d = String::new();
    for (i, p) in points.iter().enumerate() {
        let step = if i == 0 { 'M' } else { 'L' };
        d.push_str(&format!("{step}{} {}", p.x, p.y));
    }
    d
}

/// The arrow's head: a triangle pointing down at its last point.
fn head(points: &[Point]) -> String {
    points.last().map_or_else(String::new, |p| {
        let (x, y) = (p.x, p.y);
        format!("M{} {}L{} {}L{x} {y}Z", x - 4, y - 7, x + 4, y - 7)
    })
}

/// What a screen reader says for a box.
fn spoken(b: &MapBox, hit: Option<&str>, shown: bool) -> String {
    let mut words = vec![b.label.clone(), b.what.clone()];
    if let Some(home) = &b.elsewhere {
        words.push(format!("in {}", home.title));
    }
    if b.unwritten {
        words.push("arrows not written yet".to_owned());
    }
    words.extend(hit.map(str::to_owned));
    if !shown {
        words.push("not in the projects shown".to_owned());
    }
    words.join(", ")
}

#[component]
pub fn Picture(sheet: Sheet, level: Level, view: View, shows: Shows) -> Element {
    // Faded: outside the projects shown, or the vendor filter is on and this
    // isn't concerned by it.
    let hit = |id: &str| {
        shows.has(id)
            && view
                .vendor
                .as_deref()
                .is_none_or(|vendor| level.find(id).is_some_and(|b| b.hit_by(vendor).is_some()))
    };
    let same = if shows.boxes.len() < level.boxes.len() {
        "The list below says the same of the projects shown."
    } else {
        "The list below says the same."
    };
    let open = view.open.clone().unwrap_or_default();
    // The open box's or arrow's own arrows are drawn last, on top.
    let mut arrows: Vec<_> = sheet
        .arrows
        .iter()
        .map(|a| {
            let id = format!("{}>{}", a.from, a.to);
            let on = open == id || open == a.from || open == a.to;
            let class = if on {
                "arrow on"
            } else if hit(&a.from) || hit(&a.to) {
                "arrow"
            } else {
                "arrow off"
            };
            let title = format!("{} calls {}", label(&level, &a.from), label(&level, &a.to));
            (on, id, class, title, path(&a.points), head(&a.points))
        })
        .collect();
    arrows.sort_by_key(|a| a.0);
    rsx! {
        svg {
            class: "system-map",
            "data-testid": "system-map",
            view_box: "0 0 {sheet.width} {sheet.height}",
            role: "group",
            "aria-label": "Map of {level.title}. {same}",
            // The list has a link for every arrow, so keyboards and screen
            // readers use that one.
            g { "aria-hidden": "true",
                for (_, id, class, title, line, tip) in arrows {
                    g { key: "{id}", class, "data-arrow": "{id}",
                        onclick: {
                            let to = view.open(Some(&id));
                            move |_| { navigator().push(to.clone().route()); }
                        },
                        title { "{title}" }
                        path { class: "reach", d: "{line}" }
                        path { class: "line", d: "{line}" }
                        path { class: "head", d: "{tip}" }
                    }
                }
            }
            for placed in sheet.boxes.iter() {
                if let Some(b) = level.find(&placed.id) {
                    PlacedBox {
                        key: "{placed.id}",
                        placed: placed.clone(),
                        b: b.clone(),
                        view: view.clone(),
                        shown: shows.has(&placed.id),
                    }
                }
            }
        }
    }
}

#[component]
fn PlacedBox(placed: Placed, b: MapBox, view: View, shown: bool) -> Element {
    let hit = view.vendor.as_deref().map(|v| b.hit_by(v));
    let on = view.open.as_ref() == Some(&b.id);
    let mut class = String::from(if b.opens { "map-box opens" } else { "map-box" });
    if b.elsewhere.is_some() || (b.part.is_none() && !b.opens) {
        class.push_str(" next-door");
    }
    if on {
        class.push_str(" on");
    }
    if !shown || hit == Some(None) {
        class.push_str(" off");
    }
    let hit = hit.flatten();
    let mut small = placed.small.clone();
    if let (Some(first), Some(hit)) = (small.first_mut(), &hit) {
        // Short, so it fits the line it replaces; the filter names who.
        *first = if hit.starts_with("Runs") {
            "Runs on it".to_owned()
        } else {
            "Calls it".to_owned()
        };
    }
    let (left, top) = (placed.x + 10, placed.y + 10);
    let below = 17 * i32::try_from(placed.name.len()).unwrap_or(0);
    let lines = |lines: Vec<String>, from: i32, step: i32| {
        let mut y = from;
        let mut out = Vec::new();
        for line in lines {
            out.push((y, line));
            y += step;
        }
        out
    };
    let to = view.tap(&b);
    let by_key = to.clone();
    rsx! {
        g {
            id: element_id(&b.id),
            class,
            role: if b.opens { "link" } else { "button" },
            tabindex: "0",
            "aria-label": spoken(&b, hit.as_deref(), shown),
            onclick: move |_| { navigator().push(to.clone().route()); },
            onkeydown: move |e| {
                if e.key() == Key::Enter || e.key() == Key::Character(" ".into()) {
                    e.prevent_default();
                    navigator().push(by_key.clone().route());
                }
            },
            rect { x: "{placed.x}", y: "{placed.y}", width: "{placed.width}", height: "{placed.height}", rx: "8" }
            if b.opens {
                text { class: "more", x: "{placed.x + placed.width - 16}", y: "{top + 12}", "›" }
            }
            for (y, line) in lines(placed.name.clone(), top + 12, 17) {
                text { key: "n{y}", class: "name", x: "{left}", y: "{y}", "{line}" }
            }
            for (y, line) in lines(small, top + below + 11, 15) {
                text { key: "s{y}", class: "small", x: "{left}", y: "{y}", "{line}" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pane_model::system_map::page::Home;

    #[test]
    fn an_arrow_is_a_path_with_its_head_at_the_end() {
        let points = [Point { x: 1, y: 2 }, Point { x: 1, y: 9 }];
        assert_eq!(path(&points), "M1 2L1 9");
        assert_eq!(head(&points), "M-3 2L5 2L1 9Z");
        assert_eq!(head(&[]), "");
    }

    #[test]
    fn a_box_says_all_its_words() {
        let b = MapBox {
            label: "forge".into(),
            what: "9 parts".into(),
            unwritten: true,
            elsewhere: Some(Home {
                level: "dev".into(),
                title: "Dev plane".into(),
            }),
            ..MapBox::default()
        };
        assert_eq!(
            spoken(&b, Some("Runs on Cloudflare"), true),
            "forge, 9 parts, in Dev plane, arrows not written yet, Runs on Cloudflare"
        );
        assert_eq!(
            spoken(
                &MapBox {
                    label: "a".into(),
                    what: "Worker".into(),
                    ..MapBox::default()
                },
                None,
                false
            ),
            "a, Worker, not in the projects shown"
        );
    }
}
