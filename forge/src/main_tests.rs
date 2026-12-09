//! The command line, end to end: hosts.toml, the GitLab adapter against a
//! fake API, and git against a local remote.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use serde_json::json;

use super::run;
use crate::fake_host::remote;
use crate::test_http::Server;

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir =
            std::env::temp_dir().join(format!("forge-main-test-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn args(list: &[&str]) -> Vec<std::ffi::OsString> {
    std::iter::once("forge")
        .chain(list.iter().copied())
        .map(Into::into)
        .collect()
}

fn hosts_file(dir: &Path, api: &str, kind: &str) -> PathBuf {
    std::fs::write(dir.join("ci.yml"), "stages: [test]\n").unwrap();
    let path = dir.join("hosts.toml");
    std::fs::write(
        &path,
        format!(
            r#"
[[host]]
name = "local"
kind = "{kind}"
api = "{api}/api/v4"
web = "file://{}"
project = "remote"
token_env = "PATH"
owners = ["owner"]
expected_ci = "ci.yml"
max_writes = 4
"#,
            dir.display()
        ),
    )
    .unwrap();
    path
}

/// A GitLab project set up the way decision 0001 wants, for `--push-only`.
fn gitlab(main_sha: String) -> impl Fn(&str, &str) -> (u16, String) + Send + Sync {
    move |_, path| {
        let rest = path.strip_prefix("/api/v4/projects/remote").unwrap_or(path);
        let body = match rest {
            "/protected_branches/main" => json!({
                "allow_force_push": false,
                "push_access_levels": [{"access_level": 40}],
                "merge_access_levels": [{"access_level": 40}],
            }),
            "/members/all?per_page=100" => {
                json!([{"username": "owner", "access_level": 50, "state": "active"}])
            }
            "" => json!({
                "permissions": {"project_access": {"access_level": 30}},
                "only_allow_merge_if_pipeline_succeeds": true,
                "ci_config_path": "",
                "merge_method": "ff",
                "squash_option": "always",
                "squash_commit_template": crate::gitlab::SQUASH_TEMPLATE,
            }),
            "/repository/branches/main" => json!({"commit": {"id": main_sha}}),
            "/repository/files/.gitlab-ci.yml/raw?ref=main" => {
                return (200, "stages: [test]\n".into());
            }
            _ => return (404, "{}".into()),
        };
        (200, body.to_string())
    }
}

fn head(bare: &Path) -> String {
    let out = std::process::Command::new("git")
        .current_dir(bare)
        .args(["rev-parse", "main"])
        .output()
        .unwrap();
    String::from_utf8_lossy(&out.stdout).trim().into()
}

#[test]
fn lists_the_hosts() {
    let dir = Scratch::new("hosts");
    let hosts = hosts_file(&dir.0, "http://x", "gitlab");
    let code = run(args(&["--hosts", hosts.to_str().unwrap(), "hosts"])).unwrap();
    assert_eq!(code, ExitCode::SUCCESS);
    // The shipped hosts file loads too.
    assert_eq!(run(args(&["hosts"])).unwrap(), ExitCode::SUCCESS);
}

#[test]
fn refuses_unknown_hosts_kinds_and_flags() {
    let dir = Scratch::new("refuse");
    let hosts = hosts_file(&dir.0, "http://x", "forgejo");
    let h = hosts.to_str().unwrap();
    let e = run(args(&["--hosts", h, "conformance", "--host", "local"])).unwrap_err();
    assert!(
        format!("{e:#}").contains("no adapter for host kind forgejo"),
        "{e:#}"
    );
    let e = run(args(&["--hosts", h, "conformance", "--host", "nope"])).unwrap_err();
    assert!(format!("{e:#}").contains("no host nope"), "{e:#}");
    let e = run(args(&["--hosts", h, "conformance"])).unwrap_err();
    assert!(e.downcast_ref::<clap::Error>().is_some());
    assert!(run(args(&["--hosts", "/no/such/hosts.toml", "hosts"])).is_err());
}

#[test]
fn push_only_passes_on_a_protected_gitlab_and_writes_the_report() {
    let dir = Scratch::new("pass");
    let bare = remote(&dir.0, true);
    let before = head(&bare);
    let server = Server::start(gitlab(before.clone()));
    let hosts = hosts_file(&dir.0, &server.base, "gitlab");
    let out = dir.0.join("report.json");
    let code = run(args(&[
        "--hosts",
        hosts.to_str().unwrap(),
        "conformance",
        "--host",
        "local",
        "--push-only",
        "--report",
        out.to_str().unwrap(),
    ]))
    .unwrap();
    assert_eq!(code, ExitCode::SUCCESS);
    assert_eq!(head(&bare), before);
    let report: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&out).unwrap()).unwrap();
    assert_eq!(report["host"], "local");
    assert_eq!(report["writes"].as_array().unwrap().len(), 2);
    // Read-only calls and no writes through the API: pushes are git's.
    assert!(server.seen().iter().all(|s| s.method == "GET"));
}

#[test]
fn push_only_fails_when_main_takes_the_push() {
    let dir = Scratch::new("fail");
    let bare = remote(&dir.0, false);
    let server = Server::start(gitlab(head(&bare)));
    let hosts = hosts_file(&dir.0, &server.base, "gitlab");
    let code = run(args(&[
        "--hosts",
        hosts.to_str().unwrap(),
        "conformance",
        "--host",
        "local",
        "--push-only",
    ]))
    .unwrap();
    assert_eq!(code, ExitCode::FAILURE);
}
