//! `evals landed`: the `ci` results of the pull request runs that cover a
//! landing.
//!
//! After one gate landing, main skips `mise run ci` in the projects whose
//! pull request already passed it on the same inputs (`chores main-deploy`),
//! so main has no `ci` results of its own for them. The results of the runs
//! it trusted instead are the evidence. This picks them out of those runs'
//! `evals-results-<project>` files, which the caller has already fetched, so
//! it works the same wherever CI runs and keeps its files.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use evals_model::{EvalResult, Stage};
use serde::Deserialize;

use crate::publish::parse_results;

/// The file in each run's `evals-results-<project>` folder.
const RESULTS_FILE: &str = "evals-results.jsonl";

/// The part of `chores main-deploy --json` read here.
#[derive(Debug, Deserialize)]
pub struct Plan {
    pub passes: Vec<Pass>,
    /// Projects that passed too, before main changed something they depend
    /// on.
    #[serde(default)]
    pub tested: Vec<Pass>,
}

/// A project whose `ci` passed in `run`.
#[derive(Debug, Deserialize)]
pub struct Pass {
    pub project: String,
    pub run: u64,
}

/// The results under `dir` (`<run>/evals-results-<project>/`) of the plan's
/// passes, recorded against `commit`, the landing, since the commit a pull
/// request's run tested is never on main. A `tested` project's inputs aren't
/// the landing's, so its results keep the commit they ran on. Time and
/// evidence stay the run's own. A pass speaks only for its own project's `ci`, so any other
/// line is dropped. Also returns a note for each file left out: one that
/// can't be read must not cost the others.
pub fn collect(plan: &Plan, dir: &Path, commit: &str) -> (Vec<EvalResult>, Vec<String>) {
    let mut results = Vec::new();
    let mut notes = Vec::new();
    let covered = plan.passes.iter().map(|p| (p, Some(commit)));
    let tested = plan.tested.iter().map(|p| (p, None));
    for (pass, landed) in covered.chain(tested) {
        match read(pass, dir) {
            Ok(None) => notes.push(format!(
                "{} has no results in run {}",
                pass.project, pass.run
            )),
            Ok(Some(rows)) => {
                let top = pass.project.split('/').next().unwrap_or_default();
                let all = rows.len();
                let own: Vec<EvalResult> = rows
                    .into_iter()
                    .filter(|r| r.project == top && r.stage == Stage::Ci)
                    .map(|r| EvalResult {
                        commit: landed.map_or_else(|| r.commit.clone(), str::to_string),
                        ..r
                    })
                    .collect();
                if own.len() < all {
                    notes.push(format!(
                        "{}: dropped {} result(s) in run {} that aren't {top}'s ci",
                        pass.project,
                        all - own.len(),
                        pass.run
                    ));
                }
                results.extend(own);
            }
            Err(e) => notes.push(format!("{}: {e:#}", pass.project)),
        }
    }
    (results, notes)
}

fn read(pass: &Pass, dir: &Path) -> Result<Option<Vec<EvalResult>>> {
    // The artifact name mise-projects.yml gives each project's results.
    let artifact = format!("evals-results-{}", pass.project.replace('/', "-"));
    let path = dir
        .join(pass.run.to_string())
        .join(artifact)
        .join(RESULTS_FILE);
    if !path.is_file() {
        return Ok(None);
    }
    let text = fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    parse_results(&text)
        .map(Some)
        .with_context(|| path.display().to_string())
}

/// How many results each project has, for the log.
pub fn counts(results: &[EvalResult]) -> String {
    let mut by_project: BTreeMap<&str, usize> = BTreeMap::new();
    for result in results {
        *by_project.entry(&result.project).or_default() += 1;
    }
    by_project
        .iter()
        .map(|(project, n)| format!("{project} {n}"))
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(project: &str, eval: &str, stage: &str) -> String {
        format!(
            r#"{{"project":"{project}","requirement":"COOK-001","eval":"{eval}","stage":"{stage}","kind":"cargo","commit":"merge","status":"pass","evidence":"https://e/runs/7","run":"7","at":"2026-12-26T20:00:00Z","by":"ci"}}"#
        )
    }

    fn save(dir: &Path, run: u64, artifact: &str, lines: &[String]) -> Result<()> {
        let folder = dir.join(run.to_string()).join(artifact);
        fs::create_dir_all(&folder)?;
        fs::write(folder.join(RESULTS_FILE), lines.join("\n"))?;
        Ok(())
    }

    fn plan(passes: &[(&str, u64)]) -> Plan {
        Plan {
            passes: passes
                .iter()
                .map(|(project, run)| Pass {
                    project: (*project).to_string(),
                    run: *run,
                })
                .collect(),
            tested: Vec::new(),
        }
    }

    #[test]
    fn takes_each_projects_results_from_the_run_that_covers_it() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let results = "evals-results-cookbook-web";
        save(dir.path(), 7, results, &[line("cookbook", "old", "ci")])?;
        save(dir.path(), 8, results, &[line("cookbook", "new", "ci")])?;
        // Run 8 also checked bear_down, but no pass of it covers the landing.
        let other = [line("bear_down", "stale", "ci")];
        save(dir.path(), 8, "evals-results-bear_down", &other)?;

        let (got, notes) = collect(&plan(&[("cookbook/web", 8)]), dir.path(), "landed");
        assert_eq!(notes, Vec::<String>::new());
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].eval, "new");
        assert_eq!(got[0].commit, "landed");
        assert_eq!(got[0].evidence.as_deref(), Some("https://e/runs/7"));
        assert_eq!(got[0].at.to_rfc3339(), "2026-12-26T20:00:00+00:00");
        assert_eq!(counts(&got), "cookbook 1");
        Ok(())
    }

    #[test]
    fn a_result_from_before_main_moved_keeps_its_own_commit() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let rows = [
            line("cookbook", "new", "ci"),
            line("cookbook", "live", "cd"),
        ];
        save(dir.path(), 7, "evals-results-cookbook", &rows)?;
        let plan = Plan {
            passes: Vec::new(),
            tested: plan(&[("cookbook", 7)]).passes,
        };
        let (got, _) = collect(&plan, dir.path(), "landed");
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].commit, "merge");
        Ok(())
    }

    #[test]
    fn a_pull_request_cant_claim_production_or_another_projects_results() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let lines = [
            line("cookbook", "mine", "ci"),
            line("cookbook", "live", "cd"),
            line("cookbook", "rated", "human"),
            line("bear_down", "theirs", "ci"),
        ];
        save(dir.path(), 7, "evals-results-cookbook", &lines)?;
        let (got, notes) = collect(&plan(&[("cookbook", 7)]), dir.path(), "landed");
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].eval, "mine");
        assert_eq!(notes.len(), 1, "{notes:?}");
        Ok(())
    }

    #[test]
    fn a_missing_or_broken_file_keeps_the_others() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let good = [line("cookbook", "good", "ci")];
        save(dir.path(), 7, "evals-results-cookbook", &good)?;
        save(dir.path(), 7, "evals-results-cahokia", &["{".to_string()])?;
        let passes = plan(&[("cahokia", 7), ("cookbook", 7), ("evals", 7)]);
        let (got, notes) = collect(&passes, dir.path(), "landed");
        assert_eq!(got.len(), 1);
        assert_eq!(notes.len(), 2, "{notes:?}");
        assert!(notes[0].starts_with("cahokia: ") && notes[1].contains("no results in run 7"));
        Ok(())
    }

    #[test]
    fn reads_the_plan_chores_writes() -> Result<()> {
        let json = r#"{"mode":"deploy-only","pr":"u","head":"h","verified":["evals"],"passes":[{"project":"evals","run":9,"head":"h","url":"u","compared":"tested-merge"}],"tested":[{"project":"cost","run":8}],"reasons":[]}"#;
        let plan: Plan = serde_json::from_str(json)?;
        assert_eq!(
            (plan.passes[0].project.as_str(), plan.passes[0].run),
            ("evals", 9)
        );
        Ok(())
    }
}
