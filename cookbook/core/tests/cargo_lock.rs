//! Guards the committed `Cargo.lock`, locked build/release tasks, and the
//! pinned `dioxus-cli` version in `web/mise.toml`.

use std::path::Path;

fn read_workspace_file(rel: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(rel);
    std::fs::read_to_string(&path).unwrap_or_else(|err| panic!("read {}: {err}", path.display()))
}

fn locked_package_version(lockfile: &str, package_name: &str) -> Option<String> {
    let mut in_target = false;
    for line in lockfile.lines().map(str::trim) {
        if line == "[[package]]" {
            in_target = false;
            continue;
        }
        if let Some(name) = line.strip_prefix("name = \"") {
            in_target = name.strip_suffix('"') == Some(package_name);
            continue;
        }
        if in_target && let Some(version) = line.strip_prefix("version = \"") {
            return version.strip_suffix('"').map(str::to_string);
        }
    }
    None
}

/// What the task runs: its one command, or its list, a command to a line.
fn task_run_line(mise_toml: &str, task: &str) -> Option<String> {
    let header = format!("[tasks.{task}]");
    let mut lines = mise_toml
        .lines()
        .map(str::trim)
        .skip_while(|line| *line != header)
        .skip(1)
        .take_while(|line| !line.starts_with('['));
    let run = lines.by_ref().find_map(|line| {
        let (key, value) = line.split_once('=')?;
        (key.trim() == "run").then(|| value.trim().to_string())
    })?;
    if run != "[" {
        return Some(run);
    }
    let commands: Vec<&str> = lines.take_while(|line| *line != "]").collect();
    Some(commands.join("\n"))
}

fn pinned_tool_version(mise_toml: &str, tool: &str) -> Option<String> {
    mise_toml
        .lines()
        .map(str::trim)
        .skip_while(|line| *line != "[tools]")
        .skip(1)
        .take_while(|line| !line.starts_with('['))
        .find_map(|line| {
            let without_comment = line.split('#').next().unwrap_or(line).trim();
            let (key, value) = without_comment.split_once('=')?;
            (key.trim().trim_matches('"') == tool)
                .then(|| value.trim().trim_matches('"').to_string())
        })
}

#[test]
fn test_cargo_lock_exists_and_is_not_gitignored() {
    let lock = read_workspace_file("Cargo.lock");
    assert!(
        locked_package_version(&lock, "dioxus").is_some(),
        "cookbook/Cargo.lock should lock the dioxus crate"
    );

    let gitignore = read_workspace_file(".gitignore");
    assert!(
        !gitignore
            .lines()
            .map(str::trim)
            .any(|line| line == "Cargo.lock" || line == "/Cargo.lock"),
        "cookbook/.gitignore must not ignore Cargo.lock"
    );
}

#[test]
fn test_web_dioxus_cli_matches_cargo_lock() {
    let lock = read_workspace_file("Cargo.lock");
    let locked_dioxus = locked_package_version(&lock, "dioxus")
        .unwrap_or_else(|| panic!("dioxus entry missing from cookbook/Cargo.lock"));

    let web_mise = read_workspace_file("web/mise.toml");
    let pinned_cli = pinned_tool_version(&web_mise, "cargo:dioxus-cli")
        .unwrap_or_else(|| panic!("cargo:dioxus-cli missing from cookbook/web/mise.toml"));

    assert_eq!(
        pinned_cli, locked_dioxus,
        "cookbook/web/mise.toml cargo:dioxus-cli must match dioxus in cookbook/Cargo.lock"
    );
}

#[test]
fn test_build_and_release_tasks_use_locked() {
    let root_mise = read_workspace_file("mise.toml");
    for task in ["build", "release"] {
        let run = task_run_line(&root_mise, task)
            .unwrap_or_else(|| panic!("cookbook/mise.toml should define [tasks.{task}]"));
        assert!(
            run.contains("--locked"),
            "cookbook/mise.toml [tasks.{task}] should pass --locked, got {run}"
        );
    }

    let web_mise = read_workspace_file("web/mise.toml");
    for task in ["build", "release"] {
        let run = task_run_line(&web_mise, task)
            .unwrap_or_else(|| panic!("cookbook/web/mise.toml should define [tasks.{task}]"));
        // One command, or a list with one on each line.
        let builds = run
            .lines()
            .filter(|line| line.contains("cargo ") || line.contains("dx "));
        let mut any = false;
        for command in builds {
            any = true;
            assert!(
                command.contains("--locked"),
                "cookbook/web/mise.toml [tasks.{task}] should pass --locked, got {command}"
            );
        }
        assert!(
            any,
            "cookbook/web/mise.toml [tasks.{task}] builds nothing: {run}"
        );
    }

    let cf_mise = read_workspace_file("cloudflare/mise.toml");
    let cf_build = task_run_line(&cf_mise, "build")
        .unwrap_or_else(|| panic!("cookbook/cloudflare/mise.toml should define [tasks.build]"));
    assert!(
        cf_build.contains("--locked"),
        "cookbook/cloudflare/mise.toml [tasks.build] should pass --locked, got {cf_build}"
    );
}
