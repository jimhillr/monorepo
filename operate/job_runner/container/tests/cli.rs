//! The `job-runner` program itself: its exit codes and what it prints, with
//! no network beyond a closed port on this machine.
#![allow(clippy::unwrap_used)]

use std::process::Output;

#[expect(clippy::disallowed_types, reason = "runs this crate's own program")]
fn job_runner(args: &[&str]) -> Output {
    std::process::Command::new(env!("CARGO_BIN_EXE_job-runner"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn version_names_the_program() {
    let out = job_runner(&["--version"]);
    assert!(out.status.success(), "{out:?}");
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.starts_with("job-runner "), "{text}");
}

#[test]
fn anything_else_prints_the_usage_and_fails() {
    for args in [&[][..], &["nonsense"], &["serve", "--port", "1"], &["run"]] {
        let out = job_runner(args);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        let text = String::from_utf8(out.stderr).unwrap();
        assert!(text.contains("usage: job-runner serve"), "{text}");
    }
}

#[test]
fn an_address_it_cannot_listen_on_is_a_failure() {
    let out = job_runner(&["serve", "--listen", "not-an-address"]);
    assert_eq!(out.status.code(), Some(1));
    let text = String::from_utf8(out.stderr).unwrap();
    assert!(text.contains("couldn't listen on not-an-address"), "{text}");
}

#[test]
fn run_prints_the_log_of_a_step_that_could_not_run() {
    let closed = "https://127.0.0.1:9/x.git";
    let failed = job_runner(&["run", closed, "main"]);
    assert!(!failed.status.success());
    let log = String::from_utf8(failed.stdout).unwrap();
    assert!(log.contains("checkout failed"), "{log}");

    let refused = job_runner(&["run", closed, "main", "sh"]);
    assert!(!refused.status.success());
    let log = String::from_utf8(refused.stdout).unwrap();
    assert!(log.contains("refused"), "{log}");
}

/// Started as `git`, it is only the stand-in gitleaks reads history from.
#[test]
#[expect(
    clippy::disallowed_types,
    clippy::disallowed_methods,
    reason = "links and runs this crate's own program in a throwaway folder"
)]
fn started_as_git_it_prints_the_patch_and_nothing_else() {
    let dir = std::env::temp_dir().join(format!("job-runner-as-git-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let git = dir.join("git");
    std::os::unix::fs::symlink(env!("CARGO_BIN_EXE_job-runner"), &git).unwrap();
    let run = |args: &[&str]| {
        let mut git = std::process::Command::new(&git);
        git.args(args).current_dir(&dir).output().unwrap()
    };
    let missing = run(&["-C", ".", "log", "-p"]);
    assert!(!missing.status.success() && !missing.stderr.is_empty());
    std::fs::write(dir.join("history.patch"), "commit 1\n").unwrap();
    let printed = run(&["-C", ".", "log", "-p", "-U0"]);
    assert!(printed.status.success());
    assert_eq!(printed.stdout, b"commit 1\n");
    for args in [&["ls-remote"][..], &["--version"], &["serve"], &[]] {
        let out = run(args);
        assert!(!out.status.success() && out.stdout.is_empty(), "{args:?}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}
