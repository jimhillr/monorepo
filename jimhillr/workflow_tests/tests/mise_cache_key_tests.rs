//! The mise cache is keyed on a project's tools, not on its files, so
//! projects with the same tools share one entry of the 10 GB Actions cache
//! (`Find the tool set` in mise-projects.yml).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::process::Command;
use workflow_tests::*;

/// The steps of one job of a workflow.
fn steps(workflow: &str, job: &str) -> Vec<serde_yaml::Value> {
    let content = fs::read_to_string(get_workflow_path(workflow)).expect("read the workflow");
    let yaml: serde_yaml::Value = serde_yaml::from_str(&content).expect("parse the workflow");
    yaml["jobs"][job]["steps"]
        .as_sequence()
        .expect("the job has steps")
        .clone()
}

fn toolset_script(steps: &[serde_yaml::Value]) -> String {
    steps
        .iter()
        .find(|s| s["id"].as_str() == Some("toolset"))
        .and_then(|s| s["run"].as_str())
        .expect("a toolset step")
        .to_string()
}

/// Runs the step for `project`: the tools it lists and the key it sets.
fn toolset(script: &str, project: &str) -> (Vec<String>, String) {
    let output = Path::new(env!("CARGO_TARGET_TMPDIR")).join(project.replace('/', "-"));
    fs::write(&output, "").expect("write the output file");
    let out = Command::new("bash")
        .args(["-eo", "pipefail", "-c", script])
        .current_dir(get_repo_root())
        .env("PROJECT", project)
        .env("GITHUB_OUTPUT", &output)
        .output()
        .expect("run the step");
    assert!(out.status.success(), "{project}: {out:?}");
    let tools = String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect();
    let set = fs::read_to_string(&output).expect("read the output file");
    let key = set
        .trim()
        .strip_prefix("key=")
        .expect("sets key")
        .to_string();
    (tools, key)
}

/// The tools mise gives `project`, from its mise.toml and its parents',
/// the nearest one winning.
fn merged_tools(project: &str) -> BTreeMap<String, toml::Value> {
    let root = get_repo_root();
    let mut tools = BTreeMap::new();
    for dir in Path::new(project).ancestors() {
        let Ok(text) = fs::read_to_string(root.join(dir).join("mise.toml")) else {
            continue;
        };
        let file: toml::Value = toml::from_str(&text).expect("parse a mise.toml");
        for (name, value) in file
            .get("tools")
            .and_then(|t| t.as_table())
            .into_iter()
            .flatten()
        {
            tools.entry(name.clone()).or_insert_with(|| value.clone());
        }
    }
    tools
}

#[test]
fn the_step_lists_every_projects_tools_as_mise_merges_them() {
    let root = fs::read_to_string(get_repo_root().join("mise.toml")).expect("read mise.toml");
    let root: toml::Value = toml::from_str(&root).expect("parse mise.toml");
    let projects = root["monorepo"]["config_roots"]
        .as_array()
        .expect("projects");
    let script = toolset_script(&steps("mise-projects.yml", "project"));
    let mut keys = BTreeSet::new();
    for project in projects.iter().filter_map(|p| p.as_str()) {
        let (listed, key) = toolset(&script, project);
        let listed: toml::Value = toml::from_str(&listed.join("\n")).expect("lines are TOML");
        let listed: BTreeMap<String, toml::Value> = listed
            .as_table()
            .expect("a table")
            .clone()
            .into_iter()
            .collect();
        assert_eq!(listed, merged_tools(project), "{project}");
        assert_eq!(key.len(), 16, "{project}");
        keys.insert(key);
    }
    assert!(
        keys.len() * 2 < projects.len(),
        "{} tool sets for {} projects: share more of them",
        keys.len(),
        projects.len()
    );
}

#[test]
fn projects_with_the_same_tools_share_a_cache_and_others_never_do() {
    let script = toolset_script(&steps("mise-projects.yml", "project"));
    let key = |project: &str| toolset(&script, project).1;
    assert_eq!(key("secrets/service"), key("telemetry"));
    assert_ne!(key("secrets/service"), key("chores"));
}

#[test]
fn every_project_job_uses_the_shared_key() {
    let ci = steps("mise-projects.yml", "project");
    let coverage = steps("nightly-coverage.yml", "coverage");
    assert_eq!(toolset_script(&ci), toolset_script(&coverage), "one key");
    let mise = |steps: &[serde_yaml::Value]| {
        let at = |found: &dyn Fn(&serde_yaml::Value) -> bool| {
            steps.iter().position(found).expect("the step is there")
        };
        let action = at(&|s| {
            s["uses"]
                .as_str()
                .is_some_and(|u| u.starts_with("jdx/mise-action@"))
        });
        assert!(at(&|s| s["id"].as_str() == Some("toolset")) < action);
        steps[action]["with"].clone()
    };
    let (ci, coverage) = (mise(&ci), mise(&coverage));
    assert_eq!(ci["cache_key"], coverage["cache_key"]);
    let key = ci["cache_key"].as_str().unwrap_or_default();
    for part in [
        "{{platform}}",
        "{{cache_period}}",
        "${{ steps.toolset.outputs.key }}",
    ] {
        assert!(key.contains(part), "{key} lacks {part}");
    }
    assert_eq!(coverage["cache_save"].as_bool(), Some(false));
}
