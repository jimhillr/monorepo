//! The system map: how our systems fit together (pane decision 0005).
//!
//! The deploy files give the boxes ([`Parts`]) and the arrows their
//! bindings make ([`Binding`]). What they can't say is in each project's
//! `docs/system.toml` ([`SystemFile`]): calls over HTTP, outside vendors,
//! why each part exists and the target design. `chores system-map check`
//! holds the two together (SYS-001 to SYS-005), and the System page draws
//! them. The format is in `standards/docs/system-diagrams.md`.

use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::resources::{Declared, Resources};

mod layout;
mod levels;
pub mod page;
pub mod scoped;

/// Where a project keeps its file, from the project's folder.
pub const SYSTEM_FILE: &str = "docs/system.toml";

/// One project's `docs/system.toml`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SystemFile {
    #[serde(default, rename = "part")]
    pub parts: Vec<PartNote>,
    #[serde(default, rename = "outside")]
    pub outside: Vec<Outside>,
    #[serde(default, rename = "call")]
    pub calls: Vec<Call>,
}

/// What a deploy file can't say about one part.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PartNote {
    /// Its live name, as [`Parts::find`] reads it. A part marked
    /// [`Target::New`] may have a name no deploy file declares yet.
    pub name: String,
    /// The words on its box.
    #[serde(default)]
    pub label: Option<String>,
    /// One line on why it exists.
    #[serde(default)]
    pub why: Option<String>,
    /// Decision records, from the repo root.
    #[serde(default)]
    pub decisions: Vec<String>,
    /// The name of its surface in the project's risk files.
    #[serde(default)]
    pub surface: Option<String>,
    #[serde(default)]
    pub target: Option<Target>,
    /// The to-do that gets it to its target, from the repo root.
    #[serde(default)]
    pub todo: Option<String>,
}

/// Something we don't deploy that a part calls, or that calls it: a
/// vendor's API, a public feed, or the people who use the product.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Outside {
    /// How calls in the same file name it.
    pub id: String,
    pub label: String,
    /// Who runs it. Left out for people.
    #[serde(default)]
    pub vendor: Option<String>,
}

/// One arrow no binding shows. A fact left out reads "Not written down" on
/// the page, never "None".
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Call {
    /// A part's name, or an [`Outside`] `id` of the same file.
    pub from: String,
    /// The same as `from`.
    pub to: String,
    /// The protocol and how the caller proves who it is.
    #[serde(default)]
    pub how: Option<String>,
    #[serde(default)]
    pub carries: Option<String>,
    #[serde(default)]
    pub data: Option<Sensitivity>,
    #[serde(default)]
    pub target: Option<Target>,
    /// The to-do that gets it to its target, from the repo root.
    #[serde(default)]
    pub todo: Option<String>,
}

impl Call {
    /// Whether it happens today, whatever the target says.
    #[must_use]
    pub fn is_today(&self) -> bool {
        self.target != Some(Target::New)
    }
}

/// How sensitive what a call carries is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Sensitivity {
    Public,
    Internal,
    Personal,
    Secret,
}

/// How a part or a call differs in the target design. One without it is
/// the same today and in the target.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Target {
    New,
    Changing,
    Leaving,
}

/// The kinds of resource that are a box on the map.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PartKind {
    Worker,
    Pages,
    DurableObject,
    Container,
    D1,
    Kv,
    R2,
    Queue,
}

impl PartKind {
    const ALL: [Self; 8] = [
        Self::Worker,
        Self::Pages,
        Self::DurableObject,
        Self::Container,
        Self::D1,
        Self::Kv,
        Self::R2,
        Self::Queue,
    ];

    /// Its kind in the resources inventory.
    #[must_use]
    pub fn id(self) -> &'static str {
        match self {
            Self::Worker => "worker",
            Self::Pages => "pages",
            Self::DurableObject => "durable-object",
            Self::Container => "container",
            Self::D1 => "d1",
            Self::Kv => "kv",
            Self::R2 => "r2",
            Self::Queue => "queue",
        }
    }

    /// Its name on the map.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Worker => "Worker",
            Self::Pages => "Site",
            Self::DurableObject => "Durable Object",
            Self::Container => "Container",
            Self::D1 => "Database",
            Self::Kv => "Key-value store",
            Self::R2 => "Bucket",
            Self::Queue => "Queue",
        }
    }

    fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.id() == id)
    }

    /// Whether it runs our code, rather than keeping data.
    #[must_use]
    pub fn runs_code(self) -> bool {
        match self {
            Self::Worker | Self::Pages | Self::DurableObject | Self::Container => true,
            Self::D1 | Self::Kv | Self::R2 | Self::Queue => false,
        }
    }
}

/// One box the deploy files declare.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Part {
    pub kind: PartKind,
    /// The live name, as the resources inventory has it.
    pub name: String,
    /// The projects whose files declare it.
    pub projects: Vec<String>,
    /// The files that declare it, from the repo root.
    pub sources: Vec<String>,
}

impl Part {
    /// The name that finds this part and no other: `d1:jimhillr-bear-down`.
    #[must_use]
    pub fn full_name(&self) -> String {
        format!("{}:{}", self.kind.id(), self.name)
    }
}

/// Why a name in a file isn't one part.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NameError {
    /// No deploy file declares it.
    Unknown,
    /// Several parts share it; their full names.
    Shared(Vec<String>),
}

impl fmt::Display for NameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unknown => write!(f, "no deploy file declares it"),
            Self::Shared(names) => write!(f, "write which one: {}", names.join(" or ")),
        }
    }
}

impl std::error::Error for NameError {}

/// Every part the deploy files declare.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Parts(Vec<Part>);

impl Parts {
    /// The parts among the inventory's resources. A retired resource is not
    /// one, nor is a schedule, a DNS record or a setting.
    #[must_use]
    pub fn from_resources(resources: &Resources) -> Self {
        let live = resources
            .rows
            .iter()
            .filter(|r| matches!(r.declared, Declared::Iac | Declared::Keep));
        Self(
            live.filter_map(|r| {
                Some(Part {
                    kind: PartKind::from_id(&r.kind)?,
                    name: r.name.clone(),
                    projects: r.projects.clone(),
                    sources: r.sources.clone(),
                })
            })
            .collect(),
        )
    }

    pub fn iter(&self) -> impl Iterator<Item = &Part> {
        self.0.iter()
    }

    /// The part a file means by `name`: a live name, or `<kind>:<name>`.
    /// When a site and its database share a live name, the bare name means
    /// the one that runs code.
    ///
    /// # Errors
    ///
    /// When no part has the name, or it could still mean several.
    pub fn find(&self, name: &str) -> Result<&Part, NameError> {
        if let Some((kind, bare)) = name.split_once(':')
            && let Some(kind) = PartKind::from_id(kind)
        {
            let found = self.iter().find(|p| p.kind == kind && p.name == bare);
            return found.ok_or(NameError::Unknown);
        }
        let named: Vec<&Part> = self.iter().filter(|p| p.name == name).collect();
        let running: Vec<&Part> = named
            .iter()
            .copied()
            .filter(|p| p.kind.runs_code())
            .collect();
        match (named.as_slice(), running.as_slice()) {
            ([], _) => Err(NameError::Unknown),
            ([one], _) | (_, [one]) => Ok(one),
            _ => Err(NameError::Shared(
                named.iter().map(|p| p.full_name()).collect(),
            )),
        }
    }
}

/// One arrow a deploy file declares: a Worker's service binding, which lets
/// it call another Worker. Bindings to what a Worker keeps are [`Use`]s.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Binding {
    /// The Worker that calls.
    pub from: String,
    /// The Worker it calls.
    pub to: String,
    /// The deploy file, from the repo root.
    pub source: String,
}

/// An arrow to or from something a Worker or site keeps or starts: its
/// database, bucket, queue, Durable Object or Container.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Use {
    /// A part, by its full name.
    pub from: String,
    /// The same as `from`.
    pub to: String,
    /// The deploy file, from the repo root.
    pub source: String,
}

/// Everything the map is made from, before any layout.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SystemMap {
    pub parts: Parts,
    pub bindings: Vec<Binding>,
    pub uses: Vec<Use>,
    /// Each project's file. A project without one is still on the map.
    pub files: BTreeMap<String, SystemFile>,
    /// Every project and the plane its `docs/project.toml` names.
    pub planes: BTreeMap<String, String>,
    /// What each resource ID is for, from its resource record (NAM-203).
    pub purposes: BTreeMap<String, String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parts() -> Parts {
        let mut r = Resources::default();
        for (kind, name, declared) in [
            ("pages", "bear", Declared::Iac),
            ("d1", "bear", Declared::Iac),
            ("worker", "twin", Declared::Iac),
            ("pages", "twin", Declared::Iac),
            ("durable-object", "live/Board", Declared::Iac),
            ("container", "odds", Declared::Iac),
            ("r2", "kept", Declared::Keep),
            ("pages", "old", Declared::Retired),
            ("cron", "live/0 * * * *", Declared::Iac),
        ] {
            r.declare(kind, name, declared, ("bear_down", "x"));
        }
        Parts::from_resources(&r)
    }

    #[test]
    fn parts_are_the_deployed_resources() {
        let names: Vec<String> = parts().iter().map(Part::full_name).collect();
        assert_eq!(
            names,
            [
                "pages:bear",
                "d1:bear",
                "worker:twin",
                "pages:twin",
                "durable-object:live/Board",
                "container:odds",
                "r2:kept",
            ]
        );
    }

    #[test]
    fn a_name_finds_one_part() {
        let parts = parts();
        let kind = |name: &str| parts.find(name).map(|p| p.kind);
        assert_eq!(kind("live/Board"), Ok(PartKind::DurableObject));
        assert_eq!(kind("bear"), Ok(PartKind::Pages), "the one that runs");
        assert_eq!(kind("d1:bear"), Ok(PartKind::D1));
        assert_eq!(kind("r2:bear"), Err(NameError::Unknown));
        assert_eq!(kind("old"), Err(NameError::Unknown));
        let shared = parts.find("twin").map_err(|e| e.to_string());
        assert_eq!(
            shared,
            Err("write which one: worker:twin or pages:twin".to_owned())
        );
    }
}
