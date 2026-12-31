//! `evals requirements split`: a project's `docs/requirements.md` as one
//! file per requirement (standards decision 0054, item 8). It writes nothing
//! unless the new files read back as exactly the same requirements.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, anyhow, bail};
use chrono::{DateTime, NaiveDate};
use evals_model::{
    ProjectRequirements, REQUIREMENTS_DIR, Requirement, RequirementFile, join_lines,
    parse_requirement_id, parse_requirements,
};

use crate::git;
use crate::requirements::{OLD_REQUIREMENTS, load, write_new};

/// The new files' names and texts, `README.md` last.
type Files = Vec<(String, String)>;

/// Splits the project and returns what to print. With `check` it writes
/// nothing: it compares the files with the old one, which it reads from the
/// commit `from` once the project is split.
pub fn split(root: &Path, project: &str, check: bool, from: &str) -> Result<String> {
    let old_path = format!("{project}/{OLD_REQUIREMENTS}");
    let read = load(root, project)?;
    if read.has_both() {
        bail!("{project} has both {OLD_REQUIREMENTS} and {REQUIREMENTS_DIR}/; keep one");
    }
    if !read.old_file {
        if !check {
            bail!("{old_path} doesn't exist; is {project} already split?");
        }
        let old = git::run(root, &["show", &format!("{from}:{old_path}")])?;
        return compare(project, &old, &read);
    }

    let old =
        fs::read_to_string(root.join(&old_path)).with_context(|| format!("reading {old_path}"))?;
    let files = render(project, &old, &first_written(root, &old_path)?)?;
    let report = compare(
        project,
        &old,
        &ProjectRequirements::read(None, Some(&files)),
    )?;
    if check {
        return Ok(report);
    }
    for (name, text) in &files {
        write_new(&root.join(project).join(REQUIREMENTS_DIR).join(name), text)?;
    }
    fs::remove_file(root.join(&old_path)).with_context(|| format!("deleting {old_path}"))?;
    Ok(format!("{report}{}", still_named(root, project)?))
}

/// The files that hold what the old one did.
fn render(project: &str, old: &str, added: &BTreeMap<String, NaiveDate>) -> Result<Files> {
    let (requirements, errors) = parse_requirements(old);
    if let Some(error) = errors.first() {
        bail!("{project}/{OLD_REQUIREMENTS} can't be read: {error}");
    }
    let Some(first) = requirements.first() else {
        bail!("{project}/{OLD_REQUIREMENTS} has no requirements");
    };
    let notes: Vec<&str> = old.lines().take(first.line - 1).collect();
    let mut files = Files::new();
    for requirement in &requirements {
        let id = &requirement.id;
        let added = *added
            .get(id)
            .ok_or_else(|| anyhow!("no commit wrote {id} yet; commit it first"))?;
        let file = RequirementFile {
            requirement: moved(&with_lists(requirement, old)),
            added,
        };
        files.push((format!("{id}.md"), file.render()));
    }
    let notes = match notes.join("\n").trim() {
        "" => format!("# {project} requirements"),
        notes => move_links(notes),
    };
    files.push(("README.md".to_string(), format!("{notes}\n")));
    Ok(files)
}

/// The requirement with the lists its old text has, which the old parser joins
/// into one line.
fn with_lists(requirement: &Requirement, old: &str) -> Requirement {
    let field = |name: &str| {
        let start = format!("- {name}:");
        let mut lines = old
            .lines()
            .skip(requirement.line)
            .skip_while(|line| !line.starts_with(&start));
        let first = lines.next().map_or("", |line| line[start.len()..].trim());
        let rest = lines
            .take_while(|line| line.is_empty() || line.starts_with([' ', '\t']))
            .map(|line| line.strip_prefix("  ").unwrap_or(line).trim_end());
        join_lines(&std::iter::once(first).chain(rest).collect::<Vec<_>>())
    };
    Requirement {
        why: field("Why"),
        accept: field("Accept"),
        ..requirement.clone()
    }
}

/// Fails unless the files hold exactly the old file's requirements, and
/// says so in words a PR description can hold.
fn compare(project: &str, old: &str, new: &ProjectRequirements) -> Result<String> {
    let (old, errors) = parse_requirements(old);
    let mut problems: Vec<String> = errors
        .iter()
        .map(|e| format!("the old file can't be read: {e}"))
        .collect();
    problems.extend(new.problems.iter().map(|(p, e)| format!("{p}: {e}")));

    let mut left: BTreeMap<&str, &Requirement> = new
        .requirements
        .iter()
        .map(|r| (r.id.as_str(), r))
        .collect();
    for before in &old {
        match left.remove(before.id.as_str()) {
            None => problems.push(format!("{} has no file of its own", before.id)),
            Some(after) => {
                let before = &Requirement {
                    line: after.line,
                    ..moved(before)
                };
                if one_line(before) != one_line(after) {
                    problems.push(format!("{} changed", before.id));
                }
            }
        }
    }
    problems.extend(left.keys().map(|id| format!("{id} wasn't in the old file")));
    if !problems.is_empty() {
        bail!("{project} is not split the same:\n{}", problems.join("\n"));
    }
    let ids: Vec<&str> = old.iter().map(|r| r.id.as_str()).collect();
    Ok(format!(
        "{project}: all {} requirements read back the same from their own files (ID, title, priority, why, accept and status, word for word; relative links point one folder further up): {}\n",
        ids.len(),
        ids.join(", ")
    ))
}

/// The requirement as its own file says it: one folder further down.
fn moved(requirement: &Requirement) -> Requirement {
    Requirement {
        why: move_links(&requirement.why),
        accept: move_links(&requirement.accept),
        ..requirement.clone()
    }
}

/// The requirement with every line break and run of spaces as one space.
fn one_line(requirement: &Requirement) -> Requirement {
    let join = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
    Requirement {
        why: join(&requirement.why),
        accept: join(&requirement.accept),
        ..requirement.clone()
    }
}

/// Points relative Markdown links one folder further up, and a link to a
/// requirement's heading at its file.
fn move_links(text: &str) -> String {
    let mut parts = text.split("](");
    let mut out = parts.next().unwrap_or_default().to_string();
    for part in parts {
        out.push_str("](");
        let target = part.split(')').next().unwrap_or_default();
        if let Some(anchor) = target.strip_prefix('#') {
            match requirement_anchor(anchor) {
                Some(id) => {
                    out.push_str(&format!("{id}.md"));
                    out.push_str(&part[target.len()..]);
                }
                None => out.push_str(part),
            }
            continue;
        }
        if !target.starts_with('/') && !target.contains(':') {
            out.push_str("../");
        }
        out.push_str(part);
    }
    out
}

/// `COOK-001` for `cook-001-a-recipe-is-easy`, a heading's anchor.
fn requirement_anchor(anchor: &str) -> Option<String> {
    let mut words = anchor.split('-');
    let id = format!("{}-{}", words.next()?, words.next()?).to_ascii_uppercase();
    parse_requirement_id(&id).is_some().then_some(id)
}

/// The day each requirement's heading was first committed. Reads the file's
/// whole history, because a new title rewrites the heading.
fn first_written(root: &Path, path: &str) -> Result<BTreeMap<String, NaiveDate>> {
    if git::run(root, &["rev-parse", "--is-shallow-repository"])?.trim() == "true" {
        bail!(
            "this clone has no full history to date the requirements by; run `git fetch --unshallow`"
        );
    }
    let log = git::run(
        root,
        &[
            "log",
            "--follow",
            "-p",
            "--no-color",
            "--format=commit:%at",
            "--",
            path,
        ],
    )?;
    parse_first_written(&log)
}

/// Reads `git log -p`, newest first, so the last commit seen to add a
/// heading is its first.
fn parse_first_written(log: &str) -> Result<BTreeMap<String, NaiveDate>> {
    let mut first = BTreeMap::new();
    let mut day = NaiveDate::default();
    for line in log.lines() {
        if let Some(at) = line.strip_prefix("commit:") {
            day = DateTime::from_timestamp(at.parse()?, 0)
                .ok_or_else(|| anyhow!("git gave the time {at}"))?
                .date_naive();
        } else if let Some((id, _)) = line.strip_prefix("+## ").and_then(|h| h.split_once(':'))
            && parse_requirement_id(id).is_some()
        {
            first.insert(id.to_string(), day);
        }
    }
    Ok(first)
}

/// The files that still name the old one, for the author to fix.
fn still_named(root: &Path, project: &str) -> Result<String> {
    let from_the_repo = format!("{project}/{OLD_REQUIREMENTS}");
    let files = git::run(root, &["grep", "-l", "-F", "-e", "requirements.md"])?;
    let mut out = String::new();
    for file in files.lines().filter(|f| *f != from_the_repo) {
        let inside = file.starts_with(&format!("{project}/"));
        let text = fs::read_to_string(root.join(file)).unwrap_or_default();
        if inside || text.contains(&from_the_repo) {
            out.push_str(&format!("  {file}\n"));
        }
    }
    if !out.is_empty() {
        out.insert_str(0, "These files still name the old one; fix them:\n");
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const OLD: &str = "\
# Cookbook requirements

What it promises ([format](../../standards/docs/evals.md)).

## COOK-001: Readable on a phone

- Priority: must
- Why: Jim cooks from his phone ([review](reviews/deck.md)), like
  [the next one](#cook-002-searchable).
- Accept: no sideways scrolling at 375 px wide; body text at least 16 px;
  the recipe is readable within 2.5 s on a 4G phone (LCP p75).

## COOK-002: Searchable

- Priority: could
- Why: w
- Accept: only these:
  - one that goes
    on; and
  - two.
- Status: retired (2026-12-01, nobody: searches)
";

    /// A repo whose first commit wrote [`OLD`] with another title, and whose
    /// second gave COOK-001 the one it has.
    fn repo() -> Result<tempfile::TempDir> {
        let dir = tempfile::tempdir()?;
        let root = dir.path();
        fs::create_dir_all(root.join("cookbook/docs"))?;
        git::run(root, &["init", "-q", "-b", "main"])?;
        fs::write(
            root.join("cookbook/README.md"),
            "[Requirements](docs/requirements.md)\n",
        )?;
        for (text, at) in [
            (
                OLD.replace("Readable on", "Works on"),
                "2026-11-27T12:00:00Z",
            ),
            (OLD.to_string(), "2026-12-13T12:00:00Z"),
        ] {
            fs::write(root.join("cookbook/docs/requirements.md"), text)?;
            git::run(root, &["add", "."])?;
            let date = format!("--date={at}");
            git::run(
                root,
                &[
                    "-c",
                    "user.name=T",
                    "-c",
                    "user.email=t@example.com",
                    "-c",
                    "commit.gpgsign=false",
                    "-c",
                    "core.hooksPath=/dev/null",
                    "commit",
                    "-q",
                    "-m",
                    "x",
                    &date,
                ],
            )?;
        }
        Ok(dir)
    }

    #[test]
    fn splits_a_project_and_checks_it_after() -> Result<()> {
        let dir = repo()?;
        let root = dir.path();
        let dry = split(root, "cookbook", true, "main")?;
        assert!(root.join("cookbook/docs/requirements.md").exists());
        assert!(
            dry.contains("all 2 requirements read back the same"),
            "{dry}"
        );

        let said = split(root, "cookbook", false, "main")?;
        assert!(said.starts_with(&dry), "{said}");
        assert!(said.contains("still name the old one"), "{said}");
        assert!(said.contains("  cookbook/README.md\n"), "{said}");
        assert!(!root.join("cookbook/docs/requirements.md").exists());

        let folder = root.join("cookbook/docs/requirements");
        assert_eq!(
            fs::read_to_string(folder.join("COOK-001.md"))?,
            "\
---
priority: must
added: 2026-11-27
---

# COOK-001: Readable on a phone

## Why

Jim cooks from his phone ([review](../reviews/deck.md)), like [the next
one](COOK-002.md).

## Accept

no sideways scrolling at 375 px wide; body text at least 16 px; the
recipe is readable within 2.5 s on a 4G phone (LCP p75).
"
        );
        let second = fs::read_to_string(folder.join("COOK-002.md"))?;
        assert!(
            second.ends_with("\nonly these:\n- one that goes on; and\n- two.\n"),
            "{second}"
        );
        assert_eq!(
            fs::read_to_string(folder.join("README.md"))?,
            "# Cookbook requirements\n\nWhat it promises ([format](../../../standards/docs/evals.md)).\n"
        );
        assert_eq!(split(root, "cookbook", true, "main")?, dry);
        assert!(split(root, "cookbook", false, "main").is_err());

        // Any change to a requirement shows.
        let path = folder.join("COOK-001.md");
        let text = fs::read_to_string(&path)?;
        fs::write(&path, text.replace("16 px", "12 px"))?;
        fs::rename(folder.join("COOK-002.md"), folder.join("COOK-003.md"))?;
        let error = split(root, "cookbook", true, "main").err();
        let said = error.map(|e| e.to_string()).unwrap_or_default();
        assert!(said.contains("COOK-001 changed"), "{said}");
        assert!(said.contains("COOK-002 has no file"), "{said}");
        Ok(())
    }

    #[test]
    fn an_uncommitted_requirement_has_no_date() {
        let error = render("cookbook", OLD, &BTreeMap::new()).err();
        assert!(error.is_some_and(|e| e.to_string().contains("no commit wrote COOK-001")));
        assert!(render("cookbook", "# Nothing\n", &BTreeMap::new()).is_err());
        assert!(render("cookbook", "## Bad\n", &BTreeMap::new()).is_err());
    }

    #[test]
    fn moves_only_relative_links() {
        assert_eq!(
            move_links("[a](x.md#y), [b](https://e.com/a), [c](/r), [d](#words), [e](../z)"),
            "[a](../x.md#y), [b](https://e.com/a), [c](/r), [d](#words), [e](../../z)"
        );
    }

    /// Every project still on the old layout can be split.
    #[test]
    fn every_real_file_splits_the_same() -> Result<()> {
        let root = crate::check::find_root(Path::new(env!("CARGO_MANIFEST_DIR")))
            .ok_or_else(|| anyhow!("no repo root"))?;
        for project in crate::check::top_level_dirs(&root)? {
            let path = root.join(&project).join(OLD_REQUIREMENTS);
            let Some(old) = crate::check::read_optional(&path)? else {
                continue;
            };
            let added = parse_requirements(&old)
                .0
                .into_iter()
                .map(|r| (r.id, NaiveDate::default()))
                .collect();
            let files = render(&project, &old, &added)?;
            compare(
                &project,
                &old,
                &ProjectRequirements::read(None, Some(&files)),
            )?;
        }
        Ok(())
    }
}
