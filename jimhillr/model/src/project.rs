//! Projects: the top-level folders, each in exactly one plane.

use std::collections::BTreeMap;
use std::fmt;

use serde::Deserialize;

use crate::{Concept, Plane};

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

/// A project and its plane.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, Deserialize)]
pub struct Project {
    /// The top-level folder.
    pub name: ProjectName,
    /// The one plane it is in.
    pub plane: Plane,
}

/// What can go wrong reading the model's data files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// A name that can't be a project folder.
    BadProjectName(String),
    /// A plane id the [`Plane`] enum doesn't have.
    UnknownPlane(crate::UnknownValue),
    /// A project listed in two planes.
    TwoPlanes(String),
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
            Self::TwoPlanes(n) => write!(f, "project `{n}` is in more than one plane"),
            Self::Toml(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for Error {}

#[derive(Deserialize)]
struct ReviewersFile {
    #[serde(default)]
    planes: BTreeMap<String, PlaneEntry>,
}

#[derive(Deserialize)]
struct PlaneEntry {
    #[serde(default)]
    projects: Vec<String>,
}

/// Reads every project and its plane from `standards/reviewers.toml`'s
/// `[planes.*]` tables, sorted by name.
///
/// # Errors
///
/// When the file isn't TOML, names a plane the enum doesn't have, lists a
/// bad project name or puts a project in two planes.
pub fn projects_from_reviewers(text: &str) -> Result<Vec<Project>, Error> {
    let file: ReviewersFile = toml::from_str(text).map_err(|e| Error::Toml(e.to_string()))?;
    let mut seen = BTreeMap::new();
    for (plane_id, entry) in &file.planes {
        let plane = Plane::parse(plane_id).map_err(Error::UnknownPlane)?;
        for name in &entry.projects {
            let name = ProjectName::new(name)?;
            if seen.insert(name.clone(), plane).is_some() {
                return Err(Error::TwoPlanes(name.0));
            }
        }
    }
    Ok(seen
        .into_iter()
        .map(|(name, plane)| Project { name, plane })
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
        let text = "[planes.dev]\nprojects = [\"pane\", \"chores\"]\n[planes.product]\nprojects = [\"homer\"]\n";
        let projects = projects_from_reviewers(text).unwrap();
        let pairs: Vec<_> = projects
            .iter()
            .map(|p| (p.name.as_str(), p.plane))
            .collect();
        assert_eq!(
            pairs,
            [
                ("chores", Plane::Dev),
                ("homer", Plane::Product),
                ("pane", Plane::Dev)
            ]
        );
    }

    #[test]
    fn rejects_unknown_planes_and_doubles() {
        let unknown = projects_from_reviewers("[planes.platform]\nprojects = []\n");
        assert!(matches!(unknown, Err(Error::UnknownPlane(_))));
        let double = projects_from_reviewers(
            "[planes.dev]\nprojects = [\"pane\"]\n[planes.shared]\nprojects = [\"pane\"]\n",
        );
        assert_eq!(double, Err(Error::TwoPlanes("pane".into())));
    }
}
