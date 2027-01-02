//! Which build folders a project's Rust cache holds, and who saves it
//! (`Find the build folders` in mise-projects.yml).

use std::fs;
use std::path::Path;
use std::process::Command;
use workflow_tests::*;

const MAIN: &str = "refs/heads/main";

fn steps() -> Vec<serde_yaml::Value> {
    let content = fs::read_to_string(get_workflow_path("mise-projects.yml")).expect("read it");
    let yaml: serde_yaml::Value = serde_yaml::from_str(&content).expect("parse it");
    yaml["jobs"]["project"]["steps"]
        .as_sequence()
        .expect("the job has steps")
        .clone()
}

#[derive(Debug, PartialEq)]
struct Builds {
    key: String,
    save: bool,
    folders: Vec<String>,
}

/// Runs the step for `project`; `releases` is what the workflow passes for a
/// run that builds the release.
fn builds(project: &str, git_ref: &str, releases: bool) -> Builds {
    let steps = steps();
    let script = steps
        .iter()
        .find(|s| s["id"].as_str() == Some("builds"))
        .and_then(|s| s["run"].as_str())
        .expect("a builds step");
    let name = format!("builds-{project}-{git_ref}-{releases}").replace('/', "-");
    let output = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::write(&output, "").expect("write the output file");
    let out = Command::new("bash")
        .args(["-eo", "pipefail", "-c", script])
        .current_dir(get_repo_root())
        .env("PROJECT", project)
        .env("RELEASES", releases.to_string())
        .env("GITHUB_REF", git_ref)
        .env("GITHUB_OUTPUT", &output)
        .output()
        .expect("run the step");
    assert!(out.status.success(), "{project}: {out:?}");
    let text = fs::read_to_string(&output).expect("read the output file");
    let value = |name: &str| {
        text.lines()
            .find_map(|l| l.strip_prefix(name))
            .unwrap_or_else(|| panic!("{project} sets no {name}: {text}"))
            .to_string()
    };
    Builds {
        key: value("key="),
        save: value("save=") == "true",
        folders: text
            .lines()
            .skip_while(|l| *l != "folders<<END")
            .skip(1)
            .take_while(|l| *l != "END")
            .map(str::to_string)
            .collect(),
    }
}

#[test]
fn a_deploy_caches_every_folder_its_release_compiles() {
    for (project, folders) in [
        ("pane/cloudflare", vec!["pane/cloudflare", "pane"]),
        (
            "bear_down/cloudflare",
            vec!["bear_down/cloudflare", "bear_down"],
        ),
        ("cahokia/cloudflare", vec!["cahokia"]),
        (
            "sparkhill/blue_eel_manage_worker",
            vec![
                "sparkhill/blue_eel_manage_worker",
                "sparkhill/blue_eel",
                "sparkhill/blue_eel_bevy",
            ],
        ),
    ] {
        let found = builds(project, MAIN, true);
        assert_eq!(found.folders, folders, "{project}");
        assert_eq!(found.key, project);
        assert!(found.save, "{project}: its deploy saves it");
    }
}

/// A cache is never written twice, so one saved without a release would keep
/// every later deploy compiling from cold.
#[test]
fn only_a_run_that_builds_the_release_saves_a_deploying_projects_cache() {
    assert!(!builds("pane/cloudflare", MAIN, false).save, "nightly");
    assert!(!builds("telemetry", MAIN, false).save, "nightly");
    let step = steps()
        .into_iter()
        .find(|s| s["id"].as_str() == Some("builds"))
        .expect("a builds step");
    assert_eq!(
        step["env"]["RELEASES"].as_str(),
        Some(concat!(
            "${{ inputs.deploy && !inputs.reuse_release && (github.job == 'bundle' ",
            "|| !contains(fromJSON(needs.plan.outputs.bundled), matrix.project)) }}"
        )),
        "a reused release compiles nothing, and a bundled project's `bundle` job builds its"
    );
}

#[test]
fn a_member_that_does_not_deploy_restores_its_workspaces_cache() {
    let web = builds("bear_down/web", MAIN, false);
    let workspace = builds("bear_down", MAIN, false);
    assert_eq!(
        (&web.key, &web.folders),
        (&workspace.key, &workspace.folders)
    );
    assert!(workspace.save && !web.save);
}

#[test]
fn a_pull_request_never_saves() {
    for project in ["pane/cloudflare", "bear_down", "bear_down/web", "chores"] {
        let found = builds(project, "refs/pull/1/merge", false);
        assert!(!found.save, "{project}");
    }
}

#[test]
fn a_project_with_no_crate_has_its_own_folder() {
    let found = builds("athenaeum", MAIN, false);
    assert_eq!(found.folders, ["athenaeum"]);
}
