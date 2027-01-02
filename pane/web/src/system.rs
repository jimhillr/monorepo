//! The System page: an interactive map of how our systems fit together
//! (pane decision 0005). It draws `system-map.json`, which the snapshot
//! lays out at build time: the three planes, then a plane's projects, then
//! a project's parts. The address holds the level, the vendor filter and
//! what is open, so any view can be sent as a link. An address that names no
//! level opens the one the filter bar's choice is on, and what is outside
//! the choice fades (pane decision 0007; `pane_model::system_map::scoped`).

use dioxus::prelude::*;
use pane_model::scope::{self, Choice, Scope};
use pane_model::system_map::page::{FILE, Level, MapArrow, MapBox, MapPage, TOP};
use pane_model::system_map::scoped::Shows;

use crate::Loaded;
use crate::address::Link;
use crate::route::Route;

mod details;
mod flag;
mod list;
mod picture;

use details::Details;
use list::LevelList;
use picture::Picture;

/// [`TOP`] in an address. An address without a level is the filter bar's.
const ALL_PLANES: &str = "all";

/// The level an address names, if it does. One with only something open is
/// from before [`ALL_PLANES`], when no level meant [`TOP`].
fn named(at: Option<String>, open: Option<&str>) -> Option<String> {
    match at.filter(|at| !at.is_empty()) {
        Some(at) if at == ALL_PLANES => Some(TOP.to_owned()),
        None if open.is_some() => Some(TOP.to_owned()),
        at => at,
    }
}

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
            at: Some(if self.at == TOP {
                ALL_PLANES.to_owned()
            } else {
                self.at
            }),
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

/// What an outage at `vendor` does to the boxes shown, in a sentence.
fn outage(level: &Level, shows: &Shows, vendor: &str) -> String {
    let shown = level.boxes.iter().filter(|b| shows.has(&b.id));
    let hit = shown.filter(|b| b.hit_by(vendor).is_some());
    let faded = shows.boxes.len() < level.boxes.len();
    format!(
        "If {vendor} went down: {} of the {} boxes {} run on it or call it.",
        hit.count(),
        shows.boxes.len(),
        if faded {
            "in the projects shown"
        } else {
            "here"
        }
    )
}

/// What the filter bar's choice fades here, in a sentence; `None` when
/// nothing.
fn faded(level: &Level, shows: &Shows) -> Option<String> {
    let (shown, all) = (shows.boxes.len(), level.boxes.len());
    match shown {
        _ if shown == all => None,
        0 if !shows.idle.is_empty() => Some(format!(
            "Nothing here is in the projects shown. Deploys nothing, so not on the map: {}.",
            shows.idle.join(", ")
        )),
        0 => Some("Nothing here is in the projects shown.".to_owned()),
        _ => Some(format!(
            "{shown} of the {all} boxes here {} in the projects shown. The rest are faded.",
            if shown == 1 { "is" } else { "are" }
        )),
    }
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
    let loaded = use_context::<Memo<Loaded>>();
    let scope = crate::scope::use_scope();
    // The projects the filter bar chooses from; `None` until they load.
    let (scope, choices, unread) = match &*loaded.read() {
        Some(Ok(s)) => (scope.read().clone(), Some(scope::choices(s)), false),
        Some(Err(_)) => (Scope::default(), Some(vec![]), true),
        None if scope.read().is_all() => (Scope::default(), Some(vec![]), false),
        None => (Scope::default(), None, false),
    };
    let at = named(at, open.as_deref());
    rsx! {
        h1 { "System" }
        if unread {
            crate::NotNarrowed { what: "The map", why: "the repo snapshot didn't load." }
        }
        match (&*page.read(), choices) {
            (None, _) | (Some(Ok(_)), None) => rsx! { p { class: "muted", "Loading the map…" } },
            (Some(Err(e)), _) => rsx! {
                div { class: "error", role: "alert",
                    p { "Couldn't load the system map." }
                    p { class: "muted", "{e}" }
                }
            },
            (Some(Ok(page)), Some(choices)) => {
                let at = at.unwrap_or_else(|| page.opens_on(&scope, &choices).to_owned());
                let view = View { at, vendor, open };
                rsx! { Map { page: page.clone(), view, scope, choices } }
            }
        }
    }
}

#[component]
fn Map(page: MapPage, view: View, scope: Scope, choices: Vec<Choice>) -> Element {
    let Some(level) = page.level(&view.at).cloned() else {
        return rsx! {
            p { "Nothing on the map is called {view.at}. It may have been renamed or retired." }
            Link { to: View::default().route(), "All planes" }
        };
    };
    let opened = view.open.as_deref().and_then(|id| opened(&level, id));
    let trail = trail(&page, &level);
    let last = trail.len() - 1;
    let shows = level.shows(&scope, &choices);
    // The level the choice opens, offered where it shows nothing.
    let elsewhere = page
        .level(page.opens_on(&scope, &choices))
        .filter(|l| shows.boxes.is_empty() && l.id != level.id)
        .map(|l| (view.level(&l.id).route(), l.title.clone()));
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
        if let Some(faded) = faded(&level, &shows) {
            p { role: "status", "data-testid": "system-scope",
                "{faded} "
                if let Some((to, title)) = elsewhere {
                    Link { to, "Open {title}" }
                }
            }
        }
        if let Some(vendor) = view.vendor.as_ref().filter(|_| !shows.boxes.is_empty()) {
            p { role: "status", "data-testid": "system-outage", "{outage(&level, &shows, vendor)}" }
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
                        Picture {
                            sheet: sheet.clone(),
                            level: level.clone(),
                            view: view.clone(),
                            shows: shows.clone(),
                        }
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
        if !shows.boxes.is_empty() {
            LevelList { level: level.clone(), view: view.clone(), shows: shows.clone() }
        }
        // With nothing shown, the line above the map says it.
        if !shows.idle.is_empty() && !shows.boxes.is_empty() {
            p { class: "muted idle", "data-testid": "system-idle",
                "Deploys nothing, so not on the map: {shows.idle.join(\", \")}."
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
            let route = view.clone().route();
            let read = route.to_string().parse::<Route>().ok();
            assert_eq!(read.as_ref(), Some(&route));
            let Some(Route::System { at, .. }) = read else {
                panic!("not the System page");
            };
            assert_eq!(named(at, None), Some(view.at));
        }
    }

    #[test]
    fn an_address_without_a_level_leaves_it_to_the_filter() {
        assert_eq!(named(None, None), None);
        assert_eq!(named(Some(String::new()), None), None);
        assert_eq!(named(Some("dev".into()), None).as_deref(), Some("dev"));
        assert_eq!(named(None, Some("product>shared")).as_deref(), Some(TOP));
    }

    #[test]
    fn it_says_what_is_faded() {
        let page = page();
        let level = page.level("dev/pane").cloned().unwrap_or_default();
        let says = |boxes: &[&str], idle: &[&str]| {
            let shows = Shows {
                boxes: boxes.iter().map(|b| (*b).to_owned()).collect(),
                idle: idle.iter().map(|p| (*p).to_owned()).collect(),
            };
            faded(&level, &shows)
        };
        assert_eq!(says(&["worker:pane", "outside:pane/jim"], &[]), None);
        assert_eq!(
            says(&["worker:pane"], &["cost"]).as_deref(),
            Some("1 of the 2 boxes here is in the projects shown. The rest are faded.")
        );
        assert_eq!(
            says(&[], &[]).as_deref(),
            Some("Nothing here is in the projects shown.")
        );
        assert_eq!(
            says(&[], &["cost", "risk"]).as_deref(),
            Some(
                "Nothing here is in the projects shown. Deploys nothing, so not on the map: cost, risk."
            )
        );
    }

    #[test]
    fn an_outage_counts_the_boxes_it_hits() -> Result<(), String> {
        let page = page();
        let level = page.level("dev/pane").ok_or("no level")?;
        let all = level.shows(&Scope::default(), &[]);
        assert_eq!(
            outage(level, &all, "Cloudflare"),
            "If Cloudflare went down: 1 of the 2 boxes here run on it or call it."
        );
        let one = Shows {
            boxes: ["outside:pane/jim".to_owned()].into(),
            idle: vec![],
        };
        assert_eq!(
            outage(level, &one, "Cloudflare"),
            "If Cloudflare went down: 0 of the 1 boxes in the projects shown run on it or call it."
        );
        Ok(())
    }
}
