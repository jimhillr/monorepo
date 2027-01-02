//! A project with a `DEPLOY_BUNDLE` is built once for each deploy, in a job
//! that holds no secret (the `bundle` job of mise-projects.yml), and Push
//! Main hands the same bytes to the deploy service (its `hand-over` job).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use workflow_tests::*;

fn job(workflow: &str, name: &str) -> serde_yaml::Value {
    let content = fs::read_to_string(get_workflow_path(workflow)).expect("read the workflow");
    let yaml: serde_yaml::Value = serde_yaml::from_str(&content).expect("parse the workflow");
    let job = yaml["jobs"][name].clone();
    assert!(!job.is_null(), "{workflow} has no {name} job");
    job
}

fn step(job: &serde_yaml::Value, name: &str) -> serde_yaml::Value {
    job["steps"]
        .as_sequence()
        .expect("the job has steps")
        .iter()
        .find(|s| s["name"].as_str() == Some(name))
        .unwrap_or_else(|| panic!("no step {name:?}"))
        .clone()
}

fn text(value: &serde_yaml::Value) -> String {
    serde_yaml::to_string(value).expect("write YAML")
}

fn bash(script: &str, dir: &Path, env: &[(&str, &str)]) -> Output {
    Command::new("bash")
        .args(["-eo", "pipefail", "-c", script])
        .current_dir(dir)
        .envs(env.iter().copied())
        .output()
        .expect("run bash")
}

#[test]
fn the_job_that_builds_a_bundle_holds_nothing() {
    let bundle = job("mise-projects.yml", "bundle");
    assert_eq!(text(&bundle["permissions"]).trim(), "contents: read");
    assert!(bundle["environment"].is_null());
    assert!(!text(&bundle).contains("secrets."), "it reads a secret");
    assert_eq!(
        step(&bundle, "mise run release")["run"].as_str(),
        Some("mise run release")
    );
    assert_eq!(
        step(&bundle, "Keep the bundle")["with"]["retention-days"].as_u64(),
        Some(1)
    );
}

#[test]
fn a_bundled_project_is_not_built_again_where_the_token_is() {
    let project = job("mise-projects.yml", "project");
    let bundled = "contains(fromJSON(needs.plan.outputs.bundled), matrix.project)";
    let when = |name: &str| text(&step(&project, name)["if"]);
    assert!(when("mise run release").contains(&format!("!{bundled}")));
    for name in ["Get the bundle", "Unpack the bundle"] {
        assert!(when(name).contains(&format!("&& {bundled}")), "{name}");
    }
}

#[test]
fn the_job_with_an_identity_token_runs_no_project_code() {
    let hand_over = job("push-main.yml", "hand-over");
    assert_eq!(text(&hand_over["permissions"]).trim(), "id-token: write");
    assert!(hand_over["environment"].is_null());
    let all = text(&hand_over);
    for never in ["checkout", "mise ", "cargo ", "secrets.", "tar "] {
        assert!(!all.contains(never), "it has {never:?}");
    }
    let when = hand_over["if"].as_str().unwrap_or_default();
    for part in [
        "github.event_name == 'push'",
        "github.ref == 'refs/heads/main'",
        "needs.ci-cd.result == 'success'",
    ] {
        assert!(when.contains(part), "{when} lacks {part}");
    }
}

#[test]
fn only_a_project_that_names_its_bundle_gets_one() {
    let find = step(
        &job("mise-projects.yml", "plan"),
        "Find the bundles to build",
    );
    let output = Path::new(env!("CARGO_TARGET_TMPDIR")).join("find-bundles");
    fs::write(&output, "").expect("write the output file");
    let env = [
        ("PROJECTS", r#"["operate/events","telemetry"]"#),
        ("GITHUB_OUTPUT", output.to_str().expect("a UTF-8 path")),
    ];
    let out = bash(
        find["run"].as_str().expect("a script"),
        &get_repo_root(),
        &env,
    );
    assert!(out.status.success(), "{out:?}");
    let set = fs::read_to_string(&output).expect("read the output file");
    assert_eq!(
        set.lines().collect::<Vec<_>>(),
        [
            r#"bundles={"operate/events":"operate-events"}"#,
            r#"bundled=["operate/events"]"#
        ]
    );
}

/// A repo with one project, whose bundle is packed as the job packs it.
fn packed(name: &str) -> (PathBuf, PathBuf) {
    let temp = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&temp);
    let repo = temp.join("repo");
    fs::create_dir_all(repo.join("app")).expect("make the project");
    let setup = r#"
        printf '[env]\nDEPLOY_BUNDLE = "wrangler.toml build"\n' > app/mise.toml
        echo 'name = "app"' > app/wrangler.toml
        echo build > .gitignore
        git init -q . && git add -A
        git -c user.name=t -c user.email=t@example.com -c commit.gpgsign=false commit -qm one
        mkdir -p app/build/worker && echo code > app/build/worker/shim.mjs
    "#;
    let out = bash(setup, &repo, &[]);
    assert!(out.status.success(), "{out:?}");
    pack(&temp, &repo);
    (temp, repo)
}

fn pack(temp: &Path, repo: &Path) {
    let pack = step(&job("mise-projects.yml", "bundle"), "Pack the bundle");
    let env = [
        ("PROJECT", "app"),
        ("RUNNER_TEMP", temp.to_str().expect("a UTF-8 path")),
        ("GITHUB_OUTPUT", "/dev/null"),
        ("GITHUB_STEP_SUMMARY", "/dev/null"),
    ];
    let script = pack["run"].as_str().expect("a script");
    let out = bash(script, &repo.join("app"), &env);
    assert!(out.status.success(), "{out:?}");
}

fn unpack(temp: &Path, repo: &Path) -> Output {
    let unpack = step(&job("mise-projects.yml", "project"), "Unpack the bundle");
    let env = [
        ("PROJECT", "app"),
        ("RUNNER_TEMP", temp.to_str().expect("a UTF-8 path")),
    ];
    let script = unpack["run"].as_str().expect("a script");
    bash(script, &repo.join("app"), &env)
}

#[test]
fn the_deploy_gets_the_files_the_bundle_job_built() {
    let (temp, repo) = packed("bundle-round-trip");
    let first = fs::read(temp.join("bundle/bundle.tar.gz")).expect("read the bundle");
    pack(&temp, &repo);
    let again = fs::read(temp.join("bundle/bundle.tar.gz")).expect("read the bundle");
    assert!(first == again, "the same files pack to the same bytes");

    fs::remove_dir_all(repo.join("app/build")).expect("forget the build");
    let out = unpack(&temp, &repo);
    assert!(out.status.success(), "{out:?}");
    let shim = fs::read_to_string(repo.join("app/build/worker/shim.mjs"));
    assert_eq!(shim.expect("read the shim"), "code\n");
}

#[test]
fn a_bundle_that_is_not_what_was_built_never_deploys() {
    let (temp, repo) = packed("bundle-damaged");
    let bundle = temp.join("bundle/bundle.tar.gz");
    let mut bytes = fs::read(&bundle).expect("read the bundle");
    let last = bytes.len() - 1;
    bytes[last] ^= 1;
    fs::write(&bundle, bytes).expect("damage the bundle");
    assert!(!unpack(&temp, &repo).status.success(), "a damaged bundle");

    // Another commit's.
    let (temp, repo) = packed("bundle-other-commit");
    let next = "git -c user.name=t -c user.email=t@example.com -c commit.gpgsign=false commit -q --allow-empty -m two";
    assert!(bash(next, &repo, &[]).status.success());
    assert!(!unpack(&temp, &repo).status.success(), "another commit's");
}

#[test]
fn a_bundle_cannot_change_a_file_of_the_commit() {
    let (temp, repo) = packed("bundle-changes-a-file");
    fs::write(repo.join("app/wrangler.toml"), "name = \"other\"\n").expect("change it");
    pack(&temp, &repo);
    assert!(bash("git checkout -q -- .", &repo, &[]).status.success());
    let out = unpack(&temp, &repo);
    let said = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(
        !out.status.success() && said.contains("changes files"),
        "{said}"
    );
}

#[test]
fn every_bundle_names_the_worker_its_deploy_uploads() {
    let root = get_repo_root();
    let mise = fs::read_to_string(root.join("operate/events/mise.toml")).expect("read it");
    assert!(mise.contains("\nDEPLOY_BUNDLE = \"wrangler.toml build\"\n"));
    let wrangler = fs::read_to_string(root.join("operate/events/wrangler.toml")).expect("read it");
    assert!(
        wrangler.contains("main = \"build/"),
        "its main is in build/"
    );
}
