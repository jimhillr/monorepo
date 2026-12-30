//! A change of documents only gets no CI (forge decision 0024): the merge
//! gate and both workflows hold the same list, and every document that code
//! reads still brings CI.

use ci_gate::ci_paths::{CI_PATHS, runs_ci};
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use workflow_tests::*;

fn git(args: &[&str]) -> Vec<String> {
    let out = Command::new("git")
        .args(args)
        .current_dir(get_repo_root())
        .output()
        .unwrap_or_else(|e| panic!("git {args:?}: {e}"));
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(str::to_string)
        .collect()
}

/// `relative` seen from the folder `from`, as a path from the repo root.
fn resolve(from: &Path, relative: &str) -> String {
    let mut path = PathBuf::new();
    for part in from.join(relative).components() {
        match part {
            Component::ParentDir => {
                path.pop();
            }
            Component::CurDir => {}
            other => path.push(other),
        }
    }
    path.to_string_lossy().into_owned()
}

fn folder(file: &str) -> &Path {
    Path::new(file).parent().unwrap_or(Path::new(""))
}

#[test]
fn both_workflows_and_the_gate_hold_the_same_list() {
    for (workflow, event) in [
        ("pull-request-ci.yml", "pull_request"),
        ("push-main.yml", "push"),
    ] {
        let text = fs::read_to_string(get_workflow_path(workflow))
            .unwrap_or_else(|e| panic!("{workflow}: {e}"));
        let yaml: serde_yaml::Value =
            serde_yaml::from_str(&text).unwrap_or_else(|e| panic!("{workflow}: {e}"));
        let paths: Vec<&str> = yaml["on"][event]["paths"]
            .as_sequence()
            .unwrap_or_else(|| panic!("{workflow} has no paths"))
            .iter()
            .filter_map(serde_yaml::Value::as_str)
            .collect();
        assert_eq!(paths, CI_PATHS, "{workflow} and ci_paths.rs differ");
    }
}

/// Documents compiled in with `include_str!` or `include_bytes!`.
#[test]
fn a_document_compiled_into_code_gets_ci() {
    let lines = git(&[
        "grep",
        "-nE",
        r#"include_(str|bytes)!\( *"[^"]+\.md""#,
        "--",
        "*.rs",
    ]);
    // A long path is on the line after the macro.
    let wrapped = git(&[
        "grep",
        "-nE",
        r#"^ *"\.\./[^"]+\.md",?\)?;?$"#,
        "--",
        "*.rs",
    ]);
    assert!(lines.len() > 10, "the search found only {lines:?}");
    for line in lines.iter().chain(&wrapped) {
        let mut parts = line.splitn(3, ':');
        let (file, code) = (
            parts.next().unwrap_or_default(),
            parts.nth(1).unwrap_or_default(),
        );
        let Some(relative) = code.split('"').find(|p| p.ends_with(".md")) else {
            continue;
        };
        let doc = resolve(folder(file), relative);
        assert!(
            !get_repo_root().join(&doc).exists() || runs_ci(&doc),
            "{file} compiles in {doc}: add it to CI_PATHS and both workflows"
        );
    }
}

fn about_a_folder(doc: &str) -> bool {
    ["/README.md", "/CONTRIBUTING.md", "/AGENTS.md"]
        .iter()
        .any(|name| doc.ends_with(name))
}

/// Documents a project's checks read, named on its `# affected-by:` lines. A
/// line that names a whole project doesn't count its documents (affected.sh),
/// and one that names a folder of code doesn't mean the documents about that
/// folder: one a test does read is named by itself.
#[test]
fn a_document_named_on_an_affected_by_line_gets_ci() {
    let docs = git(&["ls-files", "*.md"]);
    let projects = git(&["ls-files", "*/mise.toml"]);
    let lines = git(&["grep", "-E", "^# *affected-by:", "--", "*/mise.toml"]);
    assert!(lines.len() > 10, "the search found only {lines:?}");
    for line in &lines {
        let Some((file, rest)) = line.split_once(':') else {
            continue;
        };
        let entry = rest
            .split_once("affected-by:")
            .map_or("", |(_, e)| e.trim());
        let watched = resolve(folder(file), entry);
        if projects.contains(&format!("{watched}/mise.toml")) {
            continue;
        }
        for doc in &docs {
            let read = *doc == watched
                || (doc.starts_with(&format!("{watched}/")) && !about_a_folder(doc))
                || (watched.contains('*') && ci_gate::policy::glob(&watched, doc));
            assert!(
                !read || runs_ci(doc),
                "{file} says its checks read {doc}: add it to CI_PATHS and both workflows"
            );
        }
    }
}
