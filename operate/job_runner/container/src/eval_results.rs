//! The eval-results step: the file pane shows as each project's
//! Requirements (`pane_model::requirements::Requirements`), made without
//! rebuilding pane from the results on the `evals-results` branch, the live
//! checks the evals-observe step kept, and the requirements on `main`.
//!
//! It is what `evals verdicts --json` says now ([`crate::evals`]) with an
//! `evals` list added to each requirement: every eval and stage with its
//! newest [`HISTORY`] runs, newest first. `pane/snapshot/src/evals.rs` makes
//! the same from the branch's `verdicts.json` when pane is built, without
//! the live checks.

use std::collections::BTreeMap;
use std::path::Path;

use gix::ObjectId;
use gix::bstr::ByteSlice;
use operate_job_runner::run::MAX_OUTPUT;
use serde_json::{Map, Value};

use crate::evals;

/// What the errors call `evals verdicts`' answer.
const VERDICTS: &str = "the verdicts";
/// What the errors call the live checks.
const OBSERVED: &str = "the live checks";
const RESULTS: &str = "results/";
/// Runs kept per eval and stage, as `pane_model::requirements::HISTORY`.
const HISTORY: usize = 10;
/// What pane shows of a run.
const RUN_FIELDS: [&str; 5] = ["status", "at", "commit", "evidence", "note"];

/// (project, requirement), then (eval, stage), then its runs.
type Runs = BTreeMap<(String, String), BTreeMap<(String, String), Vec<Value>>>;

/// The file for the commit `branch` of the results and `main` of the
/// requirements, with the live checks in `observed`, and a line on what it
/// holds. `program` is the `evals` command, and its files go under `dir`.
///
/// # Errors
///
/// When `evals verdicts` fails, a file can't be read or doesn't parse
/// (named, so bad data never shows as missing), or the result is over
/// [`MAX_OUTPUT`].
pub fn run(
    (repo, id): (&gix::Repository, ObjectId),
    main: (&gix::Repository, ObjectId),
    observed: &str,
    dir: &Path,
    program: &Path,
) -> Result<(String, String), String> {
    let mut results = read(repo, id)?;
    let verdicts = evals::verdicts(main, &results, observed, dir, program)?;
    results.push((OBSERVED.to_string(), observed.to_string()));
    let made = merge(&verdicts, &results)?;
    if made.len() > MAX_OUTPUT {
        return Err(format!(
            "the result is {} bytes, over {MAX_OUTPUT}",
            made.len()
        ));
    }
    let said = format!(
        "eval-results: {} results file(s), {} bytes for pane\n",
        results.len() - 1,
        made.len()
    );
    Ok((made, said))
}

/// Every results file's path and text.
fn read(repo: &gix::Repository, id: ObjectId) -> Result<Vec<(String, String)>, String> {
    let files = repo
        .find_commit(id)
        .map_err(|e| format!("reading {id}: {e}"))?
        .tree()
        .map_err(|e| format!("reading {id}'s files: {e}"))?
        .traverse()
        .breadthfirst
        .files()
        .map_err(|e| format!("listing {id}'s files: {e}"))?;
    let mut results = Vec::new();
    for file in files.into_iter().filter(|f| f.mode.is_blob()) {
        let path = file.filepath.to_str_lossy().into_owned();
        let is_result = path.starts_with(RESULTS)
            && std::path::Path::new(&path)
                .extension()
                .is_some_and(|x| x == "jsonl");
        if !is_result {
            continue;
        }
        let mut blob = repo
            .find_blob(file.oid)
            .map_err(|e| format!("reading {path}: {e}"))?;
        let text =
            String::from_utf8(blob.take_data()).map_err(|_| format!("{path} isn't UTF-8"))?;
        results.push((path, text));
    }
    Ok(results)
}

/// Adds each requirement's runs to the verdicts. Runs of a requirement the
/// verdicts don't list are dropped: it was removed or renamed.
fn merge(verdicts: &str, results: &[(String, String)]) -> Result<String, String> {
    let mut made: Value = serde_json::from_str(verdicts).map_err(|e| format!("{VERDICTS}: {e}"))?;
    if !made["generated_at"].is_string() {
        return Err(format!("{VERDICTS}: no generated_at"));
    }
    let mut runs = collect(results)?;
    let projects = made["projects"]
        .as_array_mut()
        .ok_or_else(|| format!("{VERDICTS}: no projects"))?;
    for project in projects {
        let name = text(project, "project").to_string();
        let requirements = project
            .get_mut("requirements")
            .and_then(Value::as_array_mut);
        for requirement in requirements.into_iter().flatten() {
            let key = (name.clone(), text(requirement, "requirement").to_string());
            if let (Some(evals), Some(fields)) = (runs.remove(&key), requirement.as_object_mut()) {
                fields.insert("evals".to_string(), newest(evals));
            }
        }
    }
    Ok(made.to_string())
}

fn text<'a>(value: &'a Value, field: &str) -> &'a str {
    value.get(field).and_then(Value::as_str).unwrap_or_default()
}

/// Every results line, by requirement, eval and stage.
fn collect(results: &[(String, String)]) -> Result<Runs, String> {
    let mut runs = Runs::new();
    for (path, lines) in results {
        for (i, line) in lines.lines().enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            let bad = |why: &str| format!("{path}:{}: {why}", i + 1);
            let mut line: Map<String, Value> =
                serde_json::from_str(line).map_err(|e| bad(&e.to_string()))?;
            let mut take = |field: &str| match line.remove(field) {
                Some(Value::String(s)) => Ok(s),
                _ => Err(bad(&format!("no {field}"))),
            };
            let requirement = (take("project")?, take("requirement")?);
            let eval = (take("eval")?, take("stage")?);
            if !line.get("at").is_some_and(Value::is_string)
                || !line.get("status").is_some_and(Value::is_string)
            {
                return Err(bad("no at or status"));
            }
            line.retain(|field, _| RUN_FIELDS.contains(&field.as_str()));
            runs.entry(requirement)
                .or_default()
                .entry(eval)
                .or_default()
                .push(Value::Object(line));
        }
    }
    Ok(runs)
}

/// The `evals` list: each eval and stage with its newest runs first.
fn newest(evals: BTreeMap<(String, String), Vec<Value>>) -> Value {
    evals
        .into_iter()
        .map(|((eval, stage), mut runs)| {
            // RFC 3339 times in UTC sort as text.
            runs.sort_by(|a, b| text(b, "at").cmp(text(a, "at")));
            runs.truncate(HISTORY);
            serde_json::json!({ "eval": eval, "stage": stage, "runs": runs })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const VERDICTS_JSON: &str = r#"{"generated_at":"2026-12-24T04:00:00Z","projects":[
      {"project":"pane","musts":1,"requirements":[
        {"requirement":"PANE-001","title":"Today","priority":"must","verdict":"met"},
        {"requirement":"PANE-002","title":"Main","priority":"should","verdict":"at-risk"}]},
      {"project":"empty"}]}"#;

    fn line(requirement: &str, stage: &str, at: &str) -> String {
        format!(
            r#"{{"project":"pane","requirement":"{requirement}","eval":"today","stage":"{stage}","kind":"http","value":2.0,"commit":"abc","status":"pass","evidence":"https://e/1","run":"1","note":"ok","at":"{at}","by":"ci"}}"#
        )
    }

    fn merged(lines: &[String]) -> Value {
        let file = ("results/pane/2026-12.jsonl".to_string(), lines.join("\n"));
        serde_json::from_str(&merge(VERDICTS_JSON, &[file]).unwrap()).unwrap()
    }

    #[test]
    fn each_requirement_gets_its_newest_runs() {
        let mut lines: Vec<String> = (1..=HISTORY + 3)
            .map(|day| line("PANE-001", "ci", &format!("2026-12-{day:02}T00:00:00Z")))
            .collect();
        lines.push(line("PANE-001", "cd", "2026-12-01T00:00:00Z"));
        lines.push(line("PANE-099", "ci", "2026-12-01T00:00:00Z"));
        lines.push(String::new());
        let made = merged(&lines);
        assert_eq!(made["generated_at"], "2026-12-24T04:00:00Z");
        let requirements = &made["projects"][0]["requirements"];
        let evals = requirements[0]["evals"].as_array().unwrap();
        assert_eq!(evals.len(), 2);
        assert_eq!(evals[0]["stage"], "cd");
        let ci = evals[1]["runs"].as_array().unwrap();
        assert_eq!(ci.len(), HISTORY);
        assert_eq!(
            ci[0],
            serde_json::json!({"status": "pass", "at": "2026-12-13T00:00:00Z",
                "commit": "abc", "evidence": "https://e/1", "note": "ok"})
        );
        assert!(requirements[1].get("evals").is_none());
        assert_eq!(requirements[1]["title"], "Main");
    }

    #[test]
    fn bad_data_names_its_file_and_line() {
        let bad =
            |text: &str| collect(&[("results/x.jsonl".to_string(), text.to_string())]).unwrap_err();
        assert!(bad("\n{oops").starts_with("results/x.jsonl:2:"));
        assert!(bad("{}").contains("no project"));
        let no_time = line("PANE-001", "ci", "").replace("\"at\":\"\",", "");
        assert!(bad(&no_time).contains("no at"));
        assert!(merge("[]", &[]).unwrap_err().starts_with(VERDICTS));
        assert!(merge("{oops", &[]).unwrap_err().starts_with(VERDICTS));
    }

    #[test]
    fn reads_only_the_results_of_the_commit() {
        let dir = std::env::temp_dir().join(format!("job-runner-ev-{}", std::process::id()));
        let _ = clean(&dir);
        let repo = gix::init_bare(&dir).unwrap();
        let commit = |files: &[(&str, &str)]| {
            let empty = repo.empty_tree().id;
            let mut editor = repo.edit_tree(empty).unwrap();
            for (path, text) in files {
                let blob = repo.write_blob(text).unwrap();
                editor
                    .upsert(*path, gix::object::tree::EntryKind::Blob, blob)
                    .unwrap();
            }
            let tree = editor.write().unwrap();
            let who = gix::actor::SignatureRef {
                name: "Test".into(),
                email: "test@example.com".into(),
                time: "0 +0000",
            };
            repo.commit_as(who, who, "HEAD", "files", tree, repo.head_id().ok())
                .unwrap()
                .detach()
        };
        let run_line = line("PANE-001", "ci", "2026-12-01T00:00:00Z");
        let id = commit(&[
            ("verdicts.json", "{oops"),
            ("results/pane/2026-12.jsonl", &run_line),
            ("results/pane/notes.md", "{oops"),
            ("other/2026-12.jsonl", "{oops"),
        ]);
        let results = read(&repo, id).unwrap();
        assert_eq!(
            results,
            [("results/pane/2026-12.jsonl".to_string(), run_line)]
        );
        let _ = clean(&dir);
    }

    #[expect(clippy::disallowed_methods, reason = "clears a test folder")]
    fn clean(dir: &std::path::Path) -> std::io::Result<()> {
        std::fs::remove_dir_all(dir)
    }
}
