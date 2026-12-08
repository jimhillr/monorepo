//! The priorities file, `genai/priorities.toml` (genai decision 0002): its
//! format, each project's status on a given day, and the per-half caps.

use std::collections::HashSet;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::tiers::Side;

/// Where the file lives, from the repo root.
pub const PATH: &str = "genai/priorities.toml";

/// A project's cap on threads working at once when the file sets none.
pub const DEFAULT_MAX_THREADS: u32 = 2;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Priorities {
    /// When Jim last changed it.
    pub updated: Option<toml::value::Datetime>,
    /// After this day pane and the digest ask Jim to confirm or change it.
    pub review_by: Option<toml::value::Datetime>,
    pub split: Split,
    pub spikes: Spikes,
    #[serde(default, rename = "project")]
    pub projects: Vec<Entry>,
}

/// The first cut: the product share of usage; other work gets the rest.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Split {
    pub product: u32,
}

/// The spike percentage of each half, counted inside the half's cap.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Spikes {
    pub product: u32,
    pub other: u32,
}

/// One `[[project]]` entry: a top-level folder and either a usage
/// percentage (`focus`) or a status (`low`, `hold`).
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub name: String,
    pub usage: Option<u32>,
    pub status: Option<String>,
    /// After this day the entry no longer applies: the project is `active`.
    pub until: Option<toml::value::Datetime>,
    pub max_threads: Option<u32>,
    pub note: Option<String>,
}

/// A project's status on one day.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case", tag = "status", content = "usage")]
pub enum Status {
    /// Jim set a usage percentage.
    Focus(u32),
    /// Not listed (or its `until` passed): shares its half's unallocated %.
    Active,
    /// In-flight work finishes; only priority fixes and spikes.
    Low,
    /// Nothing at all.
    Hold,
}

impl Status {
    pub fn name(self) -> &'static str {
        match self {
            Self::Focus(_) => "focus",
            Self::Active => "active",
            Self::Low => "low",
            Self::Hold => "hold",
        }
    }
}

/// The date part of a TOML date, as `YYYY-MM-DD`.
pub fn day(d: &toml::value::Datetime) -> String {
    d.date.map_or_else(String::new, |d| d.to_string())
}

impl Entry {
    /// The status on `today` (`YYYY-MM-DD`). An unknown status reads as
    /// active here; `check` reports it.
    pub fn status_on(&self, today: &str) -> Status {
        if self.until.as_ref().is_some_and(|u| day(u).as_str() < today) {
            return Status::Active;
        }
        match (self.usage, self.status.as_deref()) {
            (Some(u), _) => Status::Focus(u),
            (None, Some("low")) => Status::Low,
            (None, Some("hold")) => Status::Hold,
            _ => Status::Active,
        }
    }

    pub fn max_threads(&self) -> u32 {
        self.max_threads.unwrap_or(DEFAULT_MAX_THREADS)
    }
}

impl Priorities {
    pub fn parse(text: &str) -> Result<Self> {
        toml::from_str(text).with_context(|| format!("parsing {PATH}"))
    }

    /// The file, or `None` when the repo has none.
    pub fn load(root: &Path) -> Result<Option<Self>> {
        let path = root.join(PATH);
        if !path.is_file() {
            return Ok(None);
        }
        let text = fs::read_to_string(&path).with_context(|| format!("reading {PATH}"))?;
        Self::parse(&text).map(Some)
    }

    /// The entry for a top-level project.
    pub fn entry(&self, name: &str) -> Option<&Entry> {
        self.projects.iter().find(|e| e.name == name)
    }

    /// A project's status on `today`; unlisted projects are active.
    pub fn status_of(&self, name: &str, today: &str) -> Status {
        self.entry(name)
            .map_or(Status::Active, |e| e.status_on(today))
    }

    /// A half's share of all usage, in percent.
    pub fn half(&self, side: Side) -> u32 {
        match side {
            Side::Product => self.split.product,
            Side::Platform => 100u32.saturating_sub(self.split.product),
        }
    }

    pub fn spikes_of(&self, side: Side) -> u32 {
        match side {
            Side::Product => self.spikes.product,
            Side::Platform => self.spikes.other,
        }
    }

    /// The rule breaks that fail `--check`: values out of range, unknown
    /// statuses, duplicates, and a half whose percentages plus spikes are
    /// over its cap. `side` says which half a project is in.
    pub fn errors(&self, side: &dyn Fn(&str) -> Side) -> Vec<String> {
        let mut out = Vec::new();
        if self.split.product > 100 {
            out.push(format!(
                "[split] product = {} is over 100",
                self.split.product
            ));
        }
        let mut seen = HashSet::new();
        for e in &self.projects {
            if !seen.insert(e.name.as_str()) {
                out.push(format!("{} is listed twice", e.name));
            }
            if e.name.is_empty() || e.name.contains('/') {
                out.push(format!(
                    "project {:?} must be a top-level folder name",
                    e.name
                ));
            }
            match (e.usage, e.status.as_deref()) {
                (Some(_), Some(s)) => out.push(format!(
                    "{} has both usage and status = {s:?}: set one",
                    e.name
                )),
                (Some(u), None) if u == 0 || u > 100 => {
                    out.push(format!("{} has usage = {u}: use 1 to 100", e.name));
                }
                (None, Some(s)) if s != "low" && s != "hold" => out.push(format!(
                    "{} has status = {s:?}: use \"low\" or \"hold\" (or set usage)",
                    e.name
                )),
                (None, None) => out.push(format!(
                    "{} sets neither usage nor status: remove it to make it active",
                    e.name
                )),
                _ => {}
            }
            if e.max_threads == Some(0) {
                out.push(format!("{} has max_threads = 0", e.name));
            }
        }
        for s in [Side::Product, Side::Platform] {
            let used: u32 = self
                .projects
                .iter()
                .filter(|e| side(&e.name) == s)
                .filter_map(|e| e.usage)
                .sum::<u32>()
                + self.spikes_of(s);
            let cap = self.half(s);
            if used > cap {
                out.push(format!(
                    "{} work is {used}% (projects plus spikes), over its cap of {cap}%",
                    half_name(s)
                ));
            }
        }
        out
    }

    /// Things worth saying that don't fail the check.
    pub fn warnings(&self, root: &Path, today: &str) -> Vec<String> {
        let mut out = Vec::new();
        if let Some(r) = &self.review_by
            && day(r).as_str() < today
        {
            out.push(format!(
                "review_by {} has passed: ask Jim to confirm or change the priorities",
                day(r)
            ));
        }
        for e in &self.projects {
            if !root.join(&e.name).is_dir() {
                out.push(format!("{} is not a folder in the repo yet", e.name));
            }
            if let Some(u) = &e.until
                && day(u).as_str() < today
            {
                out.push(format!(
                    "{}: until {} has passed, so it counts as active; remove the entry",
                    e.name,
                    day(u)
                ));
            }
        }
        out
    }
}

/// How the halves are named to people.
pub fn half_name(side: Side) -> &'static str {
    match side {
        Side::Product => "product",
        Side::Platform => "other",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = r#"
updated = 2026-12-08
review_by = 2026-12-22

[split]
product = 50

[spikes]
product = 5
other = 5

[[project]]
name = "bear_down"
usage = 20

[[project]]
name = "cost"
usage = 20

[[project]]
name = "homer"
status = "low"

[[project]]
name = "luggage"
status = "hold"
until = 2026-12-10
"#;

    fn side(name: &str) -> Side {
        if ["bear_down", "homer", "luggage", "cookbook"].contains(&name) {
            Side::Product
        } else {
            Side::Platform
        }
    }

    #[test]
    fn reads_statuses_and_until() {
        let p = Priorities::parse(FILE).unwrap();
        assert_eq!(p.status_of("bear_down", "2026-12-08"), Status::Focus(20));
        assert_eq!(p.status_of("homer", "2026-12-08"), Status::Low);
        assert_eq!(p.status_of("luggage", "2026-12-10"), Status::Hold);
        assert_eq!(p.status_of("luggage", "2026-12-11"), Status::Active);
        assert_eq!(p.status_of("cookbook", "2026-12-08"), Status::Active);
        assert_eq!(p.half(Side::Platform), 50);
        assert!(p.errors(&side).is_empty());
    }

    #[test]
    fn a_half_over_its_cap_fails() {
        let text = FILE.replace(
            "usage = 20\n\n[[project]]\nname = \"cost\"",
            "usage = 46\n\n[[project]]\nname = \"cost\"",
        );
        let p = Priorities::parse(&text).unwrap();
        let errors = p.errors(&side);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].contains("product work is 51%"));
    }

    #[test]
    fn bad_entries_fail() {
        let text = format!(
            "{FILE}\n[[project]]\nname = \"homer\"\nusage = 3\nstatus = \"low\"\n\n[[project]]\nname = \"x\"\nstatus = \"later\"\n\n[[project]]\nname = \"y\"\n"
        );
        let p = Priorities::parse(&text).unwrap();
        let errors = p.errors(&side).join("\n");
        assert!(errors.contains("homer is listed twice"));
        assert!(errors.contains("homer has both usage and status"));
        assert!(errors.contains("x has status = \"later\""));
        assert!(errors.contains("y sets neither"));
    }

    #[test]
    fn unknown_keys_are_refused() {
        assert!(Priorities::parse(&format!("{FILE}\n[extra]\na = 1\n")).is_err());
    }
}
