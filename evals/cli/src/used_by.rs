//! `used-by` evals: a library has no address of its own, so a live product
//! built with it proves its promises (evals decision 0001). The library's
//! `evals.toml` names one of the product's production evals, and that eval's
//! stored results count for the library as they are. Nothing runs twice, and
//! nothing is stored twice: this reads them when verdicts are computed.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use evals_model::{Eval, EvalResult, Kind, parse_evals};

use crate::check::{EVALS, Finding, index_tests, read_optional, top_level_dirs};

/// `results`, plus a copy of each product result a `used-by` eval names,
/// under the library's project, requirement and eval.
pub fn with_used_by(root: &Path, results: &[EvalResult]) -> Result<Vec<EvalResult>> {
    let mut all = results.to_vec();
    for library in top_level_dirs(root)? {
        for eval in read_evals(root, &library)? {
            let Kind::UsedBy {
                project,
                eval: named,
            } = &eval.kind
            else {
                continue;
            };
            let theirs = results.iter().filter(|r| {
                r.project == *project && r.eval == *named && eval.run_stage(r.stage).is_some()
            });
            all.extend(theirs.map(|r| EvalResult {
                project: library.clone(),
                requirement: eval.requirement.clone(),
                eval: eval.id.clone(),
                note: Some(match &r.note {
                    Some(note) => format!("{project}'s `{named}`: {note}"),
                    None => format!("{project}'s `{named}`"),
                }),
                ..r.clone()
            }));
        }
    }
    Ok(all)
}

/// A project's evals, or none when it has no `evals.toml` or one that
/// doesn't parse (`evals check` reports that).
fn read_evals(root: &Path, project: &str) -> Result<Vec<Eval>> {
    let text = read_optional(&root.join(project).join(EVALS))?;
    Ok(text
        .and_then(|text| parse_evals(&text).ok())
        .map(|file| file.evals)
        .unwrap_or_default())
}

/// EVL-007: a `used-by` eval names a real production eval of a product that
/// is built with the library.
pub fn check(root: &Path, library: &str) -> Result<Vec<Finding>> {
    let mut findings = Vec::new();
    for eval in read_evals(root, library)? {
        let Kind::UsedBy {
            project,
            eval: named,
        } = &eval.kind
        else {
            continue;
        };
        if let Some(problem) = problem(root, library, &eval, project, named)? {
            findings.push(Finding {
                code: Some("EVL-007"),
                path: format!("{library}/{EVALS}"),
                line: None,
                message: format!("used-by eval `{}` {problem}", eval.id),
            });
        }
    }
    Ok(findings)
}

fn problem(
    root: &Path,
    library: &str,
    eval: &Eval,
    project: &str,
    named: &str,
) -> Result<Option<String>> {
    if project == library {
        return Ok(Some("names its own project; name a product's eval".into()));
    }
    // A name from top_level_dirs is one folder, so it can't leave the repo.
    if !top_level_dirs(root)?.iter().any(|dir| dir == project) {
        return Ok(Some(format!("names {project}, which is not a project")));
    }
    let theirs = read_evals(root, project)?;
    let Some(theirs) = theirs.iter().find(|e| e.id == named) else {
        return Ok(Some(format!(
            "names `{named}`, which is not in {project}/{EVALS}"
        )));
    };
    if matches!(theirs.kind, Kind::UsedBy { .. }) {
        return Ok(Some(format!(
            "names {project}'s `{named}`, itself a used-by eval; name the one that runs"
        )));
    }
    if let Some(stage) = eval.stages.iter().find(|s| !theirs.stages.contains(s)) {
        return Ok(Some(format!(
            "lists stage {}, which {project}'s `{named}` doesn't run in",
            stage.as_str()
        )));
    }
    if !libraries_of(root, project)?.contains(library) {
        return Ok(Some(format!(
            "names {project}, but no Cargo.toml there depends on {library}, so its checks prove nothing about it"
        )));
    }
    Ok(None)
}

/// The top-level projects `project` ships with: the path dependencies of
/// every `Cargo.toml` in it, without the ones only tests or builds use.
fn libraries_of(root: &Path, project: &str) -> Result<BTreeSet<String>> {
    let dir = root.join(project);
    let mut found = BTreeSet::new();
    for file in index_tests(&dir)?.files {
        let Some(folder) = file.strip_suffix("Cargo.toml") else {
            continue;
        };
        if !(folder.is_empty() || folder.ends_with('/')) {
            continue;
        }
        let path = dir.join(&file);
        let text =
            fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
        let Ok(manifest) = toml::from_str::<toml::Table>(&text) else {
            continue;
        };
        let from = format!("{project}/{folder}");
        found.extend(shipped_paths(&manifest).filter_map(|path| top_level_of(&from, path)));
    }
    Ok(found)
}

/// The `path` of each dependency in `[dependencies]`,
/// `[workspace.dependencies]` and `[target.*.dependencies]`.
fn shipped_paths(manifest: &toml::Table) -> impl Iterator<Item = &str> {
    let targets = manifest
        .get("target")
        .and_then(toml::Value::as_table)
        .into_iter()
        .flat_map(|targets| targets.values());
    [Some(manifest), table(manifest.get("workspace"))]
        .into_iter()
        .flatten()
        .chain(targets.filter_map(toml::Value::as_table))
        .filter_map(|owner| table(owner.get("dependencies")))
        .flat_map(|dependencies| dependencies.values())
        .filter_map(|dependency| dependency.get("path").and_then(toml::Value::as_str))
}

fn table(value: Option<&toml::Value>) -> Option<&toml::Table> {
    value.and_then(toml::Value::as_table)
}

/// The top-level folder `path` leads to from the folder `from`, both
/// relative to the repo root; `None` when it leaves the repo.
fn top_level_of(from: &str, path: &str) -> Option<String> {
    let mut parts: Vec<&str> = Vec::new();
    for part in from.split('/').chain(path.split('/')) {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            name => parts.push(name),
        }
    }
    parts.first().map(ToString::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::publish::parse_results;
    use crate::store::compute;
    use chrono::{DateTime, TimeZone, Utc};
    use evals_model::Verdict;

    const PRODUCT: &str = r#"prefix = "BEAR"

[[eval]]
id = "form-sends-once"
requirement = "BEAR-010"
stages = ["ci", "cd"]
kind = "playwright"

[[eval]]
id = "only-in-ci"
requirement = "BEAR-010"
stages = ["ci"]
kind = "playwright"
"#;

    fn library(project: &str, eval: &str) -> String {
        format!(
            "prefix = \"FDBK\"\n\n[[eval]]\nid = \"in-a-product\"\nrequirement = \"FDBK-001\"\nstages = [\"cd\"]\nkind = \"used-by\"\nproject = \"{project}\"\neval = \"{eval}\"\n"
        )
    }

    fn repo(evals: &str, manifest: &str) -> Result<tempfile::TempDir> {
        let root = tempfile::tempdir()?;
        for dir in ["feedback/docs", "bear_down/web", "pane"] {
            fs::create_dir_all(root.path().join(dir))?;
        }
        fs::write(
            root.path().join("feedback/docs/requirements.md"),
            "# feedback requirements\n\n## FDBK-001: Nothing is sent until Send\n\n- Priority: must\n- Why: Trust.\n- Accept: Send makes exactly one request.\n",
        )?;
        fs::write(root.path().join("feedback/evals.toml"), evals)?;
        fs::write(root.path().join("bear_down/evals.toml"), PRODUCT)?;
        fs::write(root.path().join("bear_down/web/Cargo.toml"), manifest)?;
        Ok(root)
    }

    const DEPENDS: &str = "[dependencies]\nform = { path = \"../../feedback/dioxus\" }\n";

    fn now() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 12, 10, 12, 0, 0)
            .single()
            .unwrap_or_default()
    }

    fn result(stage: &str, status: &str, at: &str) -> Result<Vec<EvalResult>> {
        parse_results(&format!(
            r#"{{"project":"bear_down","requirement":"BEAR-010","eval":"form-sends-once","stage":"{stage}","kind":"playwright","commit":"c","status":"{status}","evidence":"https://e/1","note":"3 tests passed","at":"{at}","by":"ci"}}"#
        ))
    }

    fn verdict(root: &Path, results: &[EvalResult]) -> Result<Verdict> {
        let file = compute(root, results, Some("feedback"), now())?;
        Ok(file.projects[0].requirements[0].verdict)
    }

    #[test]
    fn a_products_live_check_decides_the_librarys_verdict() -> Result<()> {
        let root = repo(&library("bear_down", "form-sends-once"), DEPENDS)?;
        let fresh = "2026-12-10T08:00:00Z";
        for (stage, status, at, want) in [
            ("cd", "pass", fresh, Verdict::Met),
            ("cd", "fail", fresh, Verdict::NotMet),
            // The same freshness rule as the product's own promises.
            ("cd", "pass", "2026-12-01T08:00:00Z", Verdict::AtRisk),
            // A ci pass is never production evidence.
            ("ci", "pass", fresh, Verdict::Unknown),
        ] {
            let got = verdict(root.path(), &result(stage, status, at)?)?;
            assert_eq!(got, want, "{stage} {status} {at}");
        }
        assert_eq!(verdict(root.path(), &[])?, Verdict::Unknown);
        Ok(())
    }

    #[test]
    fn a_borrowed_result_says_where_it_came_from() -> Result<()> {
        let root = repo(&library("bear_down", "form-sends-once"), DEPENDS)?;
        let results = result("cd", "pass", "2026-12-10T08:00:00Z")?;
        let all = with_used_by(root.path(), &results)?;
        assert_eq!((all.len(), &all[0]), (2, &results[0]));
        let ours = &all[1];
        assert_eq!(
            (
                ours.project.as_str(),
                ours.requirement.as_str(),
                ours.eval.as_str()
            ),
            ("feedback", "FDBK-001", "in-a-product")
        );
        assert_eq!(ours.evidence.as_deref(), Some("https://e/1"));
        assert_eq!(
            ours.note.as_deref(),
            Some("bear_down's `form-sends-once`: 3 tests passed")
        );
        Ok(())
    }

    #[test]
    fn evl_007_refuses_a_name_that_proves_nothing() -> Result<()> {
        let message = |project: &str, eval: &str, manifest: &str| -> Result<String> {
            let root = repo(&library(project, eval), manifest)?;
            let findings = check(root.path(), "feedback")?;
            assert!(findings.iter().all(|f| f.code == Some("EVL-007")));
            Ok(findings
                .into_iter()
                .map(|f| f.message)
                .collect::<Vec<_>>()
                .join("; "))
        };
        assert_eq!(message("bear_down", "form-sends-once", DEPENDS)?, "");
        for (project, eval, manifest, want) in [
            ("feedback", "in-a-product", DEPENDS, "its own project"),
            ("nowhere", "form-sends-once", DEPENDS, "not a project"),
            ("..", "form-sends-once", DEPENDS, "not a project"),
            ("bear_down", "gone", DEPENDS, "not in bear_down/evals.toml"),
            (
                "bear_down",
                "only-in-ci",
                DEPENDS,
                "lists stage cd, which bear_down's `only-in-ci` doesn't run in",
            ),
            (
                "bear_down",
                "form-sends-once",
                "[dependencies]\nserde = \"1\"\n",
                "depends on feedback",
            ),
            // A library only the product's tests use isn't in the product.
            (
                "bear_down",
                "form-sends-once",
                "[dev-dependencies]\nform = { path = \"../../feedback/dioxus\" }\n",
                "depends on feedback",
            ),
        ] {
            let got = message(project, eval, manifest)?;
            assert!(got.contains(want), "{project} {eval}: {got:?}");
        }
        Ok(())
    }

    #[test]
    fn evl_007_refuses_a_chain() -> Result<()> {
        let root = repo(&library("bear_down", "form-sends-once"), DEPENDS)?;
        fs::write(
            root.path().join("bear_down/evals.toml"),
            library("pane", "x").replace("in-a-product", "form-sends-once"),
        )?;
        let findings = check(root.path(), "feedback")?;
        assert!(
            findings[0].message.contains("itself a used-by eval"),
            "{findings:?}"
        );
        Ok(())
    }

    #[test]
    fn finds_every_way_a_manifest_names_a_library() {
        let manifest = "[workspace.dependencies]\na = { path = \"../a\" }\n[target.'cfg(unix)'.dependencies]\nb = { path = \"../b/core\" }\n[dependencies]\nown = { path = \"web\" }\nout = { path = \"../../x\" }\nserde = \"1\"\n[build-dependencies]\nc = { path = \"../c\" }\n";
        let manifest: toml::Table = toml::from_str(manifest).unwrap_or_default();
        let found: BTreeSet<String> = shipped_paths(&manifest)
            .filter_map(|p| top_level_of("app/", p))
            .collect();
        let names: Vec<&str> = found.iter().map(String::as_str).collect();
        assert_eq!(names, ["a", "app", "b"]);
    }
}
