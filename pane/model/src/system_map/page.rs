//! What the System page draws: `system-map.json`, written beside
//! `snapshot.json` and loaded only when the page opens. The snapshot works
//! out every level and its layout ([`MapPage::build`]), so the page has
//! nothing left to decide but what is open.

use serde::{Deserialize, Serialize};

pub use super::layout::MOST_BOXES;
use super::{Sensitivity, SystemMap, levels};

/// The file's name, beside `snapshot.json`.
pub const FILE: &str = "system-map.json";

/// The level the page opens on: the three planes.
pub const TOP: &str = "";

/// Every level of today's design.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MapPage {
    /// The commit it was made from, for links to files.
    pub commit: String,
    /// Everyone who runs something on the map, for the vendor filter.
    pub vendors: Vec<String>,
    pub levels: Vec<Level>,
}

impl MapPage {
    /// Every level of `map`, laid out.
    ///
    /// # Errors
    ///
    /// When a system file names a part that isn't there (SYS-001 catches it
    /// in the audit first).
    pub fn build(map: &SystemMap, commit: &str) -> Result<Self, String> {
        levels::build(map, commit)
    }

    #[must_use]
    pub fn level(&self, id: &str) -> Option<&Level> {
        self.levels.iter().find(|l| l.id == id)
    }
}

/// One zoom level: the planes, a plane's projects or a project's parts.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Level {
    /// [`TOP`], `<plane>` or `<plane>/<project>`.
    pub id: String,
    pub title: String,
    pub boxes: Vec<MapBox>,
    pub arrows: Vec<MapArrow>,
    /// The pictures: one, or several when one would show too many boxes.
    pub sheets: Vec<Sheet>,
    /// A project whose `docs/system.toml` isn't written yet, so only the
    /// arrows its deploy files make are here.
    #[serde(default)]
    pub unwritten: bool,
    /// A plane's projects that deploy nothing, so they have no box.
    #[serde(default)]
    pub idle: Vec<String>,
}

impl Level {
    /// The level above, or `None` at the top.
    #[must_use]
    pub fn above(&self) -> Option<&str> {
        if self.id == TOP {
            return None;
        }
        Some(self.id.rsplit_once('/').map_or(TOP, |(plane, _)| plane))
    }

    #[must_use]
    pub fn find(&self, id: &str) -> Option<&MapBox> {
        self.boxes.iter().find(|b| b.id == id)
    }
}

/// A box: a plane, a project, a part or something outside.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MapBox {
    /// The level a plane or project opens, or the part's full name.
    pub id: String,
    pub label: String,
    /// What it is, in a word or two: `Worker`, `4 parts`.
    pub what: String,
    /// Whether tapping it opens the level named by `id`.
    #[serde(default)]
    pub opens: bool,
    /// The level it lives on, when that isn't this one.
    #[serde(default)]
    pub elsewhere: Option<Home>,
    /// Who runs it, or what is inside it.
    #[serde(default)]
    pub runs_on: Vec<String>,
    /// Outside vendors it calls, or that something inside it calls.
    #[serde(default)]
    pub calls: Vec<String>,
    /// For a project: its arrows aren't written yet.
    #[serde(default)]
    pub unwritten: bool,
    /// What a part's details show; `None` for a plane, a project or
    /// something outside.
    #[serde(default)]
    pub part: Option<PartFacts>,
}

impl MapBox {
    /// What an outage at `vendor` does to it, or `None` when nothing we
    /// know of.
    #[must_use]
    pub fn hit_by(&self, vendor: &str) -> Option<String> {
        let has = |list: &[String]| list.iter().any(|v| v == vendor);
        if has(&self.runs_on) {
            Some(format!("Runs on {vendor}"))
        } else if has(&self.calls) {
            Some(format!("Calls {vendor}"))
        } else {
            None
        }
    }
}

/// Another level a box belongs to.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Home {
    pub level: String,
    /// The project or plane, as people read it.
    pub title: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartFacts {
    /// Its live name.
    pub name: String,
    /// The projects that declare it; none for one kept by hand.
    pub projects: Vec<String>,
    /// The files that declare it, from the repo root.
    pub sources: Vec<String>,
    /// Why it exists, from its project's system file or its resource record.
    pub why: Option<String>,
    /// Decision records, from the repo root.
    pub decisions: Vec<String>,
}

/// An arrow as drawn: every call and binding from one box to another.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MapArrow {
    pub from: String,
    pub to: String,
    pub links: Vec<Link>,
}

impl MapArrow {
    /// Its name in the page's address.
    #[must_use]
    pub fn id(&self) -> String {
        format!("{}>{}", self.from, self.to)
    }
}

/// One call or binding.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Link {
    /// The labels of the two parts, which on a wider level aren't the two
    /// boxes.
    pub from: String,
    pub to: String,
    pub made_by: MadeBy,
}

/// Where an arrow comes from, since one a person wrote can be missing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", tag = "by")]
pub enum MadeBy {
    /// A binding in a deploy file.
    Binding { source: String },
    /// A `[[call]]` in a project's system file. What it leaves out shows as
    /// "Not written down".
    Written {
        source: String,
        how: Option<String>,
        carries: Option<String>,
        data: Option<Sensitivity>,
    },
}

/// One picture. Lengths are SVG units, about a pixel each on a phone.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sheet {
    pub width: i32,
    pub height: i32,
    pub boxes: Vec<Placed>,
    pub arrows: Vec<Routed>,
}

/// Where a box goes, and its words broken into lines that fit.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Placed {
    pub id: String,
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub name: Vec<String>,
    pub small: Vec<String>,
}

/// Where an arrow goes: straight between each two points, its head at the
/// last, pointing down.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Routed {
    pub from: String,
    pub to: String,
    pub points: Vec<Point>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}
