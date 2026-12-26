//! The System page: an interactive map of how our systems fit together
//! (pane decision 0005). It draws `system-map.json`, which the snapshot
//! lays out at build time: the three planes, then a plane's projects, then
//! a project's parts. The address holds the level, the vendor filter and
//! what is open, so any view can be sent as a link.

use dioxus::prelude::*;
use pane_model::system_map::page::{FILE, Level, MapArrow, MapBox, MapPage, TOP};

use crate::route::Route;

mod details;
mod list;
mod picture;

use details::Details;
use list::LevelList;
use picture::Picture;

/// What the address says to show.
#[derive(Clone, Debug, Default, PartialEq)]
struct View {
    /// The level's ID; [`TOP`] for the planes.
    at: String,
    vendor: Option<String>,
    /// A part's or an arrow's ID.
    open: Option<String>,
}

impl View {
    fn route(self) -> Route {
        Route::System {
            at: Some(self.at).filter(|at| at != TOP),
            vendor: self.vendor,
            open: self.open,
        }
    }

    /// The same view of another level, with nothing open.
    fn level(&self, id: &str) -> Self {
        Self {
            at: id.to_owned(),
            vendor: self.vendor.clone(),
            open: None,
        }
    }

    /// The same level with `id` open, or nothing.
    fn open(&self, id: Option<&str>) -> Self {
        Self {
            open: id.map(str::to_owned),
            ..self.clone()
        }
    }

    /// Where tapping `b` goes: into a plane or project, or to its details.
    fn tap(&self, b: &MapBox) -> Self {
        if b.opens {
            self.level(&b.id)
        } else {
            self.open(Some(&b.id))
        }
    }
}

/// What the address has open on a level.
#[derive(Clone, Debug, PartialEq)]
enum Opened {
    Box(Box<MapBox>),
    Arrow(MapArrow),
}

fn opened(level: &Level, id: &str) -> Option<Opened> {
    if let Some(found) = level.find(id) {
        return Some(Opened::Box(Box::new(found.clone())));
    }
    let arrow = level.arrows.iter().find(|a| a.id() == id)?;
    Some(Opened::Arrow(arrow.clone()))
}

/// A box's name, from its ID.
fn label<'a>(level: &'a Level, id: &'a str) -> &'a str {
    level.find(id).map_or(id, |b| b.label.as_str())
}

/// The levels from the top down to `level`, each with its title.
fn trail(page: &MapPage, level: &Level) -> Vec<(String, String)> {
    let mut trail = vec![(level.id.clone(), level.title.clone())];
    let mut above = level.above();
    while let Some(up) = above.and_then(|id| page.level(id)) {
        trail.push((up.id.clone(), up.title.clone()));
        above = up.above();
    }
    trail.reverse();
    trail
}

/// What an outage at `vendor` does to this level, in a sentence.
fn outage(level: &Level, vendor: &str) -> String {
    let hit = level.boxes.iter().filter(|b| b.hit_by(vendor).is_some());
    format!(
        "If {vendor} went down: {} of the {} boxes here run on it or call it.",
        hit.count(),
        level.boxes.len()
    )
}

async fn load() -> Result<MapPage, String> {
    let url = format!("/data/{FILE}");
    let response = gloo_net::http::Request::get(&url)
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !response.ok() {
        return Err(format!("{url} returned {}", response.status()));
    }
    let text = response.text().await.map_err(|e| e.to_string())?;
    serde_json::from_str(&text).map_err(|e| e.to_string())
}

#[component]
pub fn System(at: Option<String>, vendor: Option<String>, open: Option<String>) -> Element {
    let page = use_resource(load);
    let view = View {
        at: at.unwrap_or_default(),
        vendor,
        open,
    };
    rsx! {
        h1 { "System" }
        crate::NotNarrowed {
            what: "The map",
            why: "it has its own levels; open a plane or a project on it.",
        }
        match &*page.read() {
            None => rsx! { p { class: "muted", "Loading the map…" } },
            Some(Err(e)) => rsx! {
                div { class: "error", role: "alert",
                    p { "Couldn't load the system map." }
                    p { class: "muted", "{e}" }
                }
            },
            Some(Ok(page)) => rsx! { Map { page: page.clone(), view } },
        }
    }
}

#[component]
fn Map(page: MapPage, view: View) -> Element {
    let Some(level) = page.level(&view.at).cloned() else {
        return rsx! {
            p { "Nothing on the map is called {view.at}. It may have been renamed or retired." }
            Link { to: View::default().route(), "All planes" }
        };
    };
    let opened = view.open.as_deref().and_then(|id| opened(&level, id));
    let trail = trail(&page, &level);
    let last = trail.len() - 1;
    let pick = view.clone();
    rsx! {
        p { class: "muted",
            "How our systems fit together today. Tap a box to look inside it, or an arrow to see what it is."
        }
        nav { class: "trail", "aria-label": "Map level",
            ol {
                for (i, (id, title)) in trail.into_iter().enumerate() {
                    li { key: "{id}",
                        if i == last {
                            span { "aria-current": "page", "{title}" }
                        } else {
                            Link { to: view.level(&id).route(), "{title}" }
                        }
                    }
                }
            }
        }
        div { class: "filters",
            label {
                "Vendor "
                select {
                    onchange: move |e| {
                        let vendor = Some(e.value()).filter(|v| !v.is_empty());
                        navigator().push(View { vendor, ..pick.clone() }.route());
                    },
                    option { value: "", selected: view.vendor.is_none(), "Every vendor" }
                    for v in page.vendors.iter() {
                        option { key: "{v}", value: "{v}", selected: view.vendor.as_ref() == Some(v), "{v}" }
                    }
                }
            }
        }
        if let Some(vendor) = &view.vendor {
            p { role: "status", "data-testid": "system-outage", "{outage(&level, vendor)}" }
        }
        if level.unwritten {
            p { "data-testid": "system-unwritten",
                strong { "Arrows not written yet. " }
                "The boxes and arrows here come from the deploy files. Calls over HTTP and outside vendors are missing until {level.title} has a docs/system.toml."
            }
        }
        div { class: if opened.is_some() { "system-view with-details" } else { "system-view" },
            div { class: "pictures",
                for (i, sheet) in level.sheets.iter().enumerate() {
                    div { key: "{level.id}/{i}",
                        if level.sheets.len() > 1 {
                            h2 { "Part {i + 1} of {level.sheets.len()}" }
                        }
                        Picture { sheet: sheet.clone(), level: level.clone(), view: view.clone() }
                    }
                }
                if level.sheets.len() > 1 {
                    p { class: "muted", "Arrows between the parts are only in the list below." }
                }
            }
            if let Some(opened) = opened.clone() {
                Details {
                    key: "{view.open.clone().unwrap_or_default()}",
                    opened,
                    level: level.clone(),
                    view: view.clone(),
                    commit: page.commit.clone(),
                }
            }
        }
        LevelList { level: level.clone(), view: view.clone() }
        if !level.idle.is_empty() {
            p { class: "muted idle", "data-testid": "system-idle",
                "Deploys nothing, so not on the map: {level.idle.join(\", \")}."
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page() -> MapPage {
        let level = |id: &str, title: &str| Level {
            id: id.into(),
            title: title.into(),
            ..Level::default()
        };
        let mut pane = level("dev/pane", "pane");
        pane.boxes = vec![
            MapBox {
                id: "worker:pane".into(),
                label: "The Worker".into(),
                runs_on: vec!["Cloudflare".into()],
                ..MapBox::default()
            },
            MapBox {
                id: "outside:pane/jim".into(),
                ..MapBox::default()
            },
        ];
        pane.arrows = vec![MapArrow {
            from: "outside:pane/jim".into(),
            to: "worker:pane".into(),
            links: vec![],
        }];
        MapPage {
            levels: vec![level(TOP, "All planes"), level("dev", "Dev plane"), pane],
            ..MapPage::default()
        }
    }

    #[test]
    fn the_trail_leads_from_the_planes_down() -> Result<(), String> {
        let page = page();
        let level = page.level("dev/pane").ok_or("no level")?;
        let titles: Vec<String> = trail(&page, level).into_iter().map(|t| t.1).collect();
        assert_eq!(titles, ["All planes", "Dev plane", "pane"]);
        Ok(())
    }

    #[test]
    fn the_address_opens_a_box_or_an_arrow() -> Result<(), String> {
        let page = page();
        let level = page.level("dev/pane").ok_or("no level")?;
        assert!(matches!(opened(level, "worker:pane"), Some(Opened::Box(_))));
        let arrow = opened(level, "outside:pane/jim>worker:pane");
        assert!(matches!(arrow, Some(Opened::Arrow(_))));
        assert_eq!(opened(level, "worker:gone"), None);
        assert_eq!(label(level, "worker:pane"), "The Worker");
        assert_eq!(label(level, "worker:gone"), "worker:gone");
        Ok(())
    }

    #[test]
    fn tapping_keeps_the_vendor() {
        let view = View {
            at: "dev".into(),
            vendor: Some("Cloudflare".into()),
            open: Some("x".into()),
        };
        let project = MapBox {
            id: "dev/pane".into(),
            opens: true,
            ..MapBox::default()
        };
        assert_eq!(
            view.tap(&project),
            View {
                at: "dev/pane".into(),
                open: None,
                ..view.clone()
            }
        );
        let part = MapBox {
            opens: false,
            ..project
        };
        assert_eq!(view.tap(&part).open.as_deref(), Some("dev/pane"));
        assert_eq!(view.tap(&part).at, "dev");
    }

    #[test]
    fn the_address_reads_back_as_the_same_view() {
        let view = View {
            at: "dev/pane".into(),
            vendor: Some("Some Vendor".into()),
            open: Some("durable-object:a/B>d1:c".into()),
        };
        for view in [view, View::default()] {
            let route = view.route();
            assert_eq!(route.to_string().parse::<Route>().ok(), Some(route));
        }
    }

    #[test]
    fn an_outage_counts_the_boxes_it_hits() -> Result<(), String> {
        let page = page();
        let level = page.level("dev/pane").ok_or("no level")?;
        assert_eq!(
            outage(level, "Cloudflare"),
            "If Cloudflare went down: 1 of the 2 boxes here run on it or call it."
        );
        Ok(())
    }
}
