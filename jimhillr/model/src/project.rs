//! Projects: the top-level folders, each in exactly one plane and of one
//! main kind.

use std::collections::BTreeMap;
use std::fmt;

use serde::Deserialize;

use crate::{Concept, Kind, Plane};

/// A project's name: its top-level folder, such as `bear_down`. Lower-case
/// ASCII letters, digits and `_`, starting with a letter.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ProjectName(String);

impl ProjectName {
    /// Checks and wraps a project name.
    ///
    /// # Errors
    ///
    /// [`Error::BadProjectName`] when it isn't a valid folder name.
    pub fn new(name: &str) -> Result<Self, Error> {
        let mut chars = name.chars();
        let starts_well = chars.next().is_some_and(|c| c.is_ascii_lowercase());
        let rest_ok = chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
        if starts_well && rest_ok {
            Ok(Self(name.to_owned()))
        } else {
            Err(Error::BadProjectName(name.to_owned()))
        }
    }

    /// The name as written.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ProjectName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::str::FromStr for ProjectName {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::new(s)
    }
}

impl serde::Serialize for ProjectName {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for ProjectName {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let name = String::deserialize(d)?;
        Self::new(&name).map_err(serde::de::Error::custom)
    }
}

/// A project, its plane and its main kind.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, Deserialize)]
pub struct Project {
    /// The top-level folder.
    pub name: ProjectName,
    /// The one plane it is in.
    pub plane: Plane,
    /// What it mainly is; its parts can say their own (planes.md).
    pub kind: Kind,
}

/// What can go wrong reading the model's data files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// A name that can't be a project folder.
    BadProjectName(String),
    /// A plane id the [`Plane`] enum doesn't have.
    UnknownPlane(crate::UnknownValue),
    /// A `docs/project.toml` with no `plane`.
    NoPlane(String),
    /// A kind id the [`Kind`] enum doesn't have.
    UnknownKind(crate::UnknownValue),
    /// A `docs/project.toml` with no `kind`.
    NoKind(String),
    /// A file that isn't valid TOML for its shape.
    Toml(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadProjectName(n) => write!(
                f,
                "`{n}` is not a project name (lower-case letters, digits and `_`, starting with a letter)"
            ),
            Self::UnknownPlane(e) => write!(f, "{e}"),
            Self::NoPlane(n) => write!(f, "{n}/docs/project.toml has no plane"),
            Self::UnknownKind(e) => write!(f, "{e}"),
            Self::NoKind(n) => write!(f, "{n}/docs/project.toml has no kind"),
            Self::Toml(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for Error {}

#[derive(Deserialize)]
struct ProjectFile {
    plane: Option<String>,
    kind: Option<String>,
}

/// Reads each project's plane and kind from its own `docs/project.toml` (decision
/// 0022), given as `(folder, file text)` pairs, sorted by name. The merge
/// gate reads the same field from main; a folder with no such file is in
/// the dev plane there and is left out here.
///
/// # Errors
///
/// When a file isn't TOML, has no `plane` or `kind`, names a plane or kind
/// the enums don't have, or the folder isn't a project name.
pub fn projects_from_files<'a>(
    files: impl IntoIterator<Item = (&'a str, &'a str)>,
) -> Result<Vec<Project>, Error> {
    let mut out = BTreeMap::new();
    for (folder, text) in files {
        let name = ProjectName::new(folder)?;
        let file: ProjectFile = toml::from_str(text).map_err(|e| Error::Toml(e.to_string()))?;
        let plane_id = file
            .plane
            .ok_or_else(|| Error::NoPlane(folder.to_owned()))?;
        let plane = Plane::parse(&plane_id).map_err(Error::UnknownPlane)?;
        let kind_id = file.kind.ok_or_else(|| Error::NoKind(folder.to_owned()))?;
        let kind = Kind::parse(&kind_id).map_err(Error::UnknownKind)?;
        out.insert(name, (plane, kind));
    }
    Ok(out
        .into_iter()
        .map(|(name, (plane, kind))| Project { name, plane, kind })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_names_are_folder_names() {
        assert!(ProjectName::new("bear_down").is_ok());
        assert!(ProjectName::new("tofu_state").is_ok());
        for bad in ["", "Bear", "bear-down", "_x", "9lives", "a b"] {
            assert!(ProjectName::new(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn reads_projects_and_their_planes() {
        let projects = projects_from_files([
            ("pane", "plane = \"dev\"\nkind = \"app\"\n"),
            (
                "homer",
                "name = \"homer\"\nplane = \"product\"\nkind = \"app\"\n",
            ),
            ("chores", "plane = \"dev\"\nkind = \"tooling\"\n"),
        ])
        .unwrap();
        let pairs: Vec<_> = projects
            .iter()
            .map(|p| (p.name.as_str(), p.plane, p.kind))
            .collect();
        assert_eq!(
            pairs,
            [
                ("chores", Plane::Dev, Kind::Tooling),
                ("homer", Plane::Product, Kind::App),
                ("pane", Plane::Dev, Kind::App)
            ]
        );
    }

    #[test]
    fn rejects_unknown_and_missing_planes_and_kinds() {
        let unknown = projects_from_files([("pane", "plane = \"platform\"\nkind = \"app\"\n")]);
        assert!(matches!(unknown, Err(Error::UnknownPlane(_))));
        let missing = projects_from_files([("pane", "status = \"active\"\n")]);
        assert_eq!(missing, Err(Error::NoPlane("pane".into())));
        let tool = projects_from_files([("pane", "plane = \"dev\"\nkind = \"tool\"\n")]);
        assert!(matches!(tool, Err(Error::UnknownKind(_))));
        let no_kind = projects_from_files([("pane", "plane = \"dev\"\n")]);
        assert_eq!(no_kind, Err(Error::NoKind("pane".into())));
    }
}
