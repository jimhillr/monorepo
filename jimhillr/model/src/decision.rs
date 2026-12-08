//! Decision records, numbered per project ("deploy 0001"; docs in their
//! domains plan). The repo-wide log before that is project `standards`.

use std::fmt;

use crate::project::ProjectName;

/// A decision record's id: the project that owns it and its number there.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DecisionId {
    /// The project whose `docs/decisions/` holds it.
    pub project: ProjectName,
    /// Its number in that project, from 1.
    pub number: u16,
}

/// A string that isn't a decision id or decision path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BadDecision(pub String);

impl fmt::Display for BadDecision {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "`{}` is not a decision (expected `<project> 0001` or `<project>/docs/decisions/0001-<slug>.md`)",
            self.0
        )
    }
}

impl std::error::Error for BadDecision {}

impl DecisionId {
    /// Reads the id from a record's path, such as
    /// `deploy/docs/decisions/0001-deploy-domain.md`.
    ///
    /// # Errors
    ///
    /// [`BadDecision`] when the path isn't `<project>/docs/decisions/NNNN-*.md`.
    pub fn from_path(path: &str) -> Result<Self, BadDecision> {
        let bad = || BadDecision(path.to_owned());
        let mut parts = path.split('/');
        let (Some(project), Some("docs"), Some("decisions"), Some(file), None) = (
            parts.next(),
            parts.next(),
            parts.next(),
            parts.next(),
            parts.next(),
        ) else {
            return Err(bad());
        };
        let stem = file.strip_suffix(".md").ok_or_else(bad)?;
        let (digits, slug) = stem.split_once('-').ok_or_else(bad)?;
        if slug.is_empty() {
            return Err(bad());
        }
        Self::from_parts(project, digits).ok_or_else(bad)
    }

    fn from_parts(project: &str, digits: &str) -> Option<Self> {
        if digits.len() != 4 || !digits.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let number = digits.parse().ok().filter(|n| *n > 0)?;
        let project = ProjectName::new(project).ok()?;
        Some(Self { project, number })
    }
}

impl fmt::Display for DecisionId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {:04}", self.project, self.number)
    }
}

impl std::str::FromStr for DecisionId {
    type Err = BadDecision;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.split_once(' ')
            .and_then(|(project, digits)| Self::from_parts(project, digits))
            .ok_or_else(|| BadDecision(s.to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_ids_from_text_and_paths() {
        let id: DecisionId = "deploy 0001".parse().unwrap();
        assert_eq!(id.to_string(), "deploy 0001");
        let from_path =
            DecisionId::from_path("deploy/docs/decisions/0001-deploy-domain.md").unwrap();
        assert_eq!(from_path, id);
    }

    #[test]
    fn rejects_what_is_not_a_decision() {
        for bad in ["deploy 1", "deploy 0000", "Deploy 0001", "deploy"] {
            assert!(bad.parse::<DecisionId>().is_err(), "{bad}");
        }
        for bad in [
            "deploy/docs/decisions/README.md",
            "deploy/docs/decisions/0001.md",
            "deploy/docs/plans/0001-x.md",
            "deploy/docs/decisions/0001-x.txt",
        ] {
            assert!(DecisionId::from_path(bad).is_err(), "{bad}");
        }
    }
}
