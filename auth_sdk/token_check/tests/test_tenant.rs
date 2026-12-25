//! The `test-tenant` command, as a Playwright suite runs it: one process
//! serves the tenant, others sign for it through its folder. Needs
//! `openssl`, as `mise run ci` has.
#![cfg(feature = "test-identities")]
#![allow(clippy::unwrap_used)]

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Output, Stdio};

use auth_sdk_token_check::test_identities::TestTenant;

const AUDIENCE: &str = "https://manage.test.example/api";

fn dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("test-tenant-{name}-{}", std::process::id()));
    remove(&dir);
    dir
}

#[expect(clippy::disallowed_methods, reason = "clears a throwaway test folder")]
fn remove(dir: &Path) {
    let _ = std::fs::remove_dir_all(dir);
}

#[expect(
    clippy::disallowed_types,
    reason = "runs this crate's own test command"
)]
fn test_tenant(args: &[&str]) -> std::process::Command {
    let mut command = std::process::Command::new(env!("CARGO_BIN_EXE_test-tenant"));
    command.args(args);
    command
}

fn run(args: &[&str], dir: &Path) -> Output {
    test_tenant(args).arg("--dir").arg(dir).output().unwrap()
}

fn error(args: &[&str], dir: &Path) -> String {
    let out = run(args, dir);
    assert_eq!(out.status.code(), Some(1), "{args:?}: {out:?}");
    String::from_utf8(out.stderr).unwrap()
}

/// Stops the served tenant when the test ends, however it ends.
struct Served(Child);

impl Drop for Served {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn serve_says_its_issuer_and_token_signs_for_it() {
    let dir = dir("serve");
    let child = test_tenant(&["serve", "--port", "0"])
        .arg("--dir")
        .arg(&dir)
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut served = Served(child);
    let mut line = String::new();
    BufReader::new(served.0.stdout.take().unwrap())
        .read_line(&mut line)
        .unwrap();
    let said: serde_json::Value = serde_json::from_str(&line).unwrap();
    let tenant = TestTenant::open(&dir).unwrap();
    assert_eq!(said["issuer"], tenant.issuer());

    let out = run(
        &[
            "token",
            "--name",
            "ada",
            "--audience",
            AUDIENCE,
            "--permission",
            "manage:x",
        ],
        &dir,
    );
    assert!(out.status.success(), "{out:?}");
    let token = String::from_utf8(out.stdout).unwrap();
    assert!(tenant.key().verifies(token.trim()).unwrap());
    remove(&dir);
}

#[test]
fn persona_refuses_an_app_that_is_not_on_this_machine() {
    let dir = dir("persona");
    TestTenant::start(&dir, 0).unwrap();
    let text = error(
        &[
            "persona",
            "--app",
            "https://blue-eel.jimhillr.com",
            "--audience",
            AUDIENCE,
            "--admin",
            "owner",
            "--persona",
            "guardian",
        ],
        &dir,
    );
    assert!(text.contains("PERF-201"), "{text}");
    remove(&dir);
}

#[test]
fn mistakes_say_what_is_wrong() {
    let dir = dir("mistakes");
    let no_tenant = ["token", "--name", "ada", "--audience", AUDIENCE];
    assert!(error(&no_tenant, &dir).contains("no test tenant in"));
    assert!(error(&["serve", "--port", "many"], &dir).contains("isn't a port"));
    assert!(error(&["fly"], &dir).contains("unknown command"));
    assert!(error(&["token", "name"], &dir).contains("unexpected \"name\""));

    TestTenant::start(&dir, 0).unwrap();
    assert!(error(&["token"], &dir).contains("--name is required"));
    remove(&dir);

    let out = test_tenant(&[]).output();
    let text = String::from_utf8(out.unwrap().stderr).unwrap();
    assert!(text.contains("usage: test-tenant serve"), "{text}");
}
