//! SEC-008: deploy tasks in the shared task files (standards/tasks/*.toml,
//! where each top-level table is a task) and in each project's mise.toml
//! (its `[tasks]` table) build nothing.

use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result};
use toml::Value;

use super::Finding;
use super::scan::{find_build, is_deploy_task};

/// The shell a task runs: its `run` string, or each entry of a `run` list.
fn run_text(task: &Value) -> String {
    match task {
        Value::String(s) => s.clone(),
        Value::Table(t) => match t.get("run") {
            Some(Value::String(s)) => s.clone(),
            Some(Value::Array(a)) => a
                .iter()
                .filter_map(Value::as_str)
                .collect::<Vec<_>>()
                .join("\n"),
            _ => String::new(),
        },
        _ => String::new(),
    }
}

/// A task this one depends on that isn't a deploy task.
fn build_dependency(task: &Value) -> Option<String> {
    task.get("depends")?
        .as_array()?
        .iter()
        .filter_map(Value::as_str)
        .find(|d| !is_deploy_task(d))
        .map(|d| format!("depends = [\"{d}\"]"))
}

/// SEC-008 findings for one task file's tasks.
pub fn check_task_table(file: &str, tasks: &toml::Table) -> Vec<Finding> {
    tasks
        .iter()
        .filter(|(name, _)| is_deploy_task(name))
        .filter_map(|(name, task)| {
            let build = build_dependency(task).or_else(|| find_build(&run_text(task)))?;
            Some(Finding {
                code: "SEC-008",
                file: file.to_string(),
                place: name.clone(),
                build,
            })
        })
        .collect()
}

fn tracked(root: &Path, patterns: &[&str]) -> Result<Vec<String>> {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["ls-files", "--"])
        .args(patterns)
        .output()
        .context("running git ls-files")?;
    anyhow::ensure!(out.status.success(), "git ls-files failed");
    Ok(String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(ToString::to_string)
        .collect())
}

/// SEC-008 over every shared task file and project mise.toml.
pub fn check_tasks(root: &Path) -> Result<Vec<Finding>> {
    let mut findings = Vec::new();
    for file in tracked(
        root,
        &["standards/tasks/*.toml", "mise.toml", "*/mise.toml"],
    )? {
        let text =
            std::fs::read_to_string(root.join(&file)).with_context(|| format!("reading {file}"))?;
        let table: toml::Table =
            toml::from_str(&text).with_context(|| format!("parsing {file}"))?;
        let tasks = if file.starts_with("standards/tasks/") {
            Some(table)
        } else {
            table.get("tasks").and_then(Value::as_table).cloned()
        };
        if let Some(tasks) = tasks {
            findings.extend(check_task_table(&file, &tasks));
        }
    }
    Ok(findings)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(text: &str) -> Vec<Finding> {
        let table: toml::Table = toml::from_str(text).unwrap_or_default();
        check_task_table("t.toml", &table)
    }

    #[test]
    fn a_deploy_that_builds_fails() {
        assert_eq!(check("[deploy]\nrun = \"wrangler deploy\"\n").len(), 1);
        assert_eq!(
            check("[deploy]\ndepends = [\"release\"]\nrun = \"wrangler pages deploy\"\n").len(),
            1
        );
        assert_eq!(
            check("[\"deploy:worker\"]\nrun = [\"echo hi\", \"cargo run -p x\"]\n").len(),
            1
        );
    }

    #[test]
    fn an_upload_and_other_tasks_pass() {
        let text = "[release]\nrun = \"cargo build\"\n\
                    [deploy]\nrun = '''\nmise run deploy:data\nwrangler pages deploy\n'''\n\
                    [\"deploy:data\"]\nrun = \"true\"\n";
        assert_eq!(check(text), Vec::<Finding>::new());
    }
}
