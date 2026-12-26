//! Turns the map's facts into the three zoom levels: the planes, each
//! plane's projects and each project's parts. A level also has the boxes
//! next door that its own call or are called by.

use std::collections::{BTreeMap, BTreeSet};

use super::layout::{self, Item};
use super::page::{Home, Level, Link, MadeBy, MapArrow, MapBox, MapPage, PartFacts, TOP};
use super::{Outside, Part, PartKind, PartNote, SYSTEM_FILE, SystemMap, Target};
use crate::resources::vendor;

/// The planes, callers first, and how people read them.
const PLANES: [(&str, &str); 3] = [
    ("product", "Product plane"),
    ("shared", "Shared plane"),
    ("dev", "Dev plane"),
];

/// Where a part no project declares goes, such as one kept by hand.
pub(super) const NO_PROJECT: &str = "no-project";

/// Starts the ID of something we don't deploy.
const OUTSIDE: &str = "outside:";

pub fn build(map: &SystemMap, commit: &str) -> Result<MapPage, String> {
    let facts = Facts::gather(map)?;
    let mut levels = vec![facts.top()];
    for (plane, title) in PLANES {
        let projects = facts.projects(plane);
        levels.push(facts.plane(plane, title, &projects));
        levels.extend(projects.iter().map(|p| facts.project(plane, p)));
    }
    let boxes = levels.iter().flat_map(|l| &l.boxes);
    let vendors: BTreeSet<&String> = boxes
        .flat_map(|b| b.runs_on.iter().chain(&b.calls))
        .collect();
    Ok(MapPage {
        commit: commit.to_owned(),
        vendors: vendors.into_iter().cloned().collect(),
        levels,
    })
}

/// A part or something outside, before it is on any level.
struct Node {
    id: String,
    label: String,
    what: String,
    vendor: Option<String>,
    /// The projects whose level it is on. The first is its home.
    projects: Vec<String>,
    part: Option<PartFacts>,
}

struct Facts<'a> {
    map: &'a SystemMap,
    nodes: Vec<Node>,
    /// Indexes of the two nodes.
    links: Vec<(usize, usize, Link)>,
}

impl<'a> Facts<'a> {
    fn gather(map: &'a SystemMap) -> Result<Self, String> {
        let mut notes: BTreeMap<String, &PartNote> = BTreeMap::new();
        for file in map.files.values() {
            for note in file.parts.iter().filter(|n| n.target != Some(Target::New)) {
                let part = map.parts.find(&note.name);
                let part = part.map_err(|e| format!("part `{}`: {e}", note.name))?;
                notes.insert(part.full_name(), note);
            }
        }
        let parts = map.parts.iter();
        let nodes = parts
            .map(|p| part_node(map, p, notes.get(&p.full_name()).copied()))
            .collect();
        let mut facts = Self {
            map,
            nodes,
            links: Vec::new(),
        };
        facts.bindings();
        facts.calls()?;
        Ok(facts)
    }

    fn at(&self, id: &str) -> Option<usize> {
        self.nodes.iter().position(|n| n.id == id)
    }

    fn link(&mut self, from: usize, to: usize, made_by: MadeBy) {
        let link = Link {
            from: self.nodes[from].label.clone(),
            to: self.nodes[to].label.clone(),
            made_by,
        };
        self.links.push((from, to, link));
    }

    fn bindings(&mut self) {
        let map = self.map;
        for b in &map.bindings {
            let Some(from) = map.parts.find(&b.from).ok().map(Part::full_name) else {
                continue;
            };
            self.binding(&from, &format!("worker:{}", b.to), &b.source);
        }
        for u in &map.uses {
            self.binding(&u.from, &u.to, &u.source);
        }
    }

    /// An arrow a deploy file makes. An end no file declares is still
    /// drawn, as something outside, so the arrow isn't lost.
    fn binding(&mut self, from: &str, to: &str, source: &str) {
        let project = source.split('/').next().unwrap_or_default();
        let ends = [from, to].map(|id| {
            self.at(id).unwrap_or_else(|| {
                let name = id.split_once(':').map_or(id, |(_, name)| name);
                self.nodes.push(Node {
                    id: id.to_owned(),
                    label: name.to_owned(),
                    what: "Not declared in the repo".to_owned(),
                    vendor: None,
                    projects: vec![project.to_owned()],
                    part: None,
                });
                self.nodes.len() - 1
            })
        });
        let source = source.to_owned();
        self.link(ends[0], ends[1], MadeBy::Binding { source });
    }

    fn calls(&mut self) -> Result<(), String> {
        let map = self.map;
        for (project, file) in &map.files {
            let nodes = file.outside.iter().map(|o| outside_node(project, o));
            self.nodes.extend(nodes);
            for call in file.calls.iter().filter(|c| c.is_today()) {
                let [from, to] = [&call.from, &call.to].map(|name| {
                    self.at(&outside_id(project, name)).map_or_else(
                        || {
                            let part = map.parts.find(name);
                            let part = part.map_err(|e| format!("{project}: `{name}`: {e}"))?;
                            let missing = || format!("{project}: `{name}` has no box");
                            self.at(&part.full_name()).ok_or_else(missing)
                        },
                        Ok,
                    )
                });
                let made_by = MadeBy::Written {
                    source: format!("{project}/{SYSTEM_FILE}"),
                    how: call.how.clone(),
                    carries: call.carries.clone(),
                    data: call.data,
                };
                self.link(from?, to?, made_by);
            }
        }
        Ok(())
    }

    /// The plane a project is in. One that doesn't say is in the dev plane,
    /// like the repo's root (planes.md).
    fn plane_of(&self, project: &str) -> &'static str {
        let named = self.map.planes.get(project).map(String::as_str);
        let known = PLANES.into_iter().find(|(id, _)| Some(*id) == named);
        known.map_or("dev", |(id, _)| id)
    }

    fn unwritten(&self, project: &str) -> bool {
        project != NO_PROJECT && !self.map.files.contains_key(project)
    }

    fn level_of(&self, project: &str) -> String {
        format!("{}/{project}", self.plane_of(project))
    }

    /// The projects in `plane` with something on the map.
    fn projects(&self, plane: &str) -> Vec<String> {
        let all: BTreeSet<&String> = self.nodes.iter().flat_map(|n| &n.projects).collect();
        let here = all.into_iter().filter(|p| self.plane_of(p) == plane);
        here.cloned().collect()
    }

    fn top(&self) -> Level {
        let boxes = PLANES.map(|(plane, title)| {
            let projects = self.projects(plane);
            let inside = |n: &Node| n.projects.iter().any(|p| projects.contains(p));
            MapBox {
                id: plane.to_owned(),
                label: title.to_owned(),
                what: count(projects.len(), "project"),
                opens: true,
                ..self.vendors(inside)
            }
        });
        let arrows = self.arrows(|from, to| {
            let ends = [from, owner(from, to)];
            let [from, to] = ends.map(|n| self.plane_of(home(n)).to_owned());
            Some((from, to))
        });
        finish(
            TOP.to_owned(),
            "All planes".to_owned(),
            boxes.into(),
            arrows,
        )
    }

    fn plane(&self, plane: &str, title: &str, projects: &[String]) -> Level {
        let here = |level: &str| level.split('/').next() == Some(plane);
        let arrows = self.arrows(|from, to| {
            let [from, to] = [from, owner(from, to)].map(|n| self.level_of(home(n)));
            (here(&from) || here(&to)).then_some((from, to))
        });
        let mut ids: Vec<String> = projects.iter().map(|p| self.level_of(p)).collect();
        add_ends(&mut ids, &arrows);
        let boxes = ids.iter().map(|id| self.project_box(id, plane)).collect();
        let named = self.map.planes.iter().filter(|(_, p)| *p == plane);
        let idle = named.map(|(project, _)| project);
        Level {
            idle: idle.filter(|p| !projects.contains(p)).cloned().collect(),
            ..finish(plane.to_owned(), title.to_owned(), boxes, arrows)
        }
    }

    /// The box of the project whose level is `id`, seen from `plane`.
    fn project_box(&self, id: &str, plane: &str) -> MapBox {
        let (own_plane, project) = id.split_once('/').unwrap_or(("dev", id));
        let inside = |n: &Node| n.projects.iter().any(|p| p == project);
        let parts = self.nodes.iter().filter(|n| inside(n) && n.part.is_some());
        let title = PLANES.iter().find(|(p, _)| *p == own_plane);
        let title = title.map_or(own_plane, |(_, title)| title);
        MapBox {
            id: id.to_owned(),
            label: project_title(project),
            what: count(parts.count(), "part"),
            opens: true,
            elsewhere: (own_plane != plane).then(|| Home {
                level: own_plane.to_owned(),
                title: title.to_owned(),
            }),
            unwritten: self.unwritten(project),
            ..self.vendors(inside)
        }
    }

    fn project(&self, plane: &str, project: &str) -> Level {
        let here = |n: &Node| n.projects.iter().any(|p| p == project);
        let arrows = self
            .arrows(|from, to| (here(from) || here(to)).then(|| (from.id.clone(), to.id.clone())));
        let own = self.nodes.iter().filter(|n| here(n));
        let mut ids: Vec<String> = own.map(|n| n.id.clone()).collect();
        add_ends(&mut ids, &arrows);
        let nodes = ids.iter().filter_map(|id| self.at(id));
        let boxes = nodes.map(|i| self.part_box(i, project)).collect();
        Level {
            unwritten: self.unwritten(project),
            ..finish(
                format!("{plane}/{project}"),
                project_title(project),
                boxes,
                arrows,
            )
        }
    }

    /// A part's box, seen from `project`'s level.
    fn part_box(&self, at: usize, project: &str) -> MapBox {
        let node = &self.nodes[at];
        let elsewhere = !node.projects.iter().any(|p| p == project);
        MapBox {
            id: node.id.clone(),
            label: node.label.clone(),
            what: node.what.clone(),
            elsewhere: elsewhere.then(|| Home {
                level: self.level_of(home(node)),
                title: project_title(home(node)),
            }),
            runs_on: node.vendor.iter().cloned().collect(),
            part: node.part.clone(),
            ..self.vendors(|n| n.id == node.id)
        }
    }

    /// A box with only the vendors of the nodes `inside` it: who runs our
    /// parts, and who they call.
    fn vendors(&self, inside: impl Fn(&Node) -> bool) -> MapBox {
        let names = |found: BTreeSet<&String>| found.into_iter().cloned().collect();
        let ours = self.nodes.iter().filter(|n| inside(n) && n.part.is_some());
        let runs_on = ours.filter_map(|n| n.vendor.as_ref()).collect();
        let called = self.links.iter().filter_map(|(from, to, _)| {
            let to = &self.nodes[*to];
            (inside(&self.nodes[*from]) && to.part.is_none()).then_some(to.vendor.as_ref()?)
        });
        MapBox {
            runs_on: names(runs_on),
            calls: names(called.collect()),
            ..MapBox::default()
        }
    }

    /// The links as arrows between boxes: `ends` names the two boxes of a
    /// link, or `None` when it isn't on the level.
    fn arrows(&self, ends: impl Fn(&Node, &Node) -> Option<(String, String)>) -> Vec<MapArrow> {
        let mut arrows: Vec<MapArrow> = Vec::new();
        for (from, to, link) in &self.links {
            let Some((from, to)) = ends(&self.nodes[*from], &self.nodes[*to]) else {
                continue;
            };
            if from == to {
                continue;
            }
            match arrows.iter_mut().find(|a| a.from == from && a.to == to) {
                Some(arrow) if arrow.links.contains(link) => {}
                Some(arrow) => arrow.links.push(link.clone()),
                None => arrows.push(MapArrow {
                    from,
                    to,
                    links: vec![link.clone()],
                }),
            }
        }
        arrows
    }
}

/// Lay the level out.
fn finish(id: String, title: String, boxes: Vec<MapBox>, arrows: Vec<MapArrow>) -> Level {
    let at = |id: &str| boxes.iter().position(|b| b.id == id);
    let pairs: Vec<(usize, usize)> = arrows
        .iter()
        .filter_map(|a| Some((at(&a.from)?, at(&a.to)?)))
        .collect();
    let items: Vec<Item> = boxes.iter().map(item).collect();
    let sheets = layout::sheets(&items, &pairs);
    Level {
        id,
        title,
        boxes,
        arrows,
        sheets,
        ..Level::default()
    }
}

/// The words on a box.
fn item(b: &MapBox) -> Item {
    let mut small = vec![b.what.clone()];
    if !b.opens {
        small.extend(b.runs_on.iter().cloned());
    }
    if let Some(home) = &b.elsewhere {
        small.push(format!("in {}", home.title));
    }
    if b.unwritten {
        small.push("Arrows not written yet".to_owned());
    }
    Item {
        id: b.id.clone(),
        name: b.label.clone(),
        small,
    }
}

/// Add the boxes next door: the ends of `arrows` that aren't in `ids`.
fn add_ends(ids: &mut Vec<String>, arrows: &[MapArrow]) {
    for end in arrows.iter().flat_map(|a| [&a.from, &a.to]) {
        if !ids.contains(end) {
            ids.push(end.clone());
        }
    }
}

fn home(node: &Node) -> &str {
    node.projects.first().map_or(NO_PROJECT, String::as_str)
}

/// Whose box `to` is in, seen from its caller: something two projects share
/// is with the caller, so there is no arrow between the two for it.
fn owner<'n>(from: &'n Node, to: &'n Node) -> &'n Node {
    let shared = to.projects.iter().any(|p| p == home(from));
    if shared { from } else { to }
}

fn project_title(project: &str) -> String {
    if project == NO_PROJECT {
        "No project".to_owned()
    } else {
        project.to_owned()
    }
}

fn count(n: usize, word: &str) -> String {
    let s = if n == 1 { "" } else { "s" };
    format!("{n} {word}{s}")
}

fn part_node(map: &SystemMap, part: &Part, note: Option<&PartNote>) -> Node {
    let written = note.and_then(|n| n.why.clone());
    let projects = if part.projects.is_empty() {
        vec![NO_PROJECT.to_owned()]
    } else {
        part.projects.clone()
    };
    Node {
        id: part.full_name(),
        label: note
            .and_then(|n| n.label.clone())
            .unwrap_or_else(|| plain_label(part)),
        what: part.kind.label().to_owned(),
        vendor: Some(vendor(part.kind.id()).to_owned()),
        projects,
        part: Some(PartFacts {
            name: part.name.clone(),
            projects: part.projects.clone(),
            sources: part.sources.clone(),
            why: written.or_else(|| map.purposes.get(&part.name).cloned()),
            decisions: note.map(|n| n.decisions.clone()).unwrap_or_default(),
        }),
    }
}

/// A name people can read when no file gives one: a class or binding
/// without its Worker, a resource ID as the folder that deploys it, and
/// anything else without our prefix. What isn't a Worker or a site says what
/// it is, since a Worker and its database often share a name.
fn plain_label(part: &Part) -> String {
    let own = part.name.rsplit('/').next().unwrap_or(&part.name);
    if matches!(part.kind, PartKind::DurableObject | PartKind::Kv) {
        return own.to_owned();
    }
    let deploys = |s: &&String| s.ends_with("/wrangler.toml");
    let folder = part.sources.iter().find(deploys);
    // `pane/cloudflare` says less than `pane`.
    let folder = folder.and_then(|s| s.rsplit('/').skip(1).find(|f| *f != "cloudflare"));
    let short = match folder {
        Some(folder) if part.name.starts_with("jhr-") => folder,
        _ => part.name.strip_prefix("jimhillr-").unwrap_or(&part.name),
    };
    if matches!(part.kind, PartKind::Worker | PartKind::Pages) {
        short.to_owned()
    } else {
        format!("{short} {}", part.kind.label().to_lowercase())
    }
}

fn outside_id(project: &str, id: &str) -> String {
    format!("{OUTSIDE}{project}/{id}")
}

fn outside_node(project: &str, outside: &Outside) -> Node {
    let what = if outside.vendor.is_some() {
        "Outside service"
    } else {
        "People"
    };
    Node {
        id: outside_id(project, &outside.id),
        label: outside.label.clone(),
        what: what.to_owned(),
        vendor: outside.vendor.clone(),
        projects: vec![project.to_owned()],
        part: None,
    }
}

#[cfg(test)]
mod tests {
    use super::super::page::Level;
    use super::super::{Binding, Call, Parts, SystemFile, Use};
    use super::*;
    use crate::resources::{Declared, Resources};

    /// A product with a file, a shared service without one and a dev-plane
    /// Worker that calls it, plus a site kept by hand.
    fn map() -> SystemMap {
        let mut r = Resources::default();
        let live = "bear/live/wrangler.toml";
        for (kind, name, project, source) in [
            ("pages", "jimhillr-bear", "bear", "bear/wrangler.toml"),
            ("worker", "jhr-sv-p1-aaaaaaaa", "bear", live),
            ("durable-object", "jhr-sv-p1-aaaaaaaa/Board", "bear", live),
            ("d1", "jimhillr-bear", "bear", live),
            ("worker", "jimhillr-tel", "tel", "tel/wrangler.toml"),
            ("r2", "jimhillr-kept", "tel", "tel/wrangler.toml"),
            ("r2", "jimhillr-kept", "bear", live),
            ("worker", "jimhillr-pane", "pane", "pane/wrangler.toml"),
        ] {
            r.declare(kind, name, Declared::Iac, (project, source));
        }
        r.declare(
            "pages",
            "old-home",
            Declared::Keep,
            ("", "standards/r.toml"),
        );
        let uses = [
            ("worker:jhr-sv-p1-aaaaaaaa", "d1:jimhillr-bear"),
            ("worker:jhr-sv-p1-aaaaaaaa", "r2:jimhillr-kept"),
            (
                "worker:jhr-sv-p1-aaaaaaaa",
                "durable-object:jhr-sv-p1-aaaaaaaa/Board",
            ),
        ];
        let file = SystemFile {
            parts: vec![PartNote {
                name: "jimhillr-bear".into(),
                label: Some("The site".into()),
                why: Some("Fans read it.".into()),
                decisions: vec!["bear/docs/decisions/0001-x.md".into()],
                ..PartNote::default()
            }],
            outside: vec![
                Outside {
                    id: "scores".into(),
                    label: "Scores".into(),
                    vendor: Some("BALLDONTLIE".into()),
                },
                Outside {
                    id: "fans".into(),
                    label: "Fans".into(),
                    vendor: None,
                },
            ],
            calls: vec![
                call("jhr-sv-p1-aaaaaaaa", "scores", None),
                call("fans", "jimhillr-bear", None),
                call("jimhillr-bear", "jimhillr-tel", None),
                call("jimhillr-bear", "not-yet", Some(Target::New)),
            ],
        };
        let planes = [
            ("bear", "product"),
            ("tel", "shared"),
            ("pane", "dev"),
            ("lib", "shared"),
        ];
        SystemMap {
            parts: Parts::from_resources(&r),
            bindings: ["jimhillr-tel", "gone"]
                .map(|to| Binding {
                    from: "jimhillr-pane".into(),
                    to: to.into(),
                    source: "pane/wrangler.toml".into(),
                })
                .into(),
            uses: uses
                .map(|(from, to)| Use {
                    from: from.into(),
                    to: to.into(),
                    source: live.into(),
                })
                .into(),
            files: [("bear".to_owned(), file)].into(),
            planes: planes.map(|(p, plane)| (p.into(), plane.into())).into(),
            purposes: [("jhr-sv-p1-aaaaaaaa".into(), "Live scores".into())].into(),
        }
    }

    fn call(from: &str, to: &str, target: Option<Target>) -> Call {
        Call {
            from: from.into(),
            to: to.into(),
            target,
            ..Call::default()
        }
    }

    fn arrows(level: &Level) -> Vec<String> {
        level.arrows.iter().map(MapArrow::id).collect()
    }

    fn level(id: &str) -> Result<Level, String> {
        let page = build(&map(), "abc")?;
        page.level(id).cloned().ok_or(format!("no level {id}"))
    }

    #[test]
    fn it_opens_on_the_three_planes() -> Result<(), String> {
        let top = level(TOP)?;
        let ids: Vec<&str> = top.boxes.iter().map(|b| b.id.as_str()).collect();
        assert_eq!(ids, ["product", "shared", "dev"]);
        assert_eq!(arrows(&top), ["dev>shared", "product>shared"]);
        assert_eq!(top.above(), None);
        assert_eq!(
            top.boxes[0].hit_by("BALLDONTLIE").as_deref(),
            Some("Calls BALLDONTLIE")
        );
        assert_eq!(
            top.boxes[0].hit_by("Cloudflare").as_deref(),
            Some("Runs on Cloudflare")
        );
        assert_eq!(top.boxes[2].hit_by("BALLDONTLIE"), None);
        Ok(())
    }

    #[test]
    fn a_plane_shows_its_projects_and_who_they_touch_next_door() -> Result<(), String> {
        let shared = level("shared")?;
        assert_eq!(
            arrows(&shared),
            ["dev/pane>shared/tel", "product/bear>shared/tel"]
        );
        assert_eq!(shared.idle, ["lib"], "deploys nothing");
        assert_eq!(shared.above(), Some(TOP));
        let tel = shared.find("shared/tel").ok_or("no tel")?;
        assert_eq!((tel.what.as_str(), tel.unwritten), ("2 parts", true));
        let bear = shared.find("product/bear").ok_or("no bear")?;
        assert!(!bear.unwritten);
        let home = bear.elsewhere.as_ref().map(|h| h.title.as_str());
        assert_eq!(home, Some("Product plane"));
        let dev = level("dev")?;
        assert!(dev.find("dev/no-project").is_some_and(|b| !b.unwritten));
        Ok(())
    }

    #[test]
    fn a_project_shows_its_parts_with_what_its_file_says() -> Result<(), String> {
        let bear = level("product/bear")?;
        assert_eq!(bear.above(), Some("product"));
        assert_eq!(
            arrows(&bear),
            [
                "worker:jhr-sv-p1-aaaaaaaa>d1:jimhillr-bear",
                "worker:jhr-sv-p1-aaaaaaaa>r2:jimhillr-kept",
                "worker:jhr-sv-p1-aaaaaaaa>durable-object:jhr-sv-p1-aaaaaaaa/Board",
                "worker:jhr-sv-p1-aaaaaaaa>outside:bear/scores",
                "outside:bear/fans>pages:jimhillr-bear",
                "pages:jimhillr-bear>worker:jimhillr-tel",
            ],
            "the call marked new isn't in today's design"
        );
        let site = bear.find("pages:jimhillr-bear").ok_or("no site")?;
        assert_eq!(
            (site.label.as_str(), site.what.as_str()),
            ("The site", "Site")
        );
        let facts = site.part.as_ref().ok_or("no facts")?;
        assert_eq!(facts.why.as_deref(), Some("Fans read it."));
        assert_eq!(facts.decisions.len(), 1);
        let worker = bear.find("worker:jhr-sv-p1-aaaaaaaa").ok_or("no worker")?;
        assert_eq!(worker.label, "live", "the folder that deploys it");
        assert_eq!(worker.calls, ["BALLDONTLIE"]);
        let why = worker.part.as_ref().and_then(|p| p.why.as_deref());
        assert_eq!(why, Some("Live scores"), "from its resource record");
        let store = bear.find("d1:jimhillr-bear");
        assert_eq!(store.map(|b| b.label.as_str()), Some("bear database"));
        let class = bear.find("durable-object:jhr-sv-p1-aaaaaaaa/Board");
        assert_eq!(class.map(|b| b.label.as_str()), Some("Board"));
        let scores = bear.find("outside:bear/scores").ok_or("no scores")?;
        assert_eq!(scores.runs_on, ["BALLDONTLIE"]);
        let fans = bear.find("outside:bear/fans").ok_or("no fans")?;
        assert_eq!((fans.what.as_str(), fans.runs_on.len()), ("People", 0));
        let tel = bear.find("worker:jimhillr-tel").ok_or("no tel")?;
        assert_eq!(
            tel.elsewhere.as_ref().map(|h| h.level.as_str()),
            Some("shared/tel")
        );
        Ok(())
    }

    #[test]
    fn a_binding_to_something_undeclared_is_still_drawn() -> Result<(), String> {
        let pane = level("dev/pane")?;
        let gone = pane.find("worker:gone").ok_or("no gone")?;
        assert_eq!(gone.what, "Not declared in the repo");
        assert!(pane.unwritten);
        Ok(())
    }

    #[test]
    fn a_name_that_is_not_there_is_an_error() {
        let mut m = map();
        if let Some(file) = m.files.get_mut("bear") {
            file.calls.push(call("jimhillr-bear", "nowhere", None));
        }
        let error = build(&m, "abc").err();
        assert!(error.is_some_and(|e| e.contains("`nowhere`")));
    }

    #[test]
    fn the_page_round_trips_as_json() -> Result<(), String> {
        let page = build(&map(), "abc")?;
        assert_eq!(page.vendors, ["BALLDONTLIE", "Cloudflare"]);
        let json = serde_json::to_string(&page).map_err(|e| e.to_string())?;
        let back: MapPage = serde_json::from_str(&json).map_err(|e| e.to_string())?;
        assert_eq!(back, page);
        Ok(())
    }
}
