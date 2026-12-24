//! The runway bar's data (cost/docs/health.md): the plan job makes one
//! report per product, and the deploy of a Worker that answers
//! `GET /v1/health` hands it its product's. No site ships it as a file. The
//! deploy task here is the real one, run with stand-ins for `mise` and
//! `wrangler`.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use workflow_tests::{get_repo_root, get_workflow_path};

const TASK: &str = "cloudflare-worker-assets";
const REPORT: &str = "{\n  \"product\": \"app\",\n  \"level\": \"critical\",\n  \"as_of\": \"2026-12-23T17:59:01Z\"\n}\n";
const VAR: &str =
    r#"HEALTH_REPORT:{"product":"app","level":"critical","as_of":"2026-12-23T17:59:01Z"}"#;

fn write(path: &Path, content: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap_or_else(|e| panic!("mkdir {}: {e}", parent.display()));
    }
    fs::write(path, content).unwrap_or_else(|e| panic!("write {}: {e}", path.display()));
}

fn write_exe(path: &Path, content: &str) {
    write(path, content);
    fs::set_permissions(path, fs::Permissions::from_mode(0o755))
        .unwrap_or_else(|e| panic!("chmod {}: {e}", path.display()));
}

fn deploy_script() -> String {
    let path = get_repo_root().join(format!("standards/tasks/{TASK}.toml"));
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let tasks: toml::Table = toml::from_str(&text).unwrap_or_else(|e| panic!("{TASK}: {e}"));
    tasks["deploy"]["run"]
        .as_str()
        .unwrap_or_else(|| panic!("{TASK}: deploy has no script"))
        .to_string()
}

/// A repo with one built Worker at `app/cloudflare`, whose `[vars]` are
/// `vars`, and a report for it and for another product.
fn fixture(vars: &str, label: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("health-{label}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let wrangler =
        format!("main = \"worker.mjs\"\n[assets]\ndirectory = \"dist\"\n[vars]\n{vars}\n");
    write(&root.join("app/cloudflare/wrangler.toml"), &wrangler);
    write(&root.join("target/health/app/health.json"), REPORT);
    write(&root.join("target/health/other/health.json"), "not ours");
    write(&root.join("app/cloudflare/worker.mjs"), "");
    write(&root.join("app/cloudflare/dist/index.html"), "");
    write(&root.join("risk/docs/security.txt"), "Contact: x\n");
    write(&root.join("standards/scripts/free-tiers.sh"), "");
    write_exe(&root.join("bin/mise"), "#!/bin/sh\n");
    // One line per argument, so a test sees exactly what wrangler got.
    let wrangler = format!(
        "#!/bin/sh\nprintf '%s\\n' \"$@\" > '{}'\n",
        root.join("args").display()
    );
    write_exe(&root.join("bin/wrangler"), &wrangler);
    for args in [
        vec!["init", "-q"],
        vec![
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.invalid",
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "x",
        ],
    ] {
        let status = Command::new("git")
            .args(&args)
            .current_dir(&root)
            .status()
            .unwrap_or_else(|e| panic!("git: {e}"));
        assert!(status.success(), "git {args:?}");
    }
    root
}

/// Runs the task's deploy and returns the arguments `wrangler` got.
fn deploy(root: &Path) -> Vec<String> {
    let path = format!(
        "{}:{}",
        root.join("bin").display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let out = Command::new("bash")
        .args(["-ec", &deploy_script()])
        .current_dir(root.join("app/cloudflare"))
        .env("PATH", path)
        .env_remove("CLOUDFLARE_API_TOKEN")
        .env_remove("GITHUB_RUN_ID")
        .output()
        .unwrap_or_else(|e| panic!("run deploy: {e}"));
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        !root.join("app/cloudflare/dist/health.json").exists(),
        "a file anyone could read"
    );
    let args = fs::read_to_string(root.join("args")).unwrap_or_default();
    args.lines().map(str::to_string).collect()
}

#[test]
fn a_worker_that_answers_v1_health_gets_its_products_report() {
    let root = fixture("HEALTH_REPORT = \"\"", "gets");
    let args = deploy(&root);
    assert!(args.iter().any(|a| a == VAR), "{args:?}");
    let _ = fs::remove_dir_all(root);
}

#[test]
fn without_a_report_it_deploys_and_keeps_the_empty_one() {
    let root = fixture("HEALTH_REPORT = \"\"", "none");
    fs::remove_file(root.join("target/health/app/health.json"))
        .unwrap_or_else(|e| panic!("remove the report: {e}"));
    let args = deploy(&root);
    assert!(args.iter().any(|a| a == "deploy"), "{args:?}");
    assert!(
        !args.iter().any(|a| a.contains("HEALTH_REPORT")),
        "{args:?}"
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn any_other_worker_gets_none() {
    let root = fixture("OTHER = \"\"", "other");
    let args = deploy(&root);
    assert!(
        !args.iter().any(|a| a.contains("HEALTH_REPORT")),
        "{args:?}"
    );
    let _ = fs::remove_dir_all(root);
}

fn steps(job: &str) -> Vec<serde_yaml::Value> {
    let text = fs::read_to_string(get_workflow_path("mise-projects.yml"))
        .unwrap_or_else(|e| panic!("mise-projects.yml: {e}"));
    let workflow: serde_yaml::Value =
        serde_yaml::from_str(&text).unwrap_or_else(|e| panic!("mise-projects.yml: {e}"));
    workflow["jobs"][job]["steps"]
        .as_sequence()
        .unwrap_or_else(|| panic!("no steps in {job}"))
        .clone()
}

fn find(steps: &[serde_yaml::Value], name: &str) -> usize {
    steps
        .iter()
        .position(|s| s["name"].as_str() == Some(name))
        .unwrap_or_else(|| panic!("no step {name:?}"))
}

/// Deploy runs only, once a run, with no secret, handed to the deploys by
/// name, and never a reason for a deploy to stop.
#[test]
fn a_deploy_run_makes_the_health_files_once_and_never_stops_for_them() {
    let plan = steps("plan");
    let project = steps("project");
    let make = &plan[find(&plan, "Runway bar health")];
    let keep = &plan[find(&plan, "Keep the health files for the deploys")];
    let get_at = find(&project, "Get the health files");
    let get = &project[get_at];
    for step in [make, keep, get] {
        assert_eq!(step["continue-on-error"].as_bool(), Some(true), "{step:?}");
        let cond = step["if"].as_str().unwrap_or_default();
        assert!(cond.contains("inputs.deploy"), "{cond}");
        let text = serde_yaml::to_string(step).unwrap_or_default();
        assert!(!text.contains("secrets."), "{text}");
    }
    let run = make["run"].as_str().unwrap_or_default();
    assert!(run.contains("cost money") && run.contains("cost health"));
    assert_eq!(keep["with"]["name"], get["with"]["name"]);
    assert_eq!(get["with"]["path"].as_str(), Some("target/health"));
    assert!(get_at < find(&project, "mise run deploy"));
}
