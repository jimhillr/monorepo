//! `genai/priorities.toml` for pane's Priorities page: the file parsed into
//! [`Priorities`], and every top-level project Jim can set in it, with its
//! half and the issues an agent could pick now.

use std::fs;
use std::path::Path;

use pane_model::backlog::{Backlog, Half};
use pane_model::priorities::{Entry, Priorities, PrioritiesPage, ProjectRef, Setting};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    updated: Option<toml::value::Datetime>,
    review_by: Option<toml::value::Datetime>,
    split: Split,
    spikes: Spikes,
    #[serde(default, rename = "project")]
    projects: Vec<FileEntry>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Split {
    product: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Spikes {
    product: u32,
    other: u32,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FileEntry {
    name: String,
    usage: Option<u32>,
    status: Option<String>,
    until: Option<toml::value::Datetime>,
    max_threads: Option<u32>,
    note: Option<String>,
}

fn day(d: Option<toml::value::Datetime>) -> Option<String> {
    d.and_then(|d| d.date).map(|d| d.to_string())
}

/// The file's text as pane's model, or an error saying why it can't be
/// edited from pane.
///
/// # Errors
///
/// When the text is not TOML, has an unknown key or status, or an entry
/// sets both or neither of `usage` and `status`.
pub fn parse(text: &str) -> Result<Priorities, String> {
    let f: File = toml::from_str(text).map_err(|e| e.to_string())?;
    let mut projects = Vec::with_capacity(f.projects.len());
    for e in f.projects {
        let setting = match (e.usage, e.status.as_deref()) {
            (Some(u), None) => Setting::Focus(u),
            (None, Some("low")) => Setting::Low,
            (None, Some("hold")) => Setting::Hold,
            _ => {
                return Err(format!(
                    "{} needs either usage or a status of low or hold",
                    e.name
                ));
            }
        };
        projects.push(Entry {
            name: e.name,
            setting,
            until: day(e.until),
            max_threads: e.max_threads,
            note: e.note,
        });
    }
    Ok(Priorities {
        updated: day(f.updated),
        review_by: day(f.review_by),
        product: f.split.product,
        spikes_product: f.spikes.product,
        spikes_other: f.spikes.other,
        projects,
    })
}

/// The page's data for the checkout at `root`: the file (when it parses),
/// and every top-level folder that has a `docs/project.toml`, open issues
/// or an entry, sorted by name.
pub fn page(
    root: &Path,
    text: Option<&str>,
    backlog: &Backlog,
    half: impl Fn(&str) -> Half,
) -> PrioritiesPage {
    let file = text.and_then(|t| parse(t).ok());
    let mut names: Vec<String> = fs::read_dir(root)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|d| d.path().join("docs/project.toml").is_file())
        .filter_map(|d| d.file_name().into_string().ok())
        .collect();
    names.extend(
        backlog
            .rows
            .iter()
            .map(|r| r.project.clone())
            .filter(|p| p != pane_model::backlog::REPO_WIDE),
    );
    names.extend(
        file.iter()
            .flat_map(|f| f.projects.iter().map(|e| e.name.clone())),
    );
    names.sort();
    names.dedup();
    let projects = names
        .into_iter()
        .map(|name| ProjectRef {
            half: half(&name),
            workable: backlog
                .rows
                .iter()
                .find(|r| r.project == name)
                .map_or(0, pane_model::backlog::BacklogRow::workable),
            name,
        })
        .collect();
    PrioritiesPage { file, projects }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str = include_str!("../tests/fixtures/repo/genai/priorities.toml.fixture");

    fn half_of(n: &str) -> Half {
        if n == "app" {
            Half::Product
        } else {
            Half::Other
        }
    }

    #[test]
    fn parses_the_fixture() {
        let p = parse(FIXTURE).unwrap_or_default();
        assert_eq!(p.product, 50);
        assert_eq!(p.entry("app").map(|e| e.setting), Some(Setting::Focus(20)));
        assert_eq!(p.entry("tool").map(|e| e.setting), Some(Setting::Hold));
    }

    #[test]
    fn refuses_what_pane_cannot_edit() {
        let both = "[split]\nproduct = 50\n[spikes]\nproduct = 5\nother = 5\n[[project]]\nname = \"a\"\nusage = 5\nstatus = \"low\"\n";
        assert!(parse(both).is_err());
        let unknown = "[split]\nproduct = 50\nextra = 1\n[spikes]\nproduct = 5\nother = 5\n";
        assert!(parse(unknown).is_err());
    }

    /// What pane writes parses back to the same priorities, for the
    /// fixture and for the repo's own file.
    #[test]
    fn rendering_round_trips() {
        let real = fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../genai/priorities.toml"),
        );
        for text in std::iter::once(FIXTURE.to_owned()).chain(real) {
            let p = parse(&text).unwrap_or_default();
            assert_ne!(p.projects, Vec::new());
            let again = parse(&p.to_toml(&half_of));
            assert_eq!(again, Ok(p));
        }
    }
}
