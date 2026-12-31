//! A project's requirements on disk, in either layout, and the commands
//! that list them and add one (standards decision 0054).

use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};
use chrono::NaiveDate;
use evals_model::{
    Priority, ProjectRequirements, REQUIREMENTS_DIR, Requirement, RequirementFile, Status,
    parse_requirement_id,
};

use crate::check::{NAMING, parse_prefixes, read_optional};
use crate::git;

pub use evals_model::OLD_REQUIREMENTS;

/// Reads a top-level project's requirements from whichever layout it has.
pub fn load(root: &Path, project: &str) -> Result<ProjectRequirements> {
    let dir = root.join(project);
    let old = read_optional(&dir.join(OLD_REQUIREMENTS))?;
    let folder = read_folder(&dir.join(REQUIREMENTS_DIR))?;
    Ok(ProjectRequirements::read(old.as_deref(), folder.as_deref()))
}

/// The name and text of everything in the folder. Only a `.md` file has its
/// text read: anything else is a problem by its name alone.
fn read_folder(dir: &Path) -> Result<Option<Vec<(String, String)>>> {
    if !dir.is_dir() {
        return Ok(None);
    }
    let mut files = Vec::new();
    for entry in fs::read_dir(dir).with_context(|| format!("listing {}", dir.display()))? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        let path = entry.path();
        let text = if name.ends_with(".md") {
            fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?
        } else {
            String::new()
        };
        files.push((name, text));
    }
    files.sort();
    // Git keeps no empty folder, so one left behind is no layout.
    Ok((!files.is_empty()).then_some(files))
}

/// The project's requirements, one line each, retired ones last.
pub fn list(root: &Path, project: &str) -> Result<String> {
    let read = load(root, project)?;
    if !read.exists() {
        bail!("{project} has no {REQUIREMENTS_DIR}/ or {OLD_REQUIREMENTS}");
    }
    let mut out = String::new();
    let (active, retired): (Vec<_>, Vec<_>) = read.requirements.iter().partition(|r| r.is_active());
    for r in active.into_iter().chain(retired) {
        out.push_str(&line(r));
    }
    for (path, error) in &read.problems {
        out.push_str(&format!("can't be read: {project}/{path}: {error}\n"));
    }
    Ok(out)
}

fn line(r: &Requirement) -> String {
    let retired = match &r.status {
        Status::Active => String::new(),
        Status::Retired { date, why } => format!(" (retired {date}: {why})"),
    };
    format!("{} {:<6} {}{retired}\n", r.id, r.priority.as_str(), r.title)
}

/// What `evals requirements new` was told. The sections may come later:
/// `evals check` refuses the file until they are written.
pub struct New<'a> {
    pub title: &'a str,
    pub priority: Priority,
    pub why: &'a str,
    pub accept: &'a str,
    pub added: NaiveDate,
}

/// Writes the file of the project's next requirement and returns its path,
/// relative to the repo.
pub fn new(root: &Path, project: &str, new: &New) -> Result<String> {
    let title = new.title.trim();
    if title.is_empty() || title.contains('\n') {
        bail!("the title is one short sentence");
    }
    let naming =
        fs::read_to_string(root.join(NAMING)).with_context(|| format!("reading {NAMING}"))?;
    let Some(prefix) = parse_prefixes(&naming).remove(project) else {
        bail!("{project} has no requirement prefix in {NAMING}; add one first");
    };
    let read = load(root, project)?;
    if read.old_file {
        bail!(
            "{project} still keeps its requirements in {OLD_REQUIREMENTS}; add the requirement there, or run `evals requirements split {project}` first"
        );
    }
    let id = next_id(&prefix, &taken_ids(root, project)?);
    let file = RequirementFile {
        requirement: Requirement {
            id: id.clone(),
            title: title.to_string(),
            priority: new.priority,
            why: new.why.trim().to_string(),
            accept: new.accept.trim().to_string(),
            status: Status::Active,
            line: 0,
        },
        added: new.added,
    };
    let path = format!("{project}/{REQUIREMENTS_DIR}/{id}.md");
    write_new(&root.join(&path), &file.render())?;
    Ok(path)
}

/// Writes a file that must not exist yet, and the folder it is in.
pub fn write_new(path: &Path, text: &str) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).with_context(|| format!("creating {}", parent.display()))?;
    }
    if path.exists() {
        bail!("{} already exists", path.display());
    }
    fs::write(path, text).with_context(|| format!("writing {}", path.display()))
}

/// The IDs with a file here or on `origin/main`, whether the files parse or
/// not, so a branch that is behind picks a free one.
fn taken_ids(root: &Path, project: &str) -> Result<Vec<String>> {
    let mut names: Vec<String> = read_folder(&root.join(project).join(REQUIREMENTS_DIR))?
        .unwrap_or_default()
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    let folder = format!("{project}/{REQUIREMENTS_DIR}/");
    // Without `origin/main` (no remote) only this checkout counts; the gate
    // refuses an ID that landed meanwhile.
    if let Ok(paths) = git::run(root, &["ls-tree", "--name-only", "origin/main", &folder]) {
        names.extend(
            paths
                .lines()
                .filter_map(|path| path.strip_prefix(&folder))
                .map(str::to_string),
        );
    }
    Ok(names
        .iter()
        .filter_map(|name| name.strip_suffix(".md"))
        .map(str::to_string)
        .collect())
}

/// The highest number taken, plus one.
fn next_id(prefix: &str, taken: &[String]) -> String {
    let highest = taken
        .iter()
        .filter_map(|id| parse_requirement_id(id))
        .filter(|(p, _)| *p == prefix)
        .map(|(_, number)| number)
        .max()
        .unwrap_or(0);
    format!("{prefix}-{:03}", highest + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repo() -> Result<tempfile::TempDir> {
        let root = tempfile::tempdir()?;
        fs::create_dir_all(root.path().join("standards/docs"))?;
        fs::write(
            root.path().join(NAMING),
            "## Requirement prefixes\n\n| cookbook | `COOK` |\n",
        )?;
        Ok(root)
    }

    fn a_new(title: &str) -> New<'_> {
        New {
            title,
            priority: Priority::Should,
            why: "Leeks.",
            accept: "It finds leeks.",
            added: NaiveDate::default(),
        }
    }

    #[test]
    fn new_takes_the_next_id_and_list_shows_it() -> Result<()> {
        let root = repo()?;
        let root = root.path();
        let first = new(root, "cookbook", &a_new("Printable"))?;
        assert_eq!(first, "cookbook/docs/requirements/COOK-001.md");
        // A file that doesn't parse still holds its ID.
        fs::write(root.join("cookbook/docs/requirements/COOK-041.md"), "x")?;
        fs::write(root.join("cookbook/docs/requirements/README.md"), "x")?;
        let next = new(root, "cookbook", &a_new("Searchable"))?;
        assert_eq!(next, "cookbook/docs/requirements/COOK-042.md");

        let listed = list(root, "cookbook")?;
        assert!(
            listed.starts_with("COOK-001 should Printable\nCOOK-042 should Searchable\n"),
            "{listed}"
        );
        assert!(listed.contains("can't be read: cookbook/docs/requirements/COOK-041.md"));
        Ok(())
    }

    #[test]
    fn new_without_its_sections_is_refused_by_the_check_until_written() -> Result<()> {
        let root = repo()?;
        let bare = New {
            why: "",
            accept: "",
            ..a_new("Printable")
        };
        new(root.path(), "cookbook", &bare)?;
        let read = load(root.path(), "cookbook")?;
        let said: Vec<String> = read.problems.iter().map(|(_, e)| e.to_string()).collect();
        assert_eq!(
            said,
            [
                "line 8: COOK-001: Why is empty",
                "line 10: COOK-001: Accept is empty"
            ]
        );
        Ok(())
    }

    #[test]
    fn new_refuses_what_it_cannot_place() -> Result<()> {
        let root = repo()?;
        let root = root.path();
        assert!(new(root, "homer", &a_new("T")).is_err(), "no prefix");
        assert!(new(root, "cookbook", &a_new(" ")).is_err(), "no title");
        fs::create_dir_all(root.join("cookbook/docs"))?;
        fs::write(root.join("cookbook/docs/requirements.md"), "# R\n")?;
        let error = new(root, "cookbook", &a_new("T")).err();
        assert!(error.is_some_and(|e| e.to_string().contains("split cookbook")));
        assert!(list(root, "homer").is_err());
        Ok(())
    }

    #[test]
    fn a_retired_requirement_is_listed_last_with_why() -> Result<()> {
        let root = repo()?;
        fs::create_dir_all(root.path().join("cookbook/docs"))?;
        fs::write(
            root.path().join("cookbook/docs/requirements.md"),
            "## COOK-001: Old\n- Priority: must\n- Why: w\n- Accept: a\n- Status: retired (2026-12-01, gone)\n\n## COOK-002: Kept\n- Priority: must\n- Why: w\n- Accept: a\n",
        )?;
        assert_eq!(
            list(root.path(), "cookbook")?,
            "COOK-002 must   Kept\nCOOK-001 must   Old (retired 2026-12-01: gone)\n"
        );
        Ok(())
    }
}
