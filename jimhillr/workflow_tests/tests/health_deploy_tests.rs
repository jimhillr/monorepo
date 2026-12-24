//! Every deploy ships the runway bar's data (cost/docs/health.md): the plan
//! job makes one `health.json` per product and the shared deploy tasks copy
//! the product's into its site. The deploy tasks here are the real ones, run
//! with stand-ins for `mise` and `wrangler`.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use workflow_tests::{get_repo_root, get_workflow_path};

const HEALTH: &str = r#"{"product":"app","level":"critical","as_of":"2026-12-23T17:59:01Z"}"#;

/// Each shared task file that deploys a site, with the wrangler.toml line
/// that names the site's folder.
const SITE_TASKS: [(&str, &str); 3] = [
    ("cloudflare-pages", "pages_build_output_dir = \"dist\"\n"),
    ("bevy-game", "pages_build_output_dir = \"dist\"\n"),
    (
        "cloudflare-worker-assets",
        "main = \"worker.mjs\"\n[assets]\ndirectory = \"dist\"\n",
    ),
];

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

fn deploy_script(task: &str) -> String {
    let path = get_repo_root().join(format!("standards/tasks/{task}.toml"));
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let tasks: toml::Table = toml::from_str(&text).unwrap_or_else(|e| panic!("{task}: {e}"));
    tasks["deploy"]["run"]
        .as_str()
        .unwrap_or_else(|| panic!("{task}: deploy has no script"))
        .to_string()
}

/// A repo with one site at `app/cloudflare`, built, with a health file left
/// over from an earlier build of it.
fn fixture(task: &str, wrangler: &str, label: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("health-{task}-{label}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    write(&root.join("app/cloudflare/wrangler.toml"), wrangler);
    write(&root.join("app/cloudflare/worker.mjs"), "");
    write(&root.join("app/cloudflare/dist/health.json"), "old");
    write(&root.join("risk/docs/security.txt"), "Contact: x\n");
    write(&root.join("standards/scripts/free-tiers.sh"), "");
    for tool in ["mise", "wrangler"] {
        write_exe(&root.join("bin").join(tool), "#!/bin/sh\n");
    }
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

/// Runs the task's deploy and returns the site's folder and version.json.
fn deploy(task: &str, root: &Path) -> (PathBuf, serde_yaml::Value) {
    let path = format!(
        "{}:{}",
        root.join("bin").display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let out = Command::new("bash")
        .args(["-ec", &deploy_script(task)])
        .current_dir(root.join("app/cloudflare"))
        .env("PATH", path)
        .env_remove("CLOUDFLARE_API_TOKEN")
        .env_remove("GITHUB_RUN_ID")
        .output()
        .unwrap_or_else(|e| panic!("run deploy: {e}"));
    assert!(
        out.status.success(),
        "{task}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let site = root.join("app/cloudflare/dist");
    let text = fs::read_to_string(site.join("version.json"))
        .unwrap_or_else(|e| panic!("{task}: version.json: {e}"));
    let version = serde_yaml::from_str(&text).unwrap_or_else(|e| panic!("{task}: {text}: {e}"));
    (site, version)
}

#[test]
fn a_site_ships_its_products_health_and_says_how_old_it_is() {
    for (task, wrangler) in SITE_TASKS {
        let root = fixture(task, wrangler, "ships");
        write(&root.join("target/health/app/health.json"), HEALTH);
        write(&root.join("target/health/other/health.json"), "not ours");
        let (site, version) = deploy(task, &root);
        let shipped = fs::read_to_string(site.join("health.json")).unwrap_or_default();
        assert_eq!(shipped, HEALTH, "{task}");
        assert_eq!(
            version["health_as_of"].as_str(),
            Some("2026-12-23T17:59:01Z"),
            "{task}"
        );
        assert_eq!(version["project"].as_str(), Some("app/cloudflare"));
        let _ = fs::remove_dir_all(root);
    }
}

#[test]
fn without_a_health_file_the_site_deploys_and_ships_none() {
    for (task, wrangler) in SITE_TASKS {
        let root = fixture(task, wrangler, "none");
        let (site, version) = deploy(task, &root);
        assert!(!site.join("health.json").exists(), "{task}: an old one");
        assert_eq!(version["health_as_of"].as_str(), Some(""), "{task}");
        let _ = fs::remove_dir_all(root);
    }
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
