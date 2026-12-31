use std::fs;
use workflow_tests::*;

fn workflow() -> (String, serde_yaml::Value) {
    let content = fs::read_to_string(get_workflow_path("all-prune-actions-storage.yml"))
        .expect("Failed to read all-prune-actions-storage.yml");
    let parsed = serde_yaml::from_str(&content).expect("Failed to parse workflow YAML");
    (content, parsed)
}

#[test]
fn test_runs_daily_before_the_free_tier_check() {
    let (_, yaml) = workflow();
    let cron = yaml["on"]["schedule"][0]["cron"]
        .as_str()
        .expect("must run on a schedule");
    assert_eq!(cron, "30 6 * * *", "must run before the 07:00 usage check");
}

#[test]
fn test_a_manual_run_is_a_dry_run_by_default() {
    let (content, yaml) = workflow();
    let input = &yaml["on"]["workflow_dispatch"]["inputs"]["dry_run"];
    assert_eq!(input["default"], serde_yaml::Value::Bool(true));
    assert!(content.contains("DRY_RUN: ${{ inputs.dry_run == true }}"));
    assert_eq!(
        content.matches(r#"[ "$DRY_RUN" = "true" ] && {"#).count(),
        2,
        "both delete loops must skip deleting on a dry run"
    );
}

#[test]
fn test_permissions_are_actions_write_only() {
    let (_, yaml) = workflow();
    let perms = yaml["permissions"]
        .as_mapping()
        .expect("permissions must be set");
    assert_eq!(perms.len(), 1, "Only the actions permission is expected");
    assert_eq!(yaml["permissions"]["actions"], "write");
    for (_, job) in yaml["jobs"].as_mapping().expect("jobs must be a mapping") {
        assert!(
            job.get("permissions").is_none(),
            "Jobs must not widen the workflow permissions"
        );
    }
}

#[test]
fn test_deletes_only_caches_and_artifacts() {
    let (content, _) = workflow();
    let deletes: Vec<&str> = content
        .lines()
        .filter(|l| l.contains("-X DELETE"))
        .collect();
    assert_eq!(deletes.len(), 2);
    assert!(deletes[0].contains("actions/caches/$id"));
    assert!(deletes[1].contains("actions/artifacts/$id"));
    assert!(
        !content.contains("--all"),
        "Must never delete every cache in the repo"
    );
}

#[test]
fn test_compares_caches_only_within_a_ref() {
    let (content, _) = workflow();
    assert!(
        content.contains("group_by([.ref, family])"),
        "a cache is superseded only by a newer one of the same ref and family"
    );
    assert!(content.contains(r#"startswith("v0-rust-")"#));
}

#[test]
fn test_does_not_check_out_code() {
    let (content, _) = workflow();
    assert!(
        !content.contains("actions/checkout"),
        "The job needs no code, so it must not check any out"
    );
}

#[test]
fn test_values_reach_the_script_through_env() {
    let (content, _) = workflow();
    let run_start = content.find("run: |").expect("run step missing");
    assert!(
        !content[run_start..].contains("${{"),
        "Values must reach the script through env, not inline expressions"
    );
}

/// Runs the step's own script as a dry run ([`run`]).
fn dry_run(caches: &str, artifacts: &str) -> std::process::Output {
    run(caches, artifacts, true, 1000)
}

/// Runs the step's own script against a stub `gh` that lists `caches` and
/// one page of `artifacts` (id, size, created_at, name) and accepts a
/// delete only when `dry` is false. The cache budget is `budget` MB.
fn run(caches: &str, artifacts: &str, dry: bool, budget: u64) -> std::process::Output {
    use std::os::unix::fs::PermissionsExt;
    let (_, yaml) = workflow();
    let script = yaml["jobs"]["prune"]["steps"][0]["run"]
        .as_str()
        .expect("the prune step must have a script");
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("the clock is past 1970")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("prune-{}-{nanos}", std::process::id()));
    fs::create_dir_all(&dir).expect("Failed to make a temp folder");
    fs::write(dir.join("caches.in"), caches).expect("Failed to write caches");
    fs::write(dir.join("artifacts.in"), artifacts).expect("Failed to write artifacts");
    let gh = dir.join("gh");
    let delete = if dry { 9 } else { 0 };
    fs::write(
        &gh,
        format!("#!/bin/bash\ncase \"$*\" in\n  'cache list'*) cat caches.in ;;\n  *'&page=1 '*) cat artifacts.in ;;\n  *DELETE*) exit {delete} ;;\nesac\n"),
    )
    .expect("Failed to write the stub gh");
    fs::set_permissions(&gh, fs::Permissions::from_mode(0o755)).expect("Failed to chmod");
    let path = format!(
        "{}:{}",
        dir.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let out = std::process::Command::new("bash")
        .args(["-e", "-c", script])
        .current_dir(&dir)
        .env("PATH", path)
        .env("GH_REPO", "o/r")
        .env("DRY_RUN", dry.to_string())
        .env("CACHE_BUDGET", (budget * 1_048_576).to_string())
        .env("ARTIFACT_BUDGET", "100")
        .env("CACHE_IDLE_DAYS", "3")
        .env("SMOKE_KEEP_DAYS", "1")
        .env("GITHUB_STEP_SUMMARY", dir.join("summary.md"))
        .output()
        .expect("Failed to run the script");
    fs::remove_dir_all(&dir).expect("Failed to remove the temp folder");
    out
}

/// On 2026-12-22 the run stopped before deleting anything, because the last
/// artifact of a page was a smoke report too new to delete.
#[test]
fn test_a_page_ending_on_a_fresh_smoke_report_still_prunes() {
    let out = dry_run(
        "[]",
        "1\t10\t2020-01-01T00:00:00Z\tsmoke-old\n2\t10\t2099-01-01T00:00:00Z\tsmoke-fresh\n",
    );
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{text}");
    let deleted: Vec<&str> = text
        .lines()
        .filter(|l| l.starts_with("artifact "))
        .collect();
    assert_eq!(deleted, ["artifact 1 (10 bytes): smoke-old"], "{text}");
}

#[test]
fn test_keeps_only_the_newest_release_cache_of_a_project() {
    let cache = |id: u32, project: &str, sha: char, created: &str| {
        let sha = sha.to_string().repeat(40);
        format!(
            r#"{{"id":{id},"key":"release-{project}-{sha}","ref":"refs/heads/main","createdAt":"{created}","lastAccessedAt":"2099-01-01T00:00:00Z","sizeInBytes":5}}"#
        )
    };
    let caches = format!(
        "[{},{},{}]",
        cache(1, "bear_down-cloudflare", 'a', "2098-01-01T00:00:00Z"),
        cache(2, "bear_down-cloudflare", 'b', "2098-01-02T00:00:00Z"),
        cache(3, "cookbook-cloudflare", 'c', "2098-01-01T00:00:00Z"),
    );
    let out = dry_run(&caches, "");
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{text}");
    let listed: Vec<&str> = text.lines().filter(|l| l.starts_with("cache ")).collect();
    assert_eq!(listed.len(), 1, "{text}");
    assert!(listed[0].starts_with("cache 1 (superseded"), "{text}");
}

#[test]
fn test_names_the_biggest_caches_left() {
    let cache = |id: u32, key: &str, last: &str| {
        format!(
            r#"{{"id":{id},"key":"{key}","ref":"refs/heads/main","createdAt":"2098-01-01T00:00:00Z","lastAccessedAt":"{last}","sizeInBytes":2097152}}"#
        )
    };
    let fresh = "2099-01-01T00:00:00Z";
    let caches = format!(
        "[{},{},{}]",
        cache(1, "mise-linux-1a2b3c4d5e6f", fresh),
        cache(2, "mise-linux-99887766aabb", fresh),
        cache(3, "idle-1a2b3c4d5e6f", "2020-01-01T00:00:00Z"),
    );
    let out = dry_run(&caches, "");
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{text}");
    assert!(
        text.contains("| `mise-linux` | `refs/heads/main` | 2 | 4 |"),
        "{text}"
    );
    assert!(!text.contains("| `idle` |"), "deleted, so not left: {text}");
}

/// A cache of `mb` MB that was last restored on 2099-01-`day`.
fn sized(id: u32, mb: u64, day: u32) -> String {
    format!(
        r#"{{"id":{id},"key":"v0-rust-p{id}-Linux-x64-aaaaaaaa-bbbbbbbb","ref":"refs/heads/main","createdAt":"2098-01-01T00:00:00Z","lastAccessedAt":"2099-01-{day:02}T00:00:00Z","sizeInBytes":{}}}"#,
        mb * 1_048_576
    )
}

#[test]
fn test_over_budget_drops_the_caches_restored_longest_ago() {
    // 110 MB against a budget of 100: down to 80 or less, oldest use first.
    let caches = format!(
        "[{},{},{}]",
        sized(1, 50, 3),
        sized(2, 20, 1),
        sized(3, 40, 2)
    );
    let out = run(&caches, "", false, 100);
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{text}");
    let listed: Vec<&str> = text.lines().filter(|l| l.starts_with("cache ")).collect();
    assert_eq!(listed.len(), 2, "{text}");
    assert!(listed[0].starts_with("cache 2 (over budget"), "{text}");
    assert!(listed[1].starts_with("cache 3 (over budget"), "{text}");
    assert!(
        text.contains("Caches left: 50 MB of a 100 MB budget"),
        "{text}"
    );
}

#[test]
fn test_inside_the_target_nothing_in_use_is_dropped() {
    let caches = format!("[{},{}]", sized(1, 50, 3), sized(2, 30, 1));
    let out = run(&caches, "", false, 100);
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{text}");
    assert!(!text.contains("over budget"), "{text}");
}

/// pane's Actions storage light is this workflow's result.
#[test]
fn test_fails_when_storage_is_still_over_budget() {
    let artifacts = "1\t101\t2099-01-01T00:00:00Z\treview-decks\n";
    let out = run("[]", artifacts, false, 100);
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(!out.status.success(), "{text}");
    assert!(
        text.trim_end()
            .lines()
            .last()
            .is_some_and(|l| l.starts_with("::error::")),
        "{text}"
    );
    assert!(
        run("[]", artifacts, true, 100).status.success(),
        "a dry run only reports"
    );
}

#[test]
fn test_budgets_are_the_ones_in_limits_toml() {
    let (_, yaml) = workflow();
    let env = &yaml["jobs"]["prune"]["steps"][0]["env"];
    let limits = fs::read_to_string(get_repo_root().join("standards/radar/limits.toml"))
        .expect("Failed to read limits.toml");
    let limits: toml::Value = toml::from_str(&limits).expect("Failed to parse limits.toml");
    for (name, key) in [
        ("CACHE_BUDGET", "github_cache_bytes"),
        ("ARTIFACT_BUDGET", "github_artifact_bytes"),
    ] {
        let budget = limits["limit"]
            .as_array()
            .and_then(|all| all.iter().find(|l| l["key"].as_str() == Some(key)))
            .and_then(|l| l["budget"].as_integer())
            .map(|b| b.to_string());
        assert_eq!(env[name].as_str(), budget.as_deref(), "{name}");
    }
}

#[test]
fn test_names_the_biggest_artifacts_left() {
    let day = "2099-01-01T00:00:00Z";
    let artifacts = format!(
        "1\t2097152\t{day}\tapp-android\n2\t1048576\t{day}\tapp-android\n3\t9\t2020-01-01T00:00:00Z\tsmoke-old\n"
    );
    let out = dry_run("[]", &artifacts);
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{text}");
    assert!(text.contains("| `app-android` | 2 | 3 |"), "{text}");
    assert!(
        !text.contains("| `smoke-old` |"),
        "deleted, so not left: {text}"
    );
}
