//! Which top-level folders each pull request changes, so the filter bar can
//! narrow a list of pull requests as it narrows everything else (pane
//! decision 0007, item 8).
//!
//! A merged pull request's folders are in the snapshot, read from git when
//! pane was built. An open one, or one merged since, is asked for at
//! [`folders_url`]: one read for up to [`PER_CALL`] of them. This module does
//! no I/O.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::scope::{Choice, REPO_WIDE, Scope};

/// The most pull requests one [`folders_url`] names.
pub const PER_CALL: usize = 50;

/// The route's path under `/api/github`, before the numbers.
pub const FOLDERS_PATH: &str = "/folders/";

/// The folder of a file at the repo's root, such as `AGENTS.md`.
pub const ROOT: &str = "";

/// What one pull request changes.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Touched {
    /// Top-level folders, [`ROOT`] for a file in none.
    pub folders: BTreeSet<String>,
    /// It changes more files than were read, so other folders are possible.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub more: bool,
}

impl Touched {
    /// Nothing is known about it.
    #[must_use]
    pub fn unknown() -> Self {
        Self {
            folders: BTreeSet::new(),
            more: true,
        }
    }
}

/// Pull request number to what it changes.
pub type Touches = BTreeMap<u64, Touched>;

/// The top-level folder of a changed file, [`ROOT`] for a root file.
#[must_use]
pub fn folder(path: &str) -> &str {
    path.split_once('/').map_or(ROOT, |(top, _)| top)
}

/// Where to ask what `numbers` change. At most [`PER_CALL`] are answered.
#[must_use]
pub fn folders_url(numbers: &[u64]) -> String {
    let list: Vec<String> = numbers.iter().map(u64::to_string).collect();
    format!("/api/github{FOLDERS_PATH}{}", list.join(","))
}

/// The numbers a [`folders_url`] names, from what follows [`FOLDERS_PATH`].
/// `None` unless it is 1 to [`PER_CALL`] different positive numbers.
#[must_use]
pub fn parse_numbers(list: &str) -> Option<Vec<u64>> {
    let mut numbers = Vec::new();
    for part in list.split(',') {
        if !part.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let number: u64 = part.parse().ok().filter(|n| *n > 0)?;
        if numbers.contains(&number) || numbers.len() == PER_CALL {
            return None;
        }
        numbers.push(number);
    }
    Some(numbers)
}

/// Parse the answer of [`folders_url`].
///
/// # Errors
///
/// When the JSON isn't pull requests and their folders.
pub fn parse(json: &str) -> Result<Touches, String> {
    serde_json::from_str(json).map_err(|e| format!("pull request folders: {e}"))
}

impl Scope {
    /// Which of `numbers` the scope shows: a pull request that changes a
    /// project shown. A folder that is no project (`.github`, `issues`) and
    /// a root file are [`REPO_WIDE`]. One that can't be placed for certain is
    /// shown, so a filter never hides a pull request by mistake.
    #[must_use]
    pub fn pulls(&self, numbers: &[u64], touches: &Touches, choices: &[Choice]) -> BTreeSet<u64> {
        let shown = self.shown(choices);
        let project = |folder: &String| {
            choices
                .iter()
                .map(|c| c.name.as_str())
                .find(|name| name == folder)
                .unwrap_or(REPO_WIDE)
        };
        numbers
            .iter()
            .copied()
            .filter(|n| {
                self.is_all()
                    || touches.get(n).is_none_or(|t| {
                        t.more || t.folders.iter().any(|f| shown.contains(project(f)))
                    })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn choice(name: &str, plane: &str) -> Choice {
        Choice {
            name: name.to_owned(),
            plane: plane.to_owned(),
        }
    }

    fn touched(paths: &[&str]) -> Touched {
        Touched {
            folders: paths.iter().map(|p| folder(p).to_owned()).collect(),
            more: false,
        }
    }

    fn scope(planes: &[&str], projects: &[&str]) -> Scope {
        Scope {
            planes: planes.iter().map(|p| (*p).to_owned()).collect(),
            projects: projects.iter().map(|p| (*p).to_owned()).collect(),
        }
    }

    #[test]
    fn a_scope_keeps_the_pull_requests_that_change_its_projects() {
        let choices = [
            choice("bear_down", "product"),
            choice("pane", "dev"),
            choice(REPO_WIDE, "dev"),
        ];
        let touches: Touches = [
            (1, touched(&["bear_down/web/src/main.rs"])),
            (2, touched(&["pane/README.md", "bear_down/README.md"])),
            (3, touched(&["AGENTS.md"])),
            (4, touched(&[".github/workflows/ci.yml"])),
            (5, Touched::unknown()),
        ]
        .into();
        let numbers = [1, 2, 3, 4, 5, 6];
        let shown = |s: Scope| {
            s.pulls(&numbers, &touches, &choices)
                .into_iter()
                .collect::<Vec<_>>()
        };
        assert_eq!(shown(Scope::default()), numbers);
        // 5 changes more than was read and 6 was never read: both stay.
        assert_eq!(shown(scope(&[], &["bear_down"])), [1, 2, 5, 6]);
        assert_eq!(shown(scope(&["product"], &[])), [1, 2, 5, 6]);
        assert_eq!(shown(scope(&[], &["pane"])), [2, 5, 6]);
        assert_eq!(shown(scope(&[], &[REPO_WIDE])), [3, 4, 5, 6]);
        assert_eq!(shown(scope(&["dev"], &[])), [2, 3, 4, 5, 6]);
    }

    #[test]
    fn numbers_round_trip_through_the_url() {
        let url = folders_url(&[2265, 7]);
        assert_eq!(url, "/api/github/folders/2265,7");
        let list = url.rsplit('/').next().unwrap_or_default();
        assert_eq!(parse_numbers(list), Some(vec![2265, 7]));
        for bad in ["", "0", "1,", "1,1", "+1", "1 or 2", "x"] {
            assert_eq!(parse_numbers(bad), None, "{bad:?}");
        }
        let many = |n: u64| (1..=n).map(|i| i.to_string()).collect::<Vec<_>>().join(",");
        assert_eq!(parse_numbers(&many(50)).map(|n| n.len()), Some(PER_CALL));
        assert_eq!(parse_numbers(&many(51)), None);
    }

    #[test]
    fn parses_the_workers_answer() -> Result<(), String> {
        let got = parse(r#"{"7":{"folders":["","pane"]},"8":{"folders":[],"more":true}}"#)?;
        assert_eq!(got[&7], touched(&["AGENTS.md", "pane/x"]));
        assert_eq!(got[&8], Touched::unknown());
        assert!(parse(r#"{"error":"no"}"#).is_err());
        Ok(())
    }
}
