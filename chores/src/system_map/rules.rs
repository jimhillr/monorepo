//! The SYS rules, over the facts pane's snapshot reads.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use pane_model::system_map::{Call, NameError, Part, SYSTEM_FILE, SystemFile, SystemMap, Target};
use pane_snapshot::parse::issue_file_kind;
use serde::Deserialize;

use super::Finding;
use crate::planes::{Plane, plane};

/// Defines resources for projects in every plane, so what only it declares
/// has no plane of its own.
const INFRA: &str = "infra";

pub fn check(root: &Path, map: &SystemMap) -> Result<Vec<Finding>> {
    let mut findings = described_twice(map);
    for (project, file) in &map.files {
        let mut checker = Checker {
            root,
            map,
            project,
            file,
            findings: Vec::new(),
        };
        checker.names();
        checker.whys();
        checker.planes();
        checker.targets();
        checker.links()?;
        findings.append(&mut checker.findings);
    }
    Ok(findings)
}

/// SYS-001: a part two entries describe, in one file or two, since the map
/// could show only one of them.
fn described_twice(map: &SystemMap) -> Vec<Finding> {
    let mut seen = BTreeSet::new();
    let mut findings = Vec::new();
    for (project, file) in &map.files {
        for note in &file.parts {
            let name = map
                .parts
                .find(&note.name)
                .map_or_else(|_| note.name.clone(), Part::full_name);
            if !seen.insert(name) {
                findings.push(Finding {
                    rule: "SYS-001",
                    file: format!("{project}/{SYSTEM_FILE}"),
                    message: format!("`{}` already has a [[part]]; keep one", note.name),
                });
            }
        }
    }
    findings
}

/// One project's file and what it is checked against.
struct Checker<'a> {
    root: &'a Path,
    map: &'a SystemMap,
    project: &'a str,
    file: &'a SystemFile,
    findings: Vec<Finding>,
}

impl Checker<'_> {
    fn add(&mut self, rule: &'static str, message: String) {
        self.findings.push(Finding {
            rule,
            file: format!("{}/{SYSTEM_FILE}", self.project),
            message,
        });
    }

    /// SYS-001: every name is a declared part or an outside entry.
    fn names(&mut self) {
        let file = self.file;
        for note in &file.parts {
            match self.map.parts.find(&note.name) {
                Err(NameError::Unknown) if note.target == Some(Target::New) => {}
                Err(e) => self.add("SYS-001", format!("part `{}`: {e}", note.name)),
                Ok(_) => {}
            }
        }
        let mut ids = BTreeSet::new();
        for outside in &file.outside {
            let id = &outside.id;
            if !ids.insert(id) {
                self.add("SYS-001", format!("two [[outside]] entries are `{id}`"));
            }
            if self.map.parts.find(id) != Err(NameError::Unknown) {
                let message = format!("outside `{id}` is a part we deploy; give it another id");
                self.add("SYS-001", message);
            }
        }
        for call in &file.calls {
            for end in [&call.from, &call.to] {
                if let Err(e) = self.end(call, end) {
                    let message = format!("{}: `{end}`: {e}", title(call));
                    self.add("SYS-001", message);
                }
            }
        }
    }

    /// The part at one end of a call; `None` for something outside, or a
    /// part that isn't deployed yet.
    fn end(&self, call: &Call, name: &str) -> Result<Option<&Part>, NameError> {
        if self.file.outside.iter().any(|o| o.id == name) {
            return Ok(None);
        }
        match self.map.parts.find(name) {
            Err(NameError::Unknown) if !call.is_today() && self.is_new(name) => Ok(None),
            found => found.map(Some),
        }
    }

    /// Whether any project plans a part of this name.
    fn is_new(&self, name: &str) -> bool {
        let mut notes = self.map.files.values().flat_map(|f| &f.parts);
        notes.any(|n| n.name == name && n.target == Some(Target::New))
    }

    /// SYS-002: every part the project deploys says why it exists. A part
    /// two projects declare, such as a shared bucket, needs it once.
    fn whys(&mut self) {
        let explained: BTreeSet<String> = self
            .map
            .files
            .values()
            .flat_map(|f| &f.parts)
            .filter(|n| n.why.as_ref().is_some_and(|w| !w.trim().is_empty()))
            .filter_map(|n| self.map.parts.find(&n.name).ok())
            .map(Part::full_name)
            .collect();
        let missing: Vec<String> = self
            .map
            .parts
            .iter()
            .filter(|p| p.projects.iter().any(|q| q == self.project))
            .map(Part::full_name)
            .filter(|name| !explained.contains(name))
            .collect();
        for name in missing {
            let message = format!("`{name}` has no `why`; add it to a [[part]]");
            self.add("SYS-002", message);
        }
    }

    /// SYS-003: nothing outside the dev plane calls into it today
    /// (planes.md, rule 4).
    fn planes(&mut self) {
        let map = self.map;
        let file = self.file;
        for call in file.calls.iter().filter(|c| c.is_today()) {
            // An end that isn't a part has its own finding, or no plane.
            if let (Ok(Some(from)), Ok(Some(to))) =
                (self.end(call, &call.from), self.end(call, &call.to))
                && self.crosses(from, to)
            {
                self.add("SYS-003", format!("{} {INTO_DEV}", title(call)));
            }
        }
        for binding in &map.bindings {
            let from = map.parts.find(&format!("worker:{}", binding.from));
            let to = map.parts.find(&format!("worker:{}", binding.to));
            if let (Ok(from), Ok(to)) = (from, to)
                && from.projects.iter().any(|p| p == self.project)
                && self.crosses(from, to)
            {
                let message = format!(
                    "the service binding from `{}` to `{}` in {} {INTO_DEV}",
                    binding.from, binding.to, binding.source
                );
                self.add("SYS-003", message);
            }
        }
    }

    fn crosses(&self, from: &Part, to: &Part) -> bool {
        let is_dev = |project: &String| plane(self.root, Some(project)) == Plane::Dev;
        let owners = |part: &Part| -> Vec<String> {
            let all = part.projects.iter();
            all.filter(|p| *p != INFRA).cloned().collect()
        };
        let callee = owners(to);
        !callee.is_empty() && callee.iter().all(is_dev) && !owners(from).iter().all(is_dev)
    }

    /// SYS-004: a difference from the target has the to-do that closes it.
    fn targets(&mut self) {
        let file = self.file;
        for note in &file.parts {
            self.todo(
                &format!("part `{}`", note.name),
                note.target,
                note.todo.as_deref(),
            );
        }
        for call in &file.calls {
            self.todo(&title(call), call.target, call.todo.as_deref());
        }
    }

    fn todo(&mut self, what: &str, target: Option<Target>, todo: Option<&str>) {
        match todo {
            None if target.is_some() => {
                self.add("SYS-004", format!("{what} has a `target` but no `todo`"));
            }
            Some(path) if issue_file_kind(path).is_none() || !self.is_file(path) => self.add(
                "SYS-004",
                format!(
                    "{what}: no to-do at `{path}`; if the work landed, make this the design today"
                ),
            ),
            _ => {}
        }
    }

    /// SYS-005: what a part links to is there.
    fn links(&mut self) -> Result<()> {
        let file = self.file;
        let surfaces = surfaces(self.root, self.project)?;
        for note in &file.parts {
            for path in &note.decisions {
                if !self.is_file(path) {
                    let message = format!("part `{}`: no decision at `{path}`", note.name);
                    self.add("SYS-005", message);
                }
            }
            if let Some(surface) = note.surface.as_ref().filter(|s| !surfaces.contains(*s)) {
                let message = format!(
                    "part `{}`: no surface `{surface}` in {}/docs/threat.toml or docs/risks/surfaces/",
                    note.name, self.project
                );
                self.add("SYS-005", message);
            }
        }
        Ok(())
    }

    fn is_file(&self, path: &str) -> bool {
        self.root.join(path).is_file()
    }
}

const INTO_DEV: &str =
    "goes into the dev plane, which nothing outside it may call (standards/docs/planes.md, rule 4)";

fn title(call: &Call) -> String {
    format!("the call from `{}` to `{}`", call.from, call.to)
}

/// The names of a project's surfaces, in `docs/threat.toml` or a file of
/// their own (`standards/docs/security.md`, "One file per entry").
fn surfaces(root: &Path, project: &str) -> Result<BTreeSet<String>> {
    #[derive(Deserialize)]
    struct Named {
        name: String,
    }
    #[derive(Deserialize)]
    struct Model {
        #[serde(default)]
        surface: Vec<Named>,
    }
    let docs = root.join(project).join("docs");
    let mut names = BTreeSet::new();
    let model = docs.join("threat.toml");
    if model.is_file() {
        let text = fs::read_to_string(&model)?;
        let model: Model =
            toml::from_str(&text).with_context(|| format!("parsing {}", model.display()))?;
        names.extend(model.surface.into_iter().map(|s| s.name));
    }
    let folder = docs.join("risks/surfaces");
    if folder.is_dir() {
        for entry in fs::read_dir(&folder)? {
            let path = entry?.path();
            if path.extension().is_some_and(|e| e == "toml") {
                let text = fs::read_to_string(&path)?;
                let own: Named =
                    toml::from_str(&text).with_context(|| format!("parsing {}", path.display()))?;
                names.insert(own.name);
            }
        }
    }
    Ok(names)
}
