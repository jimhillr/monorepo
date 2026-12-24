//! `chores hooks` end to end: what blocks a commit, a push or a CI run, what
//! only warns, and what a push may skip. `mise` and the repo's scripts are
//! stubs that a marker file in a project turns red.

mod common;

use std::path::PathBuf;

use common::{Ran, Repo, stub};

/// Logs each call, then passes unless the project holds the marker file for
/// what it was asked to do.
const MISE: &str = r#"
[ "$1" = --version ] && exit 0
echo "$(basename "$PWD"): $* offline=${MISE_OFFLINE:-0} cost=${COST_PROJECTS:-} index=${GIT_INDEX_FILE:-none}" >>"$CALLS"
case "$*" in
  "run --quiet //:audit") [ ! -e fail-audit ] ;;
  "install --quiet")
    [ ! -e no-install ] && { [ ! -e no-network ] || [ "${MISE_OFFLINE:-0}" = 1 ]; } ;;
  "tasks info ci:check-tools") [ -e needs-tool ] ;;
  "run --quiet ci:check-tools") echo "dx is not installed"; exit 1 ;;
  "run ci") [ ! -e fail-ci ] ;;
  *) exit 9 ;;
esac
"#;

/// Prints the projects (folders with a mise.toml) of the paths on stdin, or
/// every project without `--files`.
const AFFECTED: &str = r#"
if [[ "$*" == *--files* ]]; then dirs=$(cut -d/ -f1); else dirs=$(ls); fi
for d in $(echo "$dirs" | sort -u); do [ -f "$d/mise.toml" ] && echo "\"$d\""; done |
  paste -sd, | sed 's/^/[/; s/$/]/' | grep . || echo '[]'
"#;

struct Hooks {
    repo: Repo,
    outside: tempfile::TempDir,
}

impl Hooks {
    /// A repo with the projects `app` and `lib` committed and checks that
    /// all pass.
    fn new() -> Self {
        let repo = Repo::new();
        let outside = tempfile::tempdir().unwrap();
        stub(&outside.path().join("bin"), "mise", MISE);
        repo.write("standards/scripts/affected.sh", AFFECTED);
        repo.write("standards/scripts/secrets-check.sh", "[ ! -e leaked-key ]");
        repo.write("standards/scripts/deps-check.sh", "cat >/dev/null");
        repo.write("standards/scripts/workflows-check.sh", "cat >/dev/null");
        for project in ["app", "lib"] {
            repo.write(&format!("{project}/mise.toml"), "");
            repo.write(&format!("{project}/main.txt"), "one");
        }
        repo.commit("start");
        Hooks { repo, outside }
    }

    fn log(&self) -> PathBuf {
        self.outside.path().join("calls")
    }

    /// Runs one stage with an empty call log.
    fn run(&self, args: &[&str]) -> Ran {
        std::fs::write(self.log(), "").unwrap();
        let path = format!(
            "{}:{}",
            self.outside.path().join("bin").display(),
            std::env::var("PATH").unwrap()
        );
        let mut command = self.repo.command(&["hooks"]);
        command
            .args(args)
            .env("PATH", path)
            .env("CALLS", self.log())
            .env_remove("MISE_OFFLINE")
            // Git sets this for a pre-commit hook.
            .env("GIT_INDEX_FILE", self.repo.root().join(".git/index"));
        command.output().unwrap().into()
    }

    fn calls(&self) -> String {
        std::fs::read_to_string(self.log()).unwrap()
    }

    fn ran_ci(&self, project: &str) -> bool {
        self.calls().contains(&format!("{project}: run ci "))
    }
}

#[test]
fn a_commit_runs_ci_only_in_the_projects_it_changes() {
    let hooks = Hooks::new();
    hooks.repo.write("app/main.txt", "two");
    hooks.repo.stage();
    let ran = hooks.run(&["pre-commit"]);
    assert!(ran.ok, "{}", ran.stderr);
    assert!(hooks.ran_ci("app"));
    assert!(!hooks.ran_ci("lib"));
    assert!(ran.stderr.contains("pre-commit: all checks passed"));
}

#[test]
fn child_checks_never_see_the_commits_own_git_variables() {
    // A test that makes its own git repo would otherwise write to this one.
    let hooks = Hooks::new();
    hooks.repo.write("app/main.txt", "two");
    hooks.repo.stage();
    assert!(hooks.run(&["pre-commit"]).ok);
    let calls = hooks.calls();
    assert!(calls.contains("//:audit"), "{calls}");
    assert!(
        calls.lines().all(|l| l.ends_with("index=none")),
        "GIT_INDEX_FILE leaked: {calls}"
    );
}

#[test]
fn a_failing_check_blocks_the_commit_and_is_named() {
    for (marker, name) in [
        ("leaked-key", "secrets"),
        ("fail-audit", "//:audit"),
        ("app/fail-ci", "app"),
    ] {
        let hooks = Hooks::new();
        hooks.repo.write("app/main.txt", "two");
        hooks.repo.write(marker, "");
        hooks.repo.stage();
        let ran = hooks.run(&["pre-commit"]);
        assert!(!ran.ok, "{marker} let the commit through");
        let failed = format!("hooks: FAILED: {name}\n");
        assert!(ran.stderr.contains(&failed), "{marker}: {}", ran.stderr);
    }
}

#[test]
fn one_failure_does_not_hide_the_next() {
    let hooks = Hooks::new();
    hooks.repo.write("leaked-key", "");
    hooks.repo.write("app/fail-ci", "");
    hooks.repo.write("lib/main.txt", "two");
    hooks.repo.stage();
    let ran = hooks.run(&["pre-commit"]);
    assert!(!ran.ok);
    assert!(
        ran.stderr.contains("FAILED: secrets app\n"),
        "{}",
        ran.stderr
    );
    assert!(hooks.ran_ci("lib"));
}

#[test]
fn dependency_and_workflow_findings_only_warn() {
    let hooks = Hooks::new();
    for script in ["deps-check", "workflows-check"] {
        let path = format!("standards/scripts/{script}.sh");
        hooks.repo.write(&path, "cat >/dev/null; exit 1");
    }
    hooks.repo.write("app/main.txt", "two");
    hooks.repo.stage();
    let ran = hooks.run(&["pre-commit"]);
    assert!(ran.ok, "{}", ran.stderr);
}

#[test]
fn a_broken_agent_skill_blocks_the_commit_that_changes_it() {
    let hooks = Hooks::new();
    hooks
        .repo
        .write(".agents/skills/tidy/SKILL.md", "no front matter");
    hooks.repo.stage();
    let ran = hooks.run(&["pre-commit"]);
    assert!(!ran.ok);
    assert!(ran.stderr.contains("FAILED: skills\n"), "{}", ran.stderr);
}

#[test]
fn a_push_skips_only_what_passed_for_the_same_files() {
    let hooks = Hooks::new();
    let base = hooks.repo.git(&["rev-parse", "HEAD"]);
    hooks.repo.write("app/main.txt", "two");
    hooks.repo.stage();
    assert!(hooks.run(&["pre-commit"]).ok);
    hooks.repo.commit("change app");

    let ran = hooks.run(&["pre-push", "--base", &base]);
    assert!(ran.ok, "{}", ran.stderr);
    assert!(
        ran.stderr.contains("app: ci already passed"),
        "{}",
        ran.stderr
    );
    assert!(!hooks.ran_ci("app"));

    // New content was never checked, so the push checks it.
    hooks.repo.write("app/main.txt", "three");
    hooks.repo.commit("change app again, hooks skipped");
    assert!(hooks.run(&["pre-push", "--base", &base]).ok);
    assert!(hooks.ran_ci("app"));
}

#[test]
fn a_commit_with_unstaged_edits_earns_no_skip() {
    // CI ran on the folder, which isn't what the commit holds.
    let hooks = Hooks::new();
    let base = hooks.repo.git(&["rev-parse", "HEAD"]);
    hooks.repo.write("app/main.txt", "two");
    hooks.repo.stage();
    hooks
        .repo
        .write("app/main.txt", "two, fixed but not staged");
    assert!(hooks.run(&["pre-commit"]).ok);
    hooks.repo.git(&["commit", "--quiet", "-m", "change app"]);
    assert!(hooks.run(&["pre-push", "--base", &base]).ok);
    assert!(hooks.ran_ci("app"));
}

#[test]
fn a_failed_project_is_checked_again_on_push() {
    let hooks = Hooks::new();
    let base = hooks.repo.git(&["rev-parse", "HEAD"]);
    hooks.repo.write("app/fail-ci", "");
    hooks.repo.stage();
    assert!(!hooks.run(&["pre-commit"]).ok);
    hooks.repo.commit("pushed past the hook");
    assert!(!hooks.run(&["pre-push", "--base", &base]).ok);
    assert!(hooks.ran_ci("app"));
}

#[test]
fn a_missing_tool_skips_a_project_here_but_never_in_ci() {
    let hooks = Hooks::new();
    let base = hooks.repo.git(&["rev-parse", "HEAD"]);
    hooks.repo.write("app/needs-tool", "");
    hooks.repo.commit("app needs a tool");

    let ran = hooks.run(&["pre-push", "--base", &base]);
    assert!(ran.ok, "{}", ran.stderr);
    assert!(!hooks.ran_ci("app"));
    assert!(ran.stderr.contains("dx is not installed"), "{}", ran.stderr);
    assert!(ran.stderr.contains("Say so in the PR"), "{}", ran.stderr);

    assert!(hooks.run(&["ci", "--base", &base]).ok);
    assert!(hooks.ran_ci("app"));
}

#[test]
fn a_failed_tool_install_falls_back_here_but_fails_ci() {
    for (marker, offline) in [("no-network", "offline=0"), ("no-install", "offline=1")] {
        let hooks = Hooks::new();
        let base = hooks.repo.git(&["rev-parse", "HEAD"]);
        hooks.repo.write(&format!("app/{marker}"), "");
        hooks.repo.commit("app can't install");

        let ran = hooks.run(&["pre-push", "--base", &base]);
        assert!(ran.ok, "{marker}: {}", ran.stderr);
        let ci = format!("app: run ci {offline}");
        assert!(hooks.calls().contains(&ci), "{marker}: {}", hooks.calls());

        let ran = hooks.run(&["ci", "--base", &base]);
        assert!(!ran.ok, "{marker}: CI passed without its tools");
        assert!(!hooks.ran_ci("app"));
    }
}

#[test]
fn ci_with_an_empty_base_checks_every_project() {
    let hooks = Hooks::new();
    let ran = hooks.run(&["ci", "--base", ""]);
    assert!(ran.ok, "{}", ran.stderr);
    assert!(hooks.ran_ci("app") && hooks.ran_ci("lib"));
    assert!(ran.stderr.contains("scanning for secrets (history)"));
    assert!(hooks.calls().contains("cost=app,lib"), "{}", hooks.calls());
}

#[test]
fn a_merge_commit_is_checked_against_the_side_it_merges() {
    let hooks = Hooks::new();
    hooks.repo.git(&["checkout", "--quiet", "-b", "side"]);
    hooks.repo.write("app/main.txt", "side");
    hooks.repo.commit("side");
    hooks.repo.git(&["checkout", "--quiet", "main"]);
    hooks.repo.write("lib/main.txt", "main");
    hooks.repo.commit("main");
    hooks
        .repo
        .git(&["merge", "--quiet", "--no-commit", "--no-ff", "side"]);
    let ran = hooks.run(&["pre-commit"]);
    assert!(ran.ok, "{}", ran.stderr);
    assert!(ran.stderr.contains("merge in progress"));
    assert!(hooks.ran_ci("lib"));
    assert!(!hooks.ran_ci("app"));
}

#[test]
fn nothing_passes_without_mise() {
    let hooks = Hooks::new();
    let mut command = hooks.repo.command(&["hooks", "pre-commit"]);
    command.env("PATH", hooks.outside.path());
    let ran = Ran::from(command.output().unwrap());
    assert!(!ran.ok);
    assert!(
        ran.stderr.contains("mise is not installed"),
        "{}",
        ran.stderr
    );
}
