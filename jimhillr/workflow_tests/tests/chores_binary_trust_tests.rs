//! No workflow can write main with `chores`: the Gate Land job and
//! `chores land` are gone, since the merger Worker lands every change with
//! its own code (forge decision 0007). Every job that runs a prebuilt CLI
//! gets it from the prebuilt-clis action, which runs one only when
//! tools-clis.yml recorded its sha256 on main (forge decision 0006
//! amendment, adversarial review AR-01). A `.sha256` beside the binary in
//! the same release proves nothing: whoever can replace one can replace
//! both. What the action refuses is in prebuilt_clis_tests.rs.

use std::fs;
use workflow_tests::*;

fn read(name: &str) -> String {
    let path = get_workflow_path(name);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("reading {}: {e}", path.display()))
}

fn parse(name: &str) -> serde_yaml::Value {
    serde_yaml::from_str(&read(name)).unwrap_or_else(|e| panic!("parsing {name}: {e}"))
}

#[test]
fn test_no_workflow_lands_with_chores() {
    assert!(
        !get_workflow_path("gate-land.yml").exists(),
        "the gate lands in the merger Worker; a CI job holding main's keys is attack surface"
    );
    let dir = get_workflow_path("tools-clis.yml")
        .parent()
        .map(std::path::Path::to_path_buf)
        .unwrap_or_else(|| panic!("no workflows directory"));
    for entry in fs::read_dir(&dir).unwrap_or_else(|e| panic!("{e}")) {
        let path = entry.unwrap_or_else(|e| panic!("{e}")).path();
        let text = fs::read_to_string(&path).unwrap_or_default();
        assert!(
            !text.contains("environment: gate"),
            "{} uses the gate environment, which holds a key to main",
            path.display()
        );
    }
}

/// Every workflow and action file, with its text.
fn ci_files() -> Vec<(String, String)> {
    let github = get_repo_root().join(".github");
    let mut files = Vec::new();
    let mut folders = vec![github.join("workflows"), github.join("actions")];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(&folder).unwrap_or_else(|e| panic!("{e}")) {
            let path = entry.unwrap_or_else(|e| panic!("{e}")).path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|x| x == "yml") {
                let text = fs::read_to_string(&path).unwrap_or_default();
                files.push((path.display().to_string(), text));
            }
        }
    }
    files
}

/// GitHub Free gives attestations to public repositories only, and this one
/// is going private (forge decision 0009).
#[test]
fn test_nothing_needs_github_attestations() {
    for (name, text) in ci_files() {
        for word in ["gh attestation", "attest-build-provenance", "attestations:"] {
            assert!(!text.contains(word), "{name} uses {word}");
        }
    }
}

#[test]
fn test_only_the_action_downloads_a_cli() {
    for (name, text) in ci_files() {
        assert!(
            !text.contains("release download") || name.ends_with("prebuilt-clis/action.yml"),
            "{name} downloads a release without the prebuilt-clis action's check"
        );
    }
    for name in ["all-licenses.yml", "all-free-tier-usage.yml"] {
        let text = read(name);
        assert!(
            text.contains("uses: ./.github/actions/prebuilt-clis"),
            "{name}"
        );
        assert!(
            text.contains("if: steps.tools.outputs.missing != ''"),
            "{name} has to say what happens when the check refuses"
        );
    }
}

#[test]
fn test_tools_clis_records_every_build_on_main_only() {
    let yaml = parse("tools-clis.yml");
    let job = &yaml["jobs"]["build"];
    assert_eq!(job["if"].as_str(), Some("github.ref == 'refs/heads/main'"));
    let steps = job["steps"].as_sequence().cloned().unwrap_or_default();
    let at = |name: &str| steps.iter().position(|s| s["name"].as_str() == Some(name));
    let (record, publish) = (at("Record the sha256"), at("Publish"));
    assert!(
        matches!((record, publish), (Some(r), Some(p)) if r < p),
        "record before publishing, so no release goes out without its record"
    );
    let record = &steps[record.unwrap_or_default()];
    assert_eq!(
        record["if"].as_str(),
        Some("steps.tree.outputs.have != '1'")
    );
    assert_eq!(
        record["with"]["name"].as_str(),
        Some("${{ steps.tree.outputs.tag }}"),
        "the record names the version, so an older build can't stand in"
    );
    assert_eq!(record["with"]["path"].as_str(), Some("out/sha256"));
}

/// Pull request CI runs the chores, risk and cost CLIs prebuilt
/// (forge/issues/ci-minutes-prebuilt-clis.md), each only once the action
/// finds main's record of it.
#[test]
fn test_pull_request_ci_runs_prebuilt_clis() {
    let text = read("pull-request-ci.yml");
    for compile in [
        "-p risk_cli --",
        "-p cost_cli --",
        "--manifest-path chores/Cargo.toml --",
    ] {
        assert!(
            !text.contains(compile),
            "pull-request-ci.yml compiles a CLI on every push ({compile}); fetch its release"
        );
    }
    assert!(text.contains("uses: ./.github/actions/prebuilt-clis"));
}

fn prebuilt_action() -> String {
    let path = get_repo_root().join(".github/actions/prebuilt-clis/action.yml");
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("reading {}: {e}", path.display()))
}

/// The audit runs prebuilt CLIs on pull requests only: main's runs build
/// from source, since some of their jobs hold deploy keys (forge decision
/// 0006 amendment).
#[test]
fn test_the_audit_uses_prebuilt_clis_on_pull_requests_only() {
    let yaml = parse("mise-projects.yml");
    let jobs = yaml["jobs"]
        .as_mapping()
        .unwrap_or_else(|| panic!("mise-projects.yml has no jobs"));
    let mut fetches = 0;
    for (job, body) in jobs {
        for step in body["steps"].as_sequence().into_iter().flatten() {
            if step["uses"].as_str() == Some("./.github/actions/prebuilt-clis") {
                assert_eq!(job.as_str(), Some("plan"), "only the plan job fetches CLIs");
                assert_eq!(
                    step["if"].as_str(),
                    Some("github.event_name == 'pull_request'")
                );
                fetches += 1;
            }
        }
    }
    assert_eq!(fetches, 1);
    let text = read("mise-projects.yml");
    assert!(text.contains("JIMHILLR_TOOLS_DIR: ${{ steps.tools.outputs.dir }}"));
    let audit =
        fs::read_to_string(get_repo_root().join("standards/scripts/audit.sh")).unwrap_or_default();
    assert!(audit.contains("JIMHILLR_TOOLS_DIR"));
}

/// tools-clis.yml publishes every CLI in tools.lock, for each change to one
/// of its paths, under the key the action asks for.
#[test]
fn test_tools_clis_builds_every_locked_cli_when_it_changes() {
    let lock = fs::read_to_string(get_repo_root().join("forge/ci/tools.lock")).unwrap_or_default();
    let yaml = parse("tools-clis.yml");
    let strings = |v: &serde_yaml::Value| -> Vec<String> {
        v.as_sequence()
            .into_iter()
            .flatten()
            .filter_map(|s| s.as_str().map(str::to_string))
            .collect()
    };
    let built = strings(&yaml["jobs"]["build"]["strategy"]["matrix"]["tool"]);
    let triggers = strings(&yaml["on"]["push"]["paths"]);
    for line in lock.lines() {
        if let Some(name) = line.strip_prefix("name = ") {
            assert!(
                built.contains(&name.replace('"', "")),
                "{name} is not built"
            );
        }
        let Some(paths) = line.strip_prefix("paths = [") else {
            continue;
        };
        for path in paths.trim_end_matches(']').split(", ") {
            let path = path.replace('"', "");
            assert!(
                triggers.iter().any(|t| {
                    *t == path
                        || t.strip_suffix("/**")
                            .is_some_and(|d| path == d || path.starts_with(&format!("{d}/")))
                }),
                "a change to {path} starts no build"
            );
        }
    }
    let key = |text: &str| -> Vec<String> {
        text.lines()
            .map(str::trim)
            .skip_while(|l| *l != "tool_key() {")
            .take_while(|l| *l != "}")
            .map(str::to_string)
            .collect()
    };
    assert!(!key(&prebuilt_action()).is_empty());
    assert_eq!(key(&prebuilt_action()), key(&read("tools-clis.yml")));
}
