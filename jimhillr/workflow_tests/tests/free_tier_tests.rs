//! Tests for standards/scripts/free-tiers.sh and the All Free Tier Usage
//! workflow. Cloudflare and wrangler are replaced by stub scripts on PATH, so
//! nothing here talks to a real service.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};
use workflow_tests::*;

static NEXT: AtomicUsize = AtomicUsize::new(0);

fn script() -> PathBuf {
    get_repo_root().join("standards/scripts/free-tiers.sh")
}

fn temp_dir(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "free-tiers-{}-{}-{}",
        label,
        std::process::id(),
        NEXT.fetch_add(1, Ordering::SeqCst)
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn write(path: &Path, content: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create parent dir");
    }
    fs::write(path, content).expect("write file");
}

fn write_exe(path: &Path, content: &str) {
    write(path, content);
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("chmod");
}

fn git(dir: &Path, args: &[&str]) {
    let status = Command::new("git")
        .args(args)
        .current_dir(dir)
        .status()
        .expect("run git");
    assert!(status.success(), "git {:?} failed", args);
}

/// A throwaway git repo holding the given files, for `check`.
fn fixture_repo(files: &[(&str, &str)]) -> PathBuf {
    let dir = temp_dir("repo");
    for (path, content) in files {
        write(&dir.join(path), content);
    }
    git(&dir, &["init", "-q"]);
    git(&dir, &["add", "-A"]);
    dir
}

fn run_check(root: &Path) -> Output {
    Command::new("bash")
        .arg(script())
        .arg("check")
        .env("FREE_TIERS_ROOT", root)
        .output()
        .expect("run free-tiers.sh")
}

fn stdout(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

const OK_WORKFLOW: &str = "jobs:\n  a:\n    runs-on: ubuntu-24.04  # comment\n  b:\n    runs-on: ubuntu-latest\n  c:\n    runs-on: ${{ matrix.os }}\n";

#[test]
fn test_check_passes_on_the_repo() {
    let out = Command::new("bash")
        .arg(script())
        .arg("check")
        .current_dir(get_repo_root())
        .output()
        .expect("run free-tiers.sh");
    assert!(out.status.success(), "{}", stdout(&out));
}

#[test]
fn test_check_passes_on_a_clean_fixture() {
    let repo = fixture_repo(&[
        (".github/workflows/ci.yml", OK_WORKFLOW),
        (
            "site/wrangler.toml",
            "name = \"jimhillr-site\"\npages_build_output_dir = \"dist\"\n",
        ),
    ]);
    let out = run_check(&repo);
    assert!(out.status.success(), "{}", stdout(&out));
}

#[test]
fn test_check_rejects_larger_runners() {
    for label in ["macos-15-xlarge", "ubuntu-24.04-16core", "big-runner"] {
        let repo = fixture_repo(&[(
            ".github/workflows/ci.yml",
            &format!("jobs:\n  a:\n    runs-on: {label}\n"),
        )]);
        let out = run_check(&repo);
        assert!(!out.status.success(), "{label} should be rejected");
        assert!(stdout(&out).contains("FT-001"), "{}", stdout(&out));
    }
}

#[test]
fn test_check_rejects_rapidapi_in_workflows() {
    let repo = fixture_repo(&[(
        ".github/workflows/homer.yml",
        "jobs:\n  a:\n    runs-on: ubuntu-latest\n    env:\n      RAPIDAPI_KEY: ${{ secrets.RAPIDAPI_KEY }}\n",
    )]);
    let out = run_check(&repo);
    assert!(!out.status.success());
    assert!(stdout(&out).contains("FT-002"), "{}", stdout(&out));
}

#[test]
fn test_check_rejects_too_many_projects_and_crons() {
    let mut files: Vec<(String, String)> = (0..4)
        .map(|i| {
            (
                format!("w{i}/wrangler.toml"),
                format!("name = \"w{i}\"\n[triggers]\ncrons = [\"0 {i} * * *\"]\n"),
            )
        })
        .collect();
    files.push((".github/workflows/ci.yml".into(), OK_WORKFLOW.into()));
    let refs: Vec<(&str, &str)> = files
        .iter()
        .map(|(a, b)| (a.as_str(), b.as_str()))
        .collect();
    let repo = fixture_repo(&refs);

    let out = Command::new("bash")
        .arg(script())
        .arg("check")
        .env("FREE_TIERS_ROOT", &repo)
        .env("FREE_TIERS_CRON_TRIGGERS_BUDGET", "3")
        .output()
        .expect("run free-tiers.sh");
    assert!(!out.status.success());
    assert!(stdout(&out).contains("FT-004"), "{}", stdout(&out));

    let out = Command::new("bash")
        .arg(script())
        .arg("check")
        .env("FREE_TIERS_ROOT", &repo)
        .env("FREE_TIERS_WORKERS_BUDGET", "2")
        .env("FREE_TIERS_CRON_TRIGGERS_BUDGET", "5")
        .output()
        .expect("run free-tiers.sh");
    assert!(!out.status.success());
    assert!(stdout(&out).contains("FT-003"), "{}", stdout(&out));
}

#[test]
fn test_budgets_cannot_be_raised_past_the_free_limit() {
    // Six cron triggers is over a limits file whose free limit is 5, whatever the budget says.
    let files: Vec<(String, String)> = (0..6)
        .map(|i| {
            (
                format!("w{i}/wrangler.toml"),
                format!("name = \"w{i}\"\ncrons = [\"0 {i} * * *\"]\n"),
            )
        })
        .collect();
    let refs: Vec<(&str, &str)> = files
        .iter()
        .map(|(a, b)| (a.as_str(), b.as_str()))
        .collect();
    let repo = fixture_repo(&refs);
    let real = std::fs::read_to_string(get_repo_root().join("standards/radar/limits.toml"))
        .expect("read limits.toml");
    let tight = real.replacen("key = \"cron_triggers\"\nblip = \"Cloudflare Workers\"\nitem = \"Cron Triggers\"\nfree = 250", "key = \"cron_triggers\"\nblip = \"Cloudflare Workers\"\nitem = \"Cron Triggers\"\nfree = 5", 1);
    assert_ne!(real, tight, "cron_triggers free line moved; update test");
    let limits = repo.join("limits.toml");
    write(&limits, &tight);
    let out = Command::new("bash")
        .arg(script())
        .arg("check")
        .env("FREE_TIERS_ROOT", &repo)
        .env("FREE_TIERS_LIMITS_FILE", &limits)
        .env("FREE_TIERS_CRON_TRIGGERS_BUDGET", "99")
        .output()
        .expect("run free-tiers.sh");
    assert!(!out.status.success());
    assert!(stdout(&out).contains("FT-004"), "{}", stdout(&out));
}

#[test]
fn test_check_rejects_badly_named_pages_projects() {
    for name in [
        "site",
        "pane",
        "jimhillr_site",
        "Jimhillr-site",
        "jimhillr-",
        "jhr-db-p1-k7m2x9qa",
        "jhr-sv-q1-k7m2x9qa",
        "jhr-sv-p1-k7m2x9qi",
        "jhr-sv-p1-short",
    ] {
        let repo = fixture_repo(&[(
            "site/wrangler.toml",
            &format!("name = \"{name}\"\npages_build_output_dir = \"dist\"\n"),
        )]);
        let out = run_check(&repo);
        assert!(!out.status.success(), "{name} should be rejected");
        assert!(stdout(&out).contains("FT-006"), "{}", stdout(&out));
    }
}

#[test]
fn test_check_accepts_pages_projects_named_by_a_resource_id() {
    for name in ["jhr-sv-p1-k7m2x9qa", "jhr-sv-s2-00000000", "jimhillr-site"] {
        let repo = fixture_repo(&[(
            "site/wrangler.toml",
            &format!("name = \"{name}\"\npages_build_output_dir = \"dist\"\n"),
        )]);
        let out = run_check(&repo);
        assert!(!stdout(&out).contains("FT-006"), "{name}: {}", stdout(&out));
    }
}

#[test]
fn test_pages_project_refuses_a_name_without_the_prefix() {
    let dir = temp_dir("prefix");
    let path = stub_bin(&dir, &[]);
    let project = dir.join("project");
    write(
        &project.join("wrangler.toml"),
        "name = \"new-site\"\npages_build_output_dir = \"dist\"\n",
    );
    let out = Command::new("bash")
        .arg(script())
        .arg("pages-project")
        .current_dir(&project)
        .env("PATH", &path)
        .env("CLOUDFLARE_API_TOKEN", "test-token")
        .env("CLOUDFLARE_ACCOUNT_ID", "test-account")
        .output()
        .expect("run free-tiers.sh");
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("jhr-sv-"));
    assert_eq!(wrangler_log(&dir), "", "wrangler should not be called");
}

#[test]
fn test_budgets_come_from_limits_toml() {
    // Two Workers pass the real budget of 25 but fail a limits file whose
    // budget is 1, so the script reads its budgets from limits.toml.
    let files: Vec<(String, String)> = (0..2)
        .map(|i| (format!("w{i}/wrangler.toml"), format!("name = \"w{i}\"\n")))
        .collect();
    let refs: Vec<(&str, &str)> = files
        .iter()
        .map(|(a, b)| (a.as_str(), b.as_str()))
        .collect();
    let repo = fixture_repo(&refs);
    assert!(run_check(&repo).status.success());

    let real = std::fs::read_to_string(get_repo_root().join("standards/radar/limits.toml"))
        .expect("read limits.toml");
    let tight = real.replacen(
        "budget = 25\nscope = \"account\"\nunit = \"workers\"",
        "budget = 1\nscope = \"account\"\nunit = \"workers\"",
        1,
    );
    assert_ne!(
        real, tight,
        "the workers budget line moved; update this test"
    );
    let limits = repo.join("limits.toml");
    write(&limits, &tight);
    let out = Command::new("bash")
        .arg(script())
        .arg("check")
        .env("FREE_TIERS_ROOT", &repo)
        .env("FREE_TIERS_LIMITS_FILE", &limits)
        .output()
        .expect("run free-tiers.sh");
    assert!(!out.status.success());
    assert!(
        stdout(&out).contains("the budget is 1 (free limit 100)"),
        "{}",
        stdout(&out)
    );
}

#[test]
fn test_check_rejects_paid_wrangler_settings() {
    for setting in [
        "usage_model = \"standard\"",
        "[limits]\ncpu_ms = 50000",
        "logpush = true",
    ] {
        let repo = fixture_repo(&[("w/wrangler.toml", &format!("name = \"w\"\n{setting}\n"))]);
        let out = run_check(&repo);
        assert!(!out.status.success(), "{setting} should be rejected");
        assert!(stdout(&out).contains("FT-005"), "{}", stdout(&out));
    }
}

#[test]
fn test_check_counts_container_instances() {
    let one = "name = \"w\"\n[[containers]]\nclass_name = \"A\"\nimage = \"./Dockerfile\"\nmax_instances = 1\n\n[[d1_databases]]\nbinding = \"DB\"\n";
    let repo = fixture_repo(&[("w/wrangler.toml", one)]);
    let out = run_check(&repo);
    assert!(out.status.success(), "{}", stdout(&out));
    assert!(
        stdout(&out).contains("1 Container instances"),
        "{}",
        stdout(&out)
    );

    // Three instances are past the budget of two.
    let three = one.replace("max_instances = 1", "max_instances = 3");
    let repo = fixture_repo(&[("w/wrangler.toml", &three)]);
    let out = run_check(&repo);
    assert!(!out.status.success());
    assert!(stdout(&out).contains("FT-007"), "{}", stdout(&out));

    // An entry with no cap is rejected whatever the budget.
    let uncapped = one.replace("max_instances = 1\n", "");
    let repo = fixture_repo(&[("w/wrangler.toml", &uncapped)]);
    let out = run_check(&repo);
    assert!(!out.status.success());
    assert!(
        stdout(&out).contains("without max_instances"),
        "{}",
        stdout(&out)
    );
}

#[test]
fn test_check_reads_durable_object_container_caps_from_the_record() {
    let wrangler = "name = \"w\"\n[[containers]]\nname = \"jhr-cp-p1-aaaaaaaa\"\nclass_name = \"A\"\nscheduling_policy = \"durable_object\"\nimages = { odds = { dockerfile = \"./Dockerfile\" } }\n\n[[d1_databases]]\nbinding = \"DB\"\n";
    let record = "id = \"jhr-cp-p1-aaaaaaaa\"\nmax_instances = 1\n";
    let repo = fixture_repo(&[
        ("w/wrangler.toml", wrangler),
        ("docs/resources/jhr-cp-p1-aaaaaaaa.toml", record),
    ]);
    let out = run_check(&repo);
    assert!(out.status.success(), "{}", stdout(&out));
    assert!(
        stdout(&out).contains("1 Container instances"),
        "{}",
        stdout(&out)
    );

    // Past the budget of two.
    let repo = fixture_repo(&[
        ("w/wrangler.toml", wrangler),
        (
            "docs/resources/jhr-cp-p1-aaaaaaaa.toml",
            &record.replace("max_instances = 1", "max_instances = 3"),
        ),
    ]);
    let out = run_check(&repo);
    assert!(!out.status.success());
    assert!(stdout(&out).contains("FT-007"), "{}", stdout(&out));

    // No record, or a record without a cap, is rejected.
    let repo = fixture_repo(&[("w/wrangler.toml", wrangler)]);
    let out = run_check(&repo);
    assert!(!out.status.success());
    assert!(
        stdout(&out).contains("record stating max_instances"),
        "{}",
        stdout(&out)
    );
    let repo = fixture_repo(&[
        ("w/wrangler.toml", wrangler),
        (
            "docs/resources/jhr-cp-p1-aaaaaaaa.toml",
            "id = \"jhr-cp-p1-aaaaaaaa\"\n",
        ),
    ]);
    let out = run_check(&repo);
    assert!(!out.status.success());
    assert!(
        stdout(&out).contains("without max_instances"),
        "{}",
        stdout(&out)
    );
}

/// A PATH with stub `curl` and `wrangler`. The stub curl answers Cloudflare
/// requests with `pages.json` / `workers.json` from `dir`, and wrangler logs
/// its arguments to `wrangler.log`.
fn stub_bin(dir: &Path, pages: &[String]) -> String {
    let names: Vec<String> = pages
        .iter()
        .map(|n| format!("{{\"name\":\"{n}\"}}"))
        .collect();
    write(
        &dir.join("all-pages.json"),
        &format!("[{}]", names.join(",")),
    );
    write(
        &dir.join("workers.json"),
        "{\"success\":true,\"result\":[{\"id\":\"telemetry\"}]}",
    );
    write_exe(
        &dir.join("bin/curl"),
        &format!(
            r#"#!/usr/bin/env bash
url="${{@: -1}}"
case "$url" in
  *pages/projects*)
    page=$(sed -E 's/.*page=([0-9]+)$/\1/' <<<"$url")
    jq -c --argjson p "$page" '{{success: true, result: .[(($p - 1) * 10):($p * 10)]}}' "{dir}/all-pages.json" ;;
  */schedules) cat "{dir}/schedules.json" ;;
  *workers/scripts*) cat "{dir}/workers.json" ;;
  *d1/database*) jq -c '{{success: true, result: .}}' "{dir}/d1.json" ;;
  *r2/buckets/*/lock)
    for ((i=1; i<=$#; i++)); do
      if [ "${{!i}}" = "--data" ]; then
        j=$((i+1))
        echo "${{!j}}" >> "{dir}/r2-lock.log"
      fi
    done
    echo '{{"success":true,"result":{{}}}}' ;;
  *r2/buckets/*/lifecycle)
    for ((i=1; i<=$#; i++)); do
      if [ "${{!i}}" = "--data" ]; then
        j=$((i+1))
        echo "${{!j}}" >> "{dir}/r2-lifecycle.log"
      fi
    done
    echo '{{"success":true,"result":{{}}}}' ;;
  *r2/buckets) cat "{dir}/r2.json" ;;
  */graphql) cat "{dir}/graphql.json" ;;
  */actions/cache/usage) echo '{{"active_caches_size_in_bytes": 1000}}' ;;
  */actions/artifacts*) echo '{{"artifacts": [{{"expired": false, "size_in_bytes": 500}}]}}' ;;
  */repos/*) cat "{dir}/repo.json" ;;
  *) echo "unexpected url $url" >&2; exit 22 ;;
esac
"#,
            dir = dir.display()
        ),
    );
    // Defaults for the usage reads; a test writes its own file first to
    // change one.
    for (file, body) in [
        ("d1.json", "[]"),
        (
            "schedules.json",
            r#"{"success":true,"result":{"schedules":[{"cron":"0 6 * * 2"}]}}"#,
        ),
        (
            "r2.json",
            r#"{"success":false,"errors":[{"code":10042,"message":"Please enable R2 through the Cloudflare Dashboard."}]}"#,
        ),
        (
            "graphql.json",
            r#"{"data":{"viewer":{"accounts":[{"workers":[],"pages":[],"d1":[]}]}}}"#,
        ),
        ("repo.json", r#"{"private":false}"#),
    ] {
        if !dir.join(file).exists() {
            write(&dir.join(file), body);
        }
    }
    // `wrangler d1 create NAME` adds NAME to d1.json, as Cloudflare would.
    write_exe(
        &dir.join("bin/wrangler"),
        &format!(
            r#"#!/usr/bin/env bash
echo "$@" >> "{dir}/wrangler.log"
if [ "$1 $2" = "d1 create" ]; then
  jq --arg n "$3" '. + [{{uuid: "new-uuid", name: $n}}]' "{dir}/d1.json" > "{dir}/d1.tmp"
  mv "{dir}/d1.tmp" "{dir}/d1.json"
fi
"#,
            dir = dir.display()
        ),
    );
    format!(
        "{}:{}",
        dir.join("bin").display(),
        std::env::var("PATH").unwrap_or_default()
    )
}

fn run_pages_project(dir: &Path, path: &str, budget: Option<&str>) -> Output {
    let project = dir.join("project");
    write(
        &project.join("wrangler.toml"),
        "name = \"jimhillr-new-site\"\npages_build_output_dir = \"dist\"\n",
    );
    let mut cmd = Command::new("bash");
    cmd.arg(script())
        .arg("pages-project")
        .current_dir(&project)
        .env("PATH", path)
        .env("CLOUDFLARE_API_TOKEN", "test-token")
        .env("CLOUDFLARE_ACCOUNT_ID", "test-account");
    if let Some(b) = budget {
        cmd.env("FREE_TIERS_PAGES_PROJECTS_BUDGET", b);
    }
    cmd.output().expect("run free-tiers.sh")
}

fn wrangler_log(dir: &Path) -> String {
    fs::read_to_string(dir.join("wrangler.log")).unwrap_or_default()
}

#[test]
fn test_pages_project_creates_a_missing_project_within_budget() {
    let dir = temp_dir("create");
    let existing: Vec<String> = (0..12).map(|i| format!("site-{i}")).collect();
    let path = stub_bin(&dir, &existing);
    let out = run_pages_project(&dir, &path, None);
    assert!(out.status.success(), "{}", stdout(&out));
    assert_eq!(
        wrangler_log(&dir).trim(),
        "pages project create jimhillr-new-site --production-branch main"
    );
}

#[test]
fn test_pages_project_leaves_an_existing_project_alone() {
    let dir = temp_dir("exists");
    // Put it on the second page of results to exercise paging.
    let mut existing: Vec<String> = (0..14).map(|i| format!("site-{i}")).collect();
    existing.push("jimhillr-new-site".into());
    let path = stub_bin(&dir, &existing);
    let out = run_pages_project(&dir, &path, Some("1"));
    assert!(out.status.success(), "{}", stdout(&out));
    assert_eq!(wrangler_log(&dir), "", "wrangler should not be called");
}

#[test]
fn test_pages_project_stops_at_the_budget() {
    let dir = temp_dir("budget");
    let existing: Vec<String> = (0..3).map(|i| format!("site-{i}")).collect();
    let path = stub_bin(&dir, &existing);
    let out = run_pages_project(&dir, &path, Some("3"));
    assert!(!out.status.success());
    assert!(stdout(&out).contains("not creating"), "{}", stdout(&out));
    assert_eq!(wrangler_log(&dir), "", "nothing should be created");
}

#[test]
fn test_pages_project_needs_credentials() {
    let dir = temp_dir("creds");
    let path = stub_bin(&dir, &[]);
    let project = dir.join("project");
    write(&project.join("wrangler.toml"), "name = \"x\"\n");
    let out = Command::new("bash")
        .arg(script())
        .arg("pages-project")
        .current_dir(&project)
        .env("PATH", path)
        .env_remove("CLOUDFLARE_API_TOKEN")
        .env_remove("CLOUDFLARE_ACCOUNT_ID")
        .output()
        .expect("run free-tiers.sh");
    assert!(!out.status.success());
    assert_eq!(wrangler_log(&dir), "");
}

fn run_usage(dir: &Path, pages: usize) -> (Output, String) {
    run_usage_with(dir, pages, &[])
}

/// `free-tiers.sh usage` against the stubs, with extra environment
/// variables (say GH_TOKEN and GITHUB_REPOSITORY to read GitHub too).
fn run_usage_with(dir: &Path, pages: usize, envs: &[(&str, &str)]) -> (Output, String) {
    let existing: Vec<String> = (0..pages).map(|i| format!("site-{i}")).collect();
    let path = stub_bin(dir, &existing);
    let summary = dir.join("summary.md");
    let json = dir.join("usage.json");
    let mut cmd = Command::new("bash");
    cmd.arg(script())
        .arg("usage")
        .env("PATH", path)
        .env("CLOUDFLARE_API_TOKEN", "test-token")
        .env("CLOUDFLARE_ACCOUNT_ID", "test-account")
        .env_remove("GH_TOKEN")
        .env("GITHUB_STEP_SUMMARY", &summary)
        .env("FREE_TIERS_JSON", &json);
    for (k, v) in envs {
        cmd.env(k, v);
    }
    let out = cmd.output().expect("run free-tiers.sh");
    (out, fs::read_to_string(summary).unwrap_or_default())
}

/// The JSON `usage` wrote next to the summary in `dir`.
fn usage_json(dir: &Path) -> serde_yaml::Value {
    let text = fs::read_to_string(dir.join("usage.json")).expect("usage.json written");
    // JSON is YAML, so the crate already used for the workflows reads it.
    serde_yaml::from_str(&text).expect("usage.json is JSON")
}

#[test]
fn test_usage_writes_the_rows_as_json() {
    let dir = temp_dir("usage-json");
    let (out, _) = run_usage(&dir, 3);
    assert!(out.status.success(), "{}", stdout(&out));
    let json = usage_json(&dir);
    assert_eq!(json["version"], 2);
    assert_eq!(json["red"], 0);
    assert_eq!(json["yellow"], 0);
    assert!(json["taken_at"].as_str().is_some_and(|t| t.ends_with('Z')));
    let items = json["items"].as_sequence().expect("items");
    let pages = &items[0];
    assert_eq!(pages["item"], "Cloudflare Pages projects");
    assert_eq!(pages["used"], 3);
    assert_eq!(pages["budget"], 25);
    assert_eq!(pages["free"], 100);
    assert_eq!(pages["yellow_at"], 20);
    assert_eq!(pages["red_at"], 25);
    assert_eq!(pages["limit"], "100");
    assert_eq!(pages["status"], "green");
    // Without GH_TOKEN the GitHub row is skipped, with no number.
    let github = items
        .iter()
        .find(|i| i["item"] == "GitHub")
        .expect("GitHub row");
    assert_eq!(github["status"], "skipped");
    assert!(github["used"].is_null());
}

#[test]
fn test_usage_json_marks_an_item_over_its_budget() {
    let dir = temp_dir("usage-json-over");
    let (out, _) = run_usage(&dir, 25);
    assert!(!out.status.success());
    let json = usage_json(&dir);
    assert_eq!(json["red"], 1);
    assert_eq!(json["items"][0]["status"], "red");
}

#[test]
fn test_usage_workflow_uploads_the_json() {
    let path = get_workflow_path("all-free-tier-usage.yml");
    let content = fs::read_to_string(&path).expect("read all-free-tier-usage.yml");
    assert!(content.contains("FREE_TIERS_JSON:"));
    assert!(content.contains("name: free-tier-usage"));
}

#[test]
fn test_usage_passes_under_budget_and_writes_a_summary() {
    let dir = temp_dir("usage-ok");
    let (out, summary) = run_usage(&dir, 3);
    assert!(out.status.success(), "{}", stdout(&out));
    assert!(
        summary.contains("| Cloudflare Pages projects | 3 | 20 | 25 | 100 | green |"),
        "{summary}"
    );
    assert!(summary.contains("| Cloudflare Workers | 1 | 20 | 25 | 100 | green |"));
}

#[test]
fn test_usage_fails_at_the_budget() {
    let dir = temp_dir("usage-over");
    let (out, summary) = run_usage(&dir, 25);
    assert!(!out.status.success());
    assert!(summary.contains("| Cloudflare Pages projects | 25 | 20 | 25 | 100 | red |"));
}

#[test]
fn test_usage_warns_but_passes_at_80_percent_of_the_budget() {
    let dir = temp_dir("usage-yellow");
    let (out, summary) = run_usage(&dir, 20);
    assert!(
        out.status.success(),
        "yellow doesn't fail: {}",
        stdout(&out)
    );
    assert!(summary.contains("| Cloudflare Pages projects | 20 | 20 | 25 | 100 | yellow |"));
    assert!(stdout(&out).contains("::warning::Cloudflare Pages projects"));
    assert_eq!(usage_json(&dir)["yellow"], 1);
}

#[test]
fn test_usage_counts_cron_triggers_on_every_worker() {
    let dir = temp_dir("usage-crons");
    let (out, summary) = run_usage(&dir, 1);
    assert!(out.status.success(), "{}", stdout(&out));
    // One Worker (telemetry) with one schedule, budget 25 (yellow 20) of the Paid 250.
    assert!(
        summary.contains("| Cron Triggers | 1 | 20 | 25 | 250 | green |"),
        "{summary}"
    );
}

#[test]
fn test_usage_reads_d1_against_the_free_limit() {
    let dir = temp_dir("usage-d1");
    let dbs: Vec<String> = (0..8)
        .map(|i| format!(r#"{{"uuid":"u{i}","name":"jimhillr-db{i}","file_size":1000}}"#))
        .collect();
    write(&dir.join("d1.json"), &format!("[{}]", dbs.join(",")));
    let (out, summary) = run_usage(&dir, 1);
    // No budget: yellow from 50% of the free 10, red from 80%.
    assert!(!out.status.success());
    assert!(
        summary.contains("| D1 databases | 8 | 5 | 8 | 10 | red |"),
        "{summary}"
    );
    assert!(
        summary.contains("| D1 storage (bytes) | 8000 | 2684354560 | 4294967296 | 5 GB | green |")
    );
}

#[test]
fn test_usage_reads_r2_against_its_budget() {
    let dir = temp_dir("usage-r2-off");
    let (out, summary) = run_usage(&dir, 1);
    assert!(out.status.success(), "{}", stdout(&out));
    assert!(
        summary.contains("| R2 buckets | 0 | 4 | 5 | 1000000 | green |"),
        "{summary}"
    );

    let dir = temp_dir("usage-r2-ok");
    write(
        &dir.join("r2.json"),
        r#"{"success":true,"result":{"buckets":[{"name":"jimhillr-artifacts"}]}}"#,
    );
    let (out, summary) = run_usage(&dir, 1);
    assert!(
        out.status.success(),
        "1 bucket is under budget 5: {summary}"
    );
    assert!(
        summary.contains("| R2 buckets | 1 | 4 | 5 | 1000000 | green |"),
        "{summary}"
    );

    let dir = temp_dir("usage-r2-over");
    let buckets: Vec<String> = (0..5)
        .map(|i| format!(r#"{{"name":"jimhillr-b{i}"}}"#))
        .collect();
    write(
        &dir.join("r2.json"),
        &format!(
            r#"{{"success":true,"result":{{"buckets":[{}]}}}}"#,
            buckets.join(",")
        ),
    );
    let (out, summary) = run_usage(&dir, 1);
    assert!(!out.status.success(), "5 buckets hits budget 5");
    assert!(
        summary.contains("| R2 buckets | 5 | 4 | 5 | 1000000 | red |"),
        "{summary}"
    );
}

#[test]
fn test_r2_bucket_creates_within_budget_and_skips_existing() {
    let dir = temp_dir("r2-create");
    write(
        &dir.join("r2.json"),
        r#"{"success":true,"result":{"buckets":[]}}"#,
    );
    let path = stub_bin(&dir, &[]);
    let out = run_guard(&dir, &path, &["r2-bucket", "jimhillr-artifacts"], &[]);
    assert!(out.status.success(), "{}", stdout(&out));
    assert_eq!(
        wrangler_log(&dir).trim(),
        "r2 bucket create jimhillr-artifacts"
    );
    let lifecycle = fs::read_to_string(dir.join("r2-lifecycle.log")).unwrap_or_default();
    assert!(
        lifecycle.contains("\"maxAge\":2592000") && lifecycle.contains("\"maxAge\":86400"),
        "default 30d object expiry and 1d multipart abort must be set: {lifecycle}"
    );

    let dir = temp_dir("r2-exists");
    write(
        &dir.join("r2.json"),
        r#"{"success":true,"result":{"buckets":[{"name":"jimhillr-artifacts"}]}}"#,
    );
    let path = stub_bin(&dir, &[]);
    let out = run_guard(&dir, &path, &["r2-bucket", "jimhillr-artifacts", "7"], &[]);
    assert!(out.status.success(), "{}", stdout(&out));
    assert_eq!(wrangler_log(&dir), "", "existing bucket is not recreated");
    let lifecycle = fs::read_to_string(dir.join("r2-lifecycle.log")).unwrap_or_default();
    assert!(
        lifecycle.contains("\"maxAge\":604800"),
        "7d custom retention must be applied to existing bucket: {lifecycle}"
    );

    let dir = temp_dir("r2-prefix");
    write(
        &dir.join("r2.json"),
        r#"{"success":true,"result":{"buckets":[]}}"#,
    );
    let path = stub_bin(&dir, &[]);
    let out = run_guard(&dir, &path, &["r2-bucket", "artifacts"], &[]);
    assert!(
        !out.status.success(),
        "bucket without jimhillr- prefix must fail"
    );
    let out = run_guard(&dir, &path, &["r2-bucket", "jimhillr-artifacts", "0"], &[]);
    assert!(
        !out.status.success(),
        "zero retention days must be rejected (decision 0047)"
    );
    assert_eq!(wrangler_log(&dir), "");
}

/// `keep` (forge decision 0021 point 6): an indefinite bucket lock and no
/// expiry, on a new bucket and again on an existing one.
#[test]
fn test_r2_bucket_keep_locks_instead_of_expiring() {
    for (name, buckets, creates) in [
        ("r2-keep-new", r#"[]"#, true),
        (
            "r2-keep-existing",
            r#"[{"name":"jhr-os-p1-n61862e8"}]"#,
            false,
        ),
    ] {
        let dir = temp_dir(name);
        write(
            &dir.join("r2.json"),
            &format!(r#"{{"success":true,"result":{{"buckets":{buckets}}}}}"#),
        );
        let path = stub_bin(&dir, &[]);
        let out = run_guard(
            &dir,
            &path,
            &["r2-bucket", "jhr-os-p1-n61862e8", "keep"],
            &[],
        );
        assert!(out.status.success(), "{}", stdout(&out));
        assert_eq!(
            wrangler_log(&dir).trim().is_empty(),
            !creates,
            "{name}: created only when missing"
        );
        let lock = fs::read_to_string(dir.join("r2-lock.log")).unwrap_or_default();
        assert!(
            lock.contains("\"Indefinite\"") && lock.contains("\"enabled\":true"),
            "{name}: an indefinite lock must be set: {lock}"
        );
        assert!(
            !dir.join("r2-lifecycle.log").exists(),
            "{name}: a kept bucket gets no expiry"
        );
    }
}

/// The LFS store's bucket gets the lock and no expiry even from a caller
/// that forgets `R2_KEEP` (the default 30 days) or asks for a number of
/// days, on a new bucket and on an existing one.
#[test]
fn test_r2_lfs_bucket_never_expires_whatever_the_caller_asks() {
    let bucket = "jhr-os-p1-n61862e8";
    for (name, buckets, days) in [
        ("r2-lfs-new-default", "[]".to_string(), None),
        ("r2-lfs-new-30", "[]".to_string(), Some("30")),
        (
            "r2-lfs-old-default",
            format!(r#"[{{"name":"{bucket}"}}]"#),
            None,
        ),
        (
            "r2-lfs-old-30",
            format!(r#"[{{"name":"{bucket}"}}]"#),
            Some("30"),
        ),
    ] {
        let dir = temp_dir(name);
        write(
            &dir.join("r2.json"),
            &format!(r#"{{"success":true,"result":{{"buckets":{buckets}}}}}"#),
        );
        let path = stub_bin(&dir, &[]);
        let mut args = vec!["r2-bucket", bucket];
        args.extend(days);
        let out = run_guard(&dir, &path, &args, &[]);
        assert!(out.status.success(), "{name}: {}", stdout(&out));
        let lock = fs::read_to_string(dir.join("r2-lock.log")).unwrap_or_default();
        assert!(lock.contains("\"Indefinite\""), "{name}: locked: {lock}");
        assert!(
            !dir.join("r2-lifecycle.log").exists(),
            "{name}: no expiry was set"
        );
    }
}

/// The backup bucket's copies are locked and then deleted within a year
/// (reliability decision 0004), whatever the caller asks for.
#[test]
fn test_r2_backup_bucket_always_gets_the_backup_retention() {
    let bucket = "jhr-os-p1-3c432btt";
    for (name, buckets, days) in [
        ("r2-backup-new", "[]".to_string(), None),
        ("r2-backup-keep", "[]".to_string(), Some("keep")),
        (
            "r2-backup-old-7",
            format!(r#"[{{"name":"{bucket}"}}]"#),
            Some("7"),
        ),
    ] {
        let dir = temp_dir(name);
        write(
            &dir.join("r2.json"),
            &format!(r#"{{"success":true,"result":{{"buckets":{buckets}}}}}"#),
        );
        let path = stub_bin(&dir, &[]);
        let mut args = vec!["r2-bucket", bucket];
        args.extend(days);
        let out = run_guard(&dir, &path, &args, &[]);
        assert!(out.status.success(), "{name}: {}", stdout(&out));
        let day = 86_400;
        let lock = fs::read_to_string(dir.join("r2-lock.log")).unwrap_or_default();
        let lifecycle = fs::read_to_string(dir.join("r2-lifecycle.log")).unwrap_or_default();
        for (prefix, locked, kept) in [("daily/", 30, 35), ("weekly/", 350, 358)] {
            let rule = format!(
                r#""prefix":"{prefix}","condition":{{"type":"Age","maxAgeSeconds":{}}}"#,
                locked * day
            );
            assert!(lock.contains(&rule), "{name}: {prefix} locked: {lock}");
            let rule = format!(
                r#""prefix":"{prefix}"}},"deleteObjectsTransition":{{"condition":{{"maxAge":{}"#,
                kept * day
            );
            assert!(
                lifecycle.contains(&rule),
                "{name}: {prefix} deleted: {lifecycle}"
            );
        }
        assert!(!lock.contains("Indefinite"), "{name}: nothing kept forever");
    }
}

#[test]
fn test_usage_takes_the_busiest_day_from_analytics() {
    let dir = temp_dir("usage-graphql");
    write(
        &dir.join("graphql.json"),
        r#"{"data":{"viewer":{"accounts":[{
          "workers":[{"sum":{"requests":40000},"dimensions":{"date":"2026-11-27"}},
                     {"sum":{"requests":5000},"dimensions":{"date":"2026-11-26"}}],
          "pages":[{"sum":{"requests":20000},"dimensions":{"date":"2026-11-27"}}],
          "d1":[{"sum":{"rowsRead":100,"rowsWritten":90000},"dimensions":{"date":"2026-11-26"}}]}]}}}"#,
    );
    let (out, summary) = run_usage(&dir, 1);
    assert!(!out.status.success(), "rows written are red");
    // Workers and Pages Functions requests on the same day add up.
    assert!(
        summary.contains(
            "| Workers requests, busiest day of 7 | 60000 | 166500 | 266400 | 333000 | green |"
        ),
        "{summary}"
    );
    assert!(summary.contains(
        "| D1 rows read, busiest day of 7 | 100 | 2500000 | 4000000 | 5000000 | green |"
    ));
    assert!(
        summary.contains(
            "| D1 rows written, busiest day of 7 | 90000 | 50000 | 80000 | 100000 | red |"
        )
    );
}

#[test]
fn test_usage_skips_reads_the_token_cannot_make() {
    let dir = temp_dir("usage-skips");
    write(
        &dir.join("graphql.json"),
        r#"{"data":null,"errors":[{"message":"not authorized"}]}"#,
    );
    write(
        &dir.join("r2.json"),
        r#"{"success":false,"errors":[{"code":10000,"message":"Authentication error"}]}"#,
    );
    let (out, summary) = run_usage(&dir, 1);
    assert!(
        out.status.success(),
        "a skipped read never fails: {}",
        stdout(&out)
    );
    assert!(
        summary.contains("| Workers and D1 daily use | ? |"),
        "{summary}"
    );
    assert!(summary.contains("| R2 buckets | ? |"));
    assert!(summary.contains("| skipped |"));
}

#[test]
fn test_usage_turns_red_when_the_repo_goes_private() {
    let gh = [
        ("GH_TOKEN", "gh-token"),
        ("GITHUB_REPOSITORY", "jimhillr/example"),
        ("FREE_TIERS_GH_API", "https://api.github.test"),
    ];
    let dir = temp_dir("usage-public");
    let (out, summary) = run_usage_with(&dir, 1, &gh);
    assert!(out.status.success(), "{}", stdout(&out));
    assert!(
        summary.contains("| GitHub repo private (1 = yes) | 0 | 1 | 1 | - | green |"),
        "{summary}"
    );
    assert!(summary.contains("| GitHub Actions cache (bytes) | 1000 |"));
    assert!(summary.contains("| GitHub Actions artifacts (bytes) | 500 |"));

    let dir = temp_dir("usage-private");
    write(&dir.join("repo.json"), r#"{"private":true}"#);
    let (out, summary) = run_usage_with(&dir, 1, &gh);
    assert!(!out.status.success());
    assert!(summary.contains("| GitHub repo private (1 = yes) | 1 | 1 | 1 | - | red |"));
}

#[test]
fn test_usage_workflow_only_reads() {
    let path = get_workflow_path("all-free-tier-usage.yml");
    let content = fs::read_to_string(&path).expect("read all-free-tier-usage.yml");
    let yaml: serde_yaml::Value = serde_yaml::from_str(&content).expect("parse workflow");
    let perms = yaml["permissions"].as_mapping().expect("permissions set");
    for (_, v) in perms {
        assert_eq!(
            v, "read",
            "the usage workflow must only have read permissions"
        );
    }
    assert!(yaml["on"]["schedule"].is_sequence(), "runs on a schedule");
    assert!(
        yaml["on"]["workflow_call"].is_mapping(),
        "the nightly run can call it"
    );
    assert!(content.contains("free-tiers.sh usage"));
}

/// Runs the "Job engine agrees" step against a stub `curl` that serves
/// `usage` and `billing` as the job engine's reports in R2 (HTTP 404 for
/// `None`), beside a run of ours that counted 3 Pages projects.
fn run_job_engine_step(usage: Option<&str>, billing: Option<&str>) -> Output {
    let content = fs::read_to_string(get_workflow_path("all-free-tier-usage.yml"))
        .expect("read all-free-tier-usage.yml");
    let yaml: serde_yaml::Value = serde_yaml::from_str(&content).expect("parse workflow");
    let step = yaml["jobs"]["job-engine"]["steps"][1]["run"]
        .as_str()
        .expect("the compare step");
    let dir = temp_dir("job-engine");
    let served = dir.join("served");
    fs::create_dir_all(&served).expect("create served");
    for (job, body) in [("free-tier-usage", usage), ("billing-check", billing)] {
        if let Some(body) = body {
            write(&served.join(format!("{job}.json")), body);
        }
    }
    write_exe(
        &dir.join("bin/curl"),
        &format!(
            r#"#!/usr/bin/env bash
cat >/dev/null
while [ $# -gt 0 ]; do
  case "$1" in -o) out=$2; shift ;; https://*) name=${{1##*/}} ;; esac
  shift
done
if [ -f "{0}/$name" ]; then cp "{0}/$name" "$out"; printf 200; else printf 404; fi
"#,
            served.display()
        ),
    );
    let ours = dir.join("ours.json");
    write(&ours, &engine_usage("2026-01-01T00:00:00Z", 3, "[]"));
    Command::new("bash")
        .args(["-c", step])
        .env(
            "PATH",
            format!(
                "{}:{}",
                dir.join("bin").display(),
                std::env::var("PATH").unwrap_or_default()
            ),
        )
        .env("RUNNER_TEMP", &dir)
        .env("OURS", &ours)
        .env("CLOUDFLARE_API_TOKEN", "test-token")
        .env("CLOUDFLARE_ACCOUNT_ID", "test-account")
        .output()
        .expect("run the step")
}

/// A usage report with every count the step compares.
fn engine_usage(taken_at: &str, pages: u32, errors: &str) -> String {
    format!(
        r#"{{"version":2,"taken_at":"{taken_at}","errors":{errors},"items":[
          {{"item":"Cloudflare Pages projects","used":{pages}}},
          {{"item":"Cloudflare Workers","used":20}},{{"item":"Cron Triggers","used":7}},
          {{"item":"D1 databases","used":4}},{{"item":"R2 buckets","used":3}}]}}"#
    )
}

const ENGINE_BILLING: &str = r#""items":[
  {"vendor":"Cloudflare","check":"billed 2026-12","status":"green","amount_usd":0,"detail":"ok"},
  {"vendor":"GitHub","check":"credentials","status":"skipped","amount_usd":null,"detail":"unset"}]}"#;

/// The time now as the Worker writes it, with milliseconds.
fn engine_now() -> String {
    let out = Command::new("date")
        .args(["-u", "+%Y-%m-%dT%H:%M:%S.123Z"])
        .output()
        .expect("run date");
    stdout(&out).trim().to_string()
}

#[test]
fn test_job_engine_step_passes_when_both_reports_agree() {
    let now = engine_now();
    let billing = format!(r#"{{"taken_at":"{now}",{ENGINE_BILLING}"#);
    let out = run_job_engine_step(Some(&engine_usage(&now, 3, "[]")), Some(&billing));
    assert!(out.status.success(), "{}", stdout(&out));
}

#[test]
fn test_job_engine_step_fails_on_a_missing_stale_or_different_report() {
    let now = engine_now();
    let billing = format!(r#"{{"taken_at":"{now}",{ENGINE_BILLING}"#);
    let unread = billing.replace(r#""status":"green""#, r#""status":"skipped""#);
    let old = engine_usage("2026-01-01T00:00:00.000Z", 3, "[]");
    let other = engine_usage(&now, 4, "[]");
    let broken = engine_usage(&now, 3, r#"["TOKEN unset"]"#);
    let good = engine_usage(&now, 3, "[]");
    for (usage, billing, why) in [
        (None, Some(&billing), "no free-tier-usage report in R2"),
        (Some(&good), None, "no billing-check report in R2"),
        (Some(&old), Some(&billing), "over 26 hours old"),
        (
            Some(&other),
            Some(&billing),
            "the job engine read 4, this run 3",
        ),
        (Some(&broken), Some(&billing), "TOKEN unset"),
        (Some(&good), Some(&unread), "not read"),
    ] {
        let out = run_job_engine_step(usage.map(String::as_str), billing.map(String::as_str));
        assert!(!out.status.success(), "{why}");
        assert!(stdout(&out).contains(why), "{why}: {}", stdout(&out));
    }
}

/// The usage run is daily (cost tracking phase 1); the security scans stay
/// weekly in their own workflow, so a daily run can't hide their result.
#[test]
fn test_usage_runs_daily_and_the_security_scans_weekly() {
    let read = |name: &str| -> serde_yaml::Value {
        let content = fs::read_to_string(get_workflow_path(name)).expect("read workflow");
        serde_yaml::from_str(&content).expect("parse workflow")
    };
    let usage = read("all-free-tier-usage.yml");
    assert_eq!(usage["on"]["schedule"][0]["cron"], "0 7 * * *");
    let jobs: Vec<&str> = usage["jobs"]
        .as_mapping()
        .expect("jobs")
        .keys()
        .filter_map(|k| k.as_str())
        .collect();
    assert_eq!(
        jobs,
        ["usage", "billing", "job-engine", "ci-minutes", "health"]
    );
    let security = read("all-security-scans.yml");
    assert_eq!(security["on"]["schedule"][0]["cron"], "0 15 * * 1");
    for job in ["secrets-history", "repo-security", "threat-live"] {
        assert!(security["jobs"][job].is_mapping(), "{job} runs weekly");
    }
}

#[test]
fn test_billing_check_runs_only_from_main_in_infra() {
    // The read-only billing credentials are secrets of the `infra`
    // environment, which only `main` can use, so no PR branch gets them.
    let path = get_workflow_path("all-free-tier-usage.yml");
    let content = fs::read_to_string(&path).expect("read all-free-tier-usage.yml");
    let yaml: serde_yaml::Value = serde_yaml::from_str(&content).expect("parse workflow");
    let job = &yaml["jobs"]["billing"];
    assert_eq!(job["environment"].as_str(), Some("infra"));
    assert_eq!(job["if"].as_str(), Some("github.ref == 'refs/heads/main'"));
    let steps = serde_yaml::to_string(&job["steps"]).unwrap_or_default();
    assert!(steps.contains("billing-check.sh all"));
    for name in [
        "CLOUDFLARE_BILLING_READ_TOKEN",
        "GITHUB_BILLING_READ_TOKEN",
        "POSTHOG_BILLING_READ_KEY",
    ] {
        assert!(steps.contains(name), "billing job gets {name}");
        for (id, other) in yaml["jobs"].as_mapping().expect("jobs") {
            if id.as_str() == Some("billing") {
                continue;
            }
            assert!(
                !serde_yaml::to_string(other)
                    .unwrap_or_default()
                    .contains(name),
                "only the billing job may see {name}"
            );
        }
    }
}

#[test]
fn test_weekly_run_scans_the_whole_history_for_secrets() {
    let path = get_workflow_path("all-security-scans.yml");
    let content = fs::read_to_string(&path).expect("read all-security-scans.yml");
    let yaml: serde_yaml::Value = serde_yaml::from_str(&content).expect("parse workflow");
    let steps =
        serde_yaml::to_string(&yaml["jobs"]["secrets-history"]["steps"]).unwrap_or_default();
    assert!(
        steps.contains("fetch-depth: 0"),
        "a full clone, every commit"
    );
    assert!(
        steps.contains("secrets-check.sh history"),
        "SEC-001 full-history scan"
    );
}

fn run_guard(dir: &Path, path: &str, args: &[&str], envs: &[(&str, &str)]) -> Output {
    let project = dir.join("project");
    write(
        &project.join("wrangler.toml"),
        "name = \"jimhillr-tofu-state\"\nmain = \"build/worker/shim.mjs\"\n",
    );
    let mut cmd = Command::new("bash");
    cmd.arg(script())
        .args(args)
        .current_dir(&project)
        .env("PATH", path)
        .env("CLOUDFLARE_API_TOKEN", "test-token")
        .env("CLOUDFLARE_ACCOUNT_ID", "test-account");
    for (k, v) in envs {
        cmd.env(k, v);
    }
    cmd.output().expect("run free-tiers.sh")
}

#[test]
fn test_worker_passes_within_budget_and_for_an_existing_worker() {
    let dir = temp_dir("worker-ok");
    let path = stub_bin(&dir, &[]);
    let out = run_guard(&dir, &path, &["worker"], &[]);
    assert!(out.status.success(), "{}", stdout(&out));
    write(
        &dir.join("workers.json"),
        "{\"success\":true,\"result\":[{\"id\":\"jimhillr-tofu-state\"}]}",
    );
    let out = run_guard(
        &dir,
        &path,
        &["worker"],
        &[("FREE_TIERS_WORKERS_BUDGET", "1")],
    );
    assert!(stdout(&out).contains("exists"), "{}", stdout(&out));
    assert!(out.status.success());
}

#[test]
fn test_worker_stops_at_the_budget() {
    let dir = temp_dir("worker-budget");
    let path = stub_bin(&dir, &[]);
    let out = run_guard(
        &dir,
        &path,
        &["worker"],
        &[("FREE_TIERS_WORKERS_BUDGET", "1")],
    );
    assert!(!out.status.success());
    assert!(stdout(&out).contains("not deploying"), "{}", stdout(&out));
}

#[test]
fn test_d1_database_prints_an_existing_id_without_creating() {
    let dir = temp_dir("d1-exists");
    write(
        &dir.join("d1.json"),
        r#"[{"uuid":"abc-123","name":"jimhillr-tofu-state"}]"#,
    );
    let path = stub_bin(&dir, &[]);
    let out = run_guard(&dir, &path, &["d1-database", "jimhillr-tofu-state"], &[]);
    assert!(out.status.success(), "{}", stdout(&out));
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "abc-123");
    assert_eq!(wrangler_log(&dir), "");
}

#[test]
fn test_d1_database_creates_a_missing_database() {
    let dir = temp_dir("d1-create");
    let path = stub_bin(&dir, &[]);
    let out = run_guard(&dir, &path, &["d1-database", "jimhillr-tofu-state"], &[]);
    assert!(out.status.success(), "{}", stdout(&out));
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "new-uuid");
    assert_eq!(wrangler_log(&dir).trim(), "d1 create jimhillr-tofu-state");
}

#[test]
fn test_d1_database_stops_at_the_free_limit_and_checks_the_name() {
    let dir = temp_dir("d1-limit");
    let dbs: Vec<String> = (0..10)
        .map(|i| format!(r#"{{"uuid":"u{i}","name":"jimhillr-db-{i}"}}"#))
        .collect();
    write(&dir.join("d1.json"), &format!("[{}]", dbs.join(",")));
    let path = stub_bin(&dir, &[]);
    let out = run_guard(&dir, &path, &["d1-database", "jimhillr-tofu-state"], &[]);
    assert!(!out.status.success());
    assert!(stdout(&out).contains("not creating"), "{}", stdout(&out));
    let out = run_guard(&dir, &path, &["d1-database", "state"], &[]);
    assert!(!out.status.success());
    for bad in [
        "jhr-db-p1-short",
        "jhr-db-p1-K7M2X9QA",
        "jhr-sv-p1-k7m2x9qa",
        "jimhillr-",
    ] {
        let out = run_guard(&dir, &path, &["d1-database", bad], &[]);
        assert!(!out.status.success(), "{bad} should be rejected");
    }
    assert_eq!(wrangler_log(&dir), "", "nothing should be created");
}

#[test]
fn test_tofu_state_deploy_goes_through_the_guards() {
    let tasks = fs::read_to_string(get_repo_root().join("tofu_state/mise.toml"))
        .expect("read tofu_state/mise.toml");
    let worker = tasks
        .find("free-tiers.sh\\\" worker")
        .expect("deploy runs the worker guard");
    let d1 = tasks
        .find("free-tiers.sh\\\" d1-database")
        .expect("deploy gets the D1 database through the guard");
    let deploy = tasks.find("wrangler deploy").expect("deploy runs wrangler");
    assert!(
        worker < deploy && d1 < deploy,
        "the guards must run before wrangler deploys"
    );
    assert!(
        !tasks.contains("d1 create"),
        "only free-tiers.sh may create D1 databases"
    );
}

#[test]
fn test_pages_deploy_goes_through_the_guard() {
    let tasks = fs::read_to_string(get_repo_root().join("standards/tasks/cloudflare-pages.toml"))
        .expect("read cloudflare-pages.toml");
    let guard = tasks
        .find("free-tiers.sh\\\" pages-project")
        .or_else(|| tasks.find("free-tiers.sh\" pages-project"))
        .or_else(|| tasks.find("free-tiers.sh pages-project"))
        .expect("deploy must run free-tiers.sh pages-project");
    let deploy = tasks
        .find("wrangler pages deploy")
        .expect("deploy runs wrangler");
    assert!(guard < deploy, "the guard must run before wrangler deploys");
    assert!(
        !tasks.contains("pages project create"),
        "only free-tiers.sh may create Pages projects"
    );
}

#[test]
fn test_ci_minutes_reads_only_and_compiles_nothing() {
    // The daily CI minutes check (`chores forge minutes`,
    // forge/docs/research/2026-12-ci-minutes.md) uses the prebuilt chores
    // release, so it builds no Rust, and its token can only read.
    let path = get_workflow_path("all-free-tier-usage.yml");
    let content = fs::read_to_string(&path).expect("read all-free-tier-usage.yml");
    let yaml: serde_yaml::Value = serde_yaml::from_str(&content).expect("parse workflow");
    let job = &yaml["jobs"]["ci-minutes"];
    assert_eq!(job["permissions"]["contents"].as_str(), Some("read"));
    assert_eq!(job["permissions"]["actions"].as_str(), Some("read"));
    let steps = serde_yaml::to_string(&job["steps"]).unwrap_or_default();
    assert!(steps.contains("./.github/actions/prebuilt-clis"));
    assert!(steps.contains("forge minutes"));
    assert!(steps.contains("--check"));
    assert!(!steps.contains("cargo "), "no cargo build in the daily job");
    // The day-to-day trend, from the files this job keeps.
    assert!(steps.contains("--trend"));
}

/// The runway bar's health job (cost/docs/health.md) runs after usage and
/// billing even when they go red, only on main, with the full history
/// `cost money` needs, and sees no secret.
#[test]
fn test_health_runs_after_usage_and_billing_without_secrets() {
    let content =
        fs::read_to_string(get_workflow_path("all-free-tier-usage.yml")).expect("read workflow");
    let yaml: serde_yaml::Value = serde_yaml::from_str(&content).expect("parse workflow");
    let job = &yaml["jobs"]["health"];
    assert_eq!(job["needs"][0], "usage");
    assert_eq!(job["needs"][1], "billing");
    let cond = job["if"].as_str().unwrap_or_default();
    assert!(cond.contains("always()") && cond.contains("refs/heads/main"));
    let job_text = serde_yaml::to_string(job).unwrap_or_default();
    assert!(job_text.contains("fetch-depth: 0"));
    assert!(job_text.contains("cost money") && job_text.contains("cost health"));
    assert!(
        !job_text.contains("secrets."),
        "the health job reads no secret"
    );
    assert!(job.get("environment").is_none());
    let billing = serde_yaml::to_string(&yaml["jobs"]["billing"]).unwrap_or_default();
    assert!(billing.contains("BILLING_JSON"));
}

#[test]
fn test_d1_database_accepts_a_resource_id() {
    // product_db names databases by resource ID (NAM-202), as pane's does.
    let dir = temp_dir("d1-resource-id");
    write(&dir.join("d1.json"), "[]");
    let path = stub_bin(&dir, &[]);
    let out = run_guard(&dir, &path, &["d1-database", "jhr-db-p1-1c5nk0j4"], &[]);
    assert!(out.status.success(), "{}", stdout(&out));
    assert_eq!(wrangler_log(&dir).trim(), "d1 create jhr-db-p1-1c5nk0j4");
}
