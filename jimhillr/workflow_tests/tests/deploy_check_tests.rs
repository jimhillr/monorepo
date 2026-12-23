//! Tests for standards/scripts/deploy-check.sh, which decides whether a CI/CD
//! run deploys a project: never over a newer live commit, and never putting
//! a deploy off for more than 30 minutes because newer commits keep landing.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use workflow_tests::get_repo_root;

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args(args)
        .current_dir(dir)
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@example.invalid")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@example.invalid")
        .output()
        .unwrap_or_else(|e| panic!("git {args:?}: {e}"));
    assert!(
        out.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn write(path: PathBuf, content: &str) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap_or_else(|e| panic!("mkdir: {e}"));
    }
    fs::write(&path, content).unwrap_or_else(|e| panic!("write {}: {e}", path.display()));
}

/// A repo with projects `app`, `site` (affected by `app`), `other` and
/// `snap` (deploys on every push), pushed
/// to a bare `origin`. Returns the clone and the first commit.
fn setup() -> (PathBuf, String) {
    let n = COUNTER.fetch_add(1, Ordering::SeqCst);
    let base = std::env::temp_dir().join(format!("deploy-check-{}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    let origin = base.join("origin.git");
    let work = base.join("work");
    fs::create_dir_all(&work).unwrap_or_else(|e| panic!("mkdir: {e}"));
    git(
        &base,
        &["init", "--quiet", "--bare", "-b", "main", "origin.git"],
    );
    git(&work, &["init", "--quiet", "-b", "main"]);

    let scripts = get_repo_root().join("standards/scripts");
    for script in ["affected.sh", "deploy-check.sh"] {
        let content = fs::read_to_string(scripts.join(script))
            .unwrap_or_else(|e| panic!("read {script}: {e}"));
        write(work.join("standards/scripts").join(script), &content);
    }
    write(work.join("mise.toml"), "monorepo_root = true\n");
    write(
        work.join("app/mise.toml"),
        "includes = [\"../standards/tasks/cloudflare-worker.toml\"]\n",
    );
    write(work.join("app/wrangler.toml"), "name = \"jimhillr-app\"\n");
    write(work.join("site/mise.toml"), "# affected-by: ../app\n");
    write(work.join("other/mise.toml"), "# other\n");
    write(
        work.join("snap/mise.toml"),
        "# deploy-on-every-push: reads the whole repo\n",
    );
    git(&work, &["add", "-A"]);
    git(&work, &["commit", "--quiet", "-m", "first"]);
    git(
        &work,
        &[
            "remote",
            "add",
            "origin",
            origin.to_str().unwrap_or_default(),
        ],
    );
    git(&work, &["push", "--quiet", "origin", "main"]);
    let first = git(&work, &["rev-parse", "HEAD"]);
    (work, first)
}

/// Push a commit to origin's main that changes `file`, then check out `at`.
fn push_change(work: &Path, file: &str, at: &str) {
    git(work, &["checkout", "--quiet", "main"]);
    write(work.join(file), "changed\n");
    git(work, &["add", "-A"]);
    git(work, &["commit", "--quiet", "-m", "change"]);
    git(work, &["push", "--quiet", "origin", "main"]);
    git(work, &["checkout", "--quiet", "--detach", at]);
}

/// What the fake `curl` on the script's PATH answers.
#[derive(Default)]
struct Live {
    /// The body of `/version.json`; none is a failed request.
    version: Option<String>,
    /// The Cloudflare settings answer, body then status; with it the token
    /// is set, as in the deploy step.
    settings: Option<(String, u16)>,
}

impl Live {
    /// `commit` is live, deployed `minutes` ago.
    fn at(commit: &str, minutes: i64) -> Self {
        Self {
            version: Some(format!(
                r#"{{"commit":"{commit}","deployed_at":"{}"}}"#,
                ago(minutes)
            )),
            settings: None,
        }
    }
}

/// The time `minutes` ago, as `/version.json` writes it.
fn ago(minutes: i64) -> String {
    let out = Command::new("date")
        .args([
            "-u",
            "-d",
            &format!("{minutes} minutes ago"),
            "+%Y-%m-%dT%H:%M:%SZ",
        ])
        .output()
        .unwrap_or_else(|e| panic!("date: {e}"));
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// Ask with nothing readable at the live URL, but the token set: the deploy
/// step's question for a project whose live commit can't be told.
fn check(work: &Path, project: &str) -> (i32, String) {
    let live = Live {
        version: None,
        settings: Some(("{}".into(), 500)),
    };
    ask(work, &[project], &live)
}

fn ask(work: &Path, args: &[&str], live: &Live) -> (i32, String) {
    let bin = work.join("../bin");
    let answer = |file: &str, body: Option<String>| match body {
        Some(body) => {
            write(bin.join(file), &body);
            format!("cat \"$(dirname \"$0\")/{file}\"")
        }
        None => "exit 22".to_string(),
    };
    let version = answer("version", live.version.clone());
    let settings = answer(
        "settings",
        live.settings
            .as_ref()
            .map(|(body, status)| format!("{body}\n{status}")),
    );
    write(
        bin.join("curl"),
        &format!(
            "#!/usr/bin/env bash\ncase \"$*\" in\n  */version.json*) {version} ;;\n  \
             */workers/scripts/jimhillr-app/settings*) {settings} ;;\n  *) exit 6 ;;\nesac\n"
        ),
    );
    let chmod = Command::new("chmod")
        .arg("+x")
        .arg(bin.join("curl"))
        .status()
        .unwrap_or_else(|e| panic!("chmod: {e}"));
    assert!(chmod.success());

    let path = format!(
        "{}:{}",
        bin.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let mut cmd = Command::new("bash");
    cmd.arg("standards/scripts/deploy-check.sh")
        .args(args)
        .current_dir(work)
        .env("PATH", path)
        .env("DEPLOY_URL", "https://app.example.invalid")
        .env_remove("CLOUDFLARE_API_TOKEN")
        .env_remove("CLOUDFLARE_ACCOUNT_ID");
    if live.settings.is_some() {
        cmd.env("CLOUDFLARE_API_TOKEN", "test-token")
            .env("CLOUDFLARE_ACCOUNT_ID", "test-account");
    }
    let out = cmd
        .output()
        .unwrap_or_else(|e| panic!("run deploy-check.sh: {e}"));
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).to_string() + &String::from_utf8_lossy(&out.stderr),
    )
}

#[test]
fn test_deploys_when_head_is_the_tip_of_main() {
    let (work, _) = setup();
    let (code, out) = check(&work, "site");
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("tip of main"), "{out}");
}

#[test]
fn test_deploys_when_newer_commits_do_not_touch_the_project() {
    let (work, first) = setup();
    push_change(&work, "other/src.txt", &first);
    let (code, out) = check(&work, "site");
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("nothing newer changes site"), "{out}");
}

#[test]
fn test_skips_when_a_newer_commit_changes_the_project() {
    let (work, first) = setup();
    push_change(&work, "app/src.txt", &first);
    let (code, out) = check(&work, "app");
    assert_eq!(code, 3, "{out}");
    assert!(out.contains("skip:"), "{out}");
}

/// A newer commit that only changes a shared script doesn't deploy `site`
/// (its push run lists changed projects only), so this run must deploy it.
#[test]
fn test_deploys_when_a_newer_commit_only_changes_a_shared_script() {
    let (work, first) = setup();
    push_change(&work, "standards/scripts/other-release.sh", &first);
    let (code, out) = check(&work, "site");
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("nothing newer changes site"), "{out}");
}

#[test]
fn test_skips_when_a_newer_commit_changes_what_the_project_deploys() {
    let (work, first) = setup();
    push_change(&work, "app/src.txt", &first);
    let (code, out) = check(&work, "site");
    assert_eq!(code, 3, "site is affected by ../app: {out}");
}

#[test]
fn test_skips_a_commit_that_is_not_on_main() {
    let (work, first) = setup();
    git(&work, &["checkout", "--quiet", "--detach", &first]);
    write(work.join("other/branch.txt"), "branch\n");
    git(&work, &["add", "-A"]);
    git(&work, &["commit", "--quiet", "-m", "branch only"]);
    let (code, out) = check(&work, "other");
    assert_eq!(code, 3, "{out}");
    assert!(out.contains("not in the last"), "{out}");
}

#[test]
fn test_deploys_an_every_push_project_at_the_tip_of_main() {
    let (work, first) = setup();
    push_change(&work, "other/src.txt", &first);
    git(&work, &["checkout", "--quiet", "--detach", "origin/main"]);
    let (code, out) = check(&work, "snap");
    assert_eq!(code, 0, "{out}");
}

#[test]
fn test_skips_an_every_push_project_once_any_newer_commit_lands() {
    let (work, first) = setup();
    push_change(&work, "other/src.txt", &first);
    let (code, out) = check(&work, "snap");
    assert_eq!(code, 3, "every commit changes what snap shows: {out}");
    assert!(out.contains("deploys on every push"), "{out}");
}

/// 2026-12-22/23: every Bear Down live run stepped aside for a newer commit
/// whose own run was still queued, so nothing deployed for 7 hours. Each run
/// here finishes only after the next commit has landed.
#[test]
fn test_steady_landings_still_deploy_and_never_go_backwards() {
    let (work, first) = setup();
    let mut commits = vec![first.clone()];
    for n in 1..=6 {
        push_change(&work, &format!("app/src{n}.txt"), "main");
        commits.push(git(&work, &["rev-parse", "main"]));
    }
    // A run every 10 minutes, each with newer commits queued behind it.
    let (mut live, mut deployed_at) = (0, -40);
    let mut deploys = Vec::new();
    for run in 1..commits.len() - 1 {
        let now = 10 * i64::try_from(run).unwrap_or_default();
        git(&work, &["checkout", "--quiet", "--detach", &commits[run]]);
        let (code, out) = ask(
            &work,
            &["app"],
            &Live::at(&commits[live], now - deployed_at),
        );
        if code == 0 {
            assert!(run > live, "went backwards: {out}");
            (live, deployed_at) = (run, now);
            deploys.push(run);
        } else {
            assert_eq!(code, 3, "{out}");
        }
    }
    assert_eq!(deploys, [1, 4], "one deploy at least every 30 minutes");
}

#[test]
fn test_steps_aside_for_a_newer_commit_after_a_recent_deploy() {
    let (work, first) = setup();
    push_change(&work, "app/a.txt", "main");
    let second = git(&work, &["rev-parse", "main"]);
    push_change(&work, "app/b.txt", &second);
    let (code, out) = ask(&work, &["app"], &Live::at(&first, 5));
    assert_eq!(code, 3, "{out}");
    let (code, out) = ask(&work, &["app"], &Live::at(&first, 31));
    assert_eq!(code, 0, "{out}");
}

#[test]
fn test_never_deploys_over_a_newer_live_commit() {
    let (work, first) = setup();
    push_change(&work, "app/src.txt", "main");
    let newer = git(&work, &["rev-parse", "main"]);
    git(&work, &["checkout", "--quiet", "--detach", &first]);
    let live = Live::at(&newer, 600);
    for args in [&["app"][..], &["--last-look", "app"], &["snap"], &["other"]] {
        let (code, out) = ask(&work, args, &live);
        assert_eq!(code, 3, "{args:?}: {out}");
        assert!(out.contains("is live for"), "{args:?}: {out}");
    }
}

/// Right before the upload the run already has its turn: a commit that
/// landed while it built doesn't send it away.
#[test]
fn test_the_last_look_only_checks_what_is_live() {
    let (work, first) = setup();
    push_change(&work, "app/a.txt", "main");
    let second = git(&work, &["rev-parse", "main"]);
    push_change(&work, "app/b.txt", &second);
    let (code, out) = ask(&work, &["--last-look", "app"], &Live::at(&first, 5));
    assert_eq!(code, 0, "{out}");
}

#[test]
fn test_the_commit_already_live_steps_aside_for_a_newer_one() {
    let (work, first) = setup();
    push_change(&work, "app/src.txt", &first);
    let (code, out) = ask(&work, &["app"], &Live::at(&first, 600));
    assert_eq!(code, 3, "{out}");
}

/// A live commit too old for the fetched history, or one that never landed
/// (a break-glass deploy), is not a newer commit of main.
#[test]
fn test_a_live_commit_outside_the_history_is_not_newer() {
    let (work, first) = setup();
    push_change(&work, "app/src.txt", &first);
    let unknown = "a".repeat(40);
    let (code, out) = ask(&work, &["app"], &Live::at(&unknown, 600));
    assert_eq!(code, 0, "{out}");
}

#[test]
fn test_an_every_push_project_deploys_once_its_live_version_is_old() {
    let (work, first) = setup();
    push_change(&work, "other/a.txt", "main");
    let second = git(&work, &["rev-parse", "main"]);
    push_change(&work, "other/b.txt", &second);
    let (code, out) = ask(&work, &["snap"], &Live::at(&first, 45));
    assert_eq!(code, 0, "{out}");
}

/// Pane is behind Cloudflare Access: without the token the answer waits for
/// the deploy step, which reads the Worker's own vars.
#[test]
fn test_a_live_version_behind_sign_in_is_read_from_the_worker() {
    let (work, first) = setup();
    push_change(&work, "app/a.txt", "main");
    let second = git(&work, &["rev-parse", "main"]);
    push_change(&work, "app/b.txt", "main");
    let third = git(&work, &["rev-parse", "main"]);
    git(&work, &["checkout", "--quiet", "--detach", &second]);
    let sign_in = Some("<html>Sign in</html>".to_string());

    let (code, out) = ask(
        &work,
        &["app"],
        &Live {
            version: sign_in.clone(),
            settings: None,
        },
    );
    assert_eq!(code, 4, "{out}");
    assert!(out.contains("undecided"), "{out}");

    let vars = |commit: &str, minutes| {
        format!(
            r#"{{"result":{{"bindings":[{{"name":"A_KEY","type":"secret_text"}},
            {{"name":"DEPLOY_COMMIT","type":"plain_text","text":"{commit}"}},
            {{"name":"DEPLOY_TIME","type":"plain_text","text":"{}"}}]}}}}"#,
            ago(minutes)
        )
    };
    for (body, status, want) in [
        (vars(&first, 45), 200, 0),
        (vars(&first, 5), 200, 3),
        (vars(&third, 45), 200, 3),
        ("{}".to_string(), 404, 0), // no such Worker yet: its first deploy
        ("{}".to_string(), 500, 3), // can't tell, so never risk going back
    ] {
        let live = Live {
            version: sign_in.clone(),
            settings: Some((body, status)),
        };
        let (code, out) = ask(&work, &["app"], &live);
        assert_eq!(code, want, "{status}: {out}");
    }
}

fn affected(work: &Path, args: &[&str], base: &str) -> String {
    let out = Command::new("bash")
        .arg("standards/scripts/affected.sh")
        .args(args)
        .arg(base)
        .current_dir(work)
        .env_remove("AFFECTED_DEPLOY")
        .env_remove("AFFECTED_CHANGED_ONLY")
        .output()
        .unwrap_or_else(|e| panic!("run affected.sh: {e}"));
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

#[test]
fn test_deploy_runs_always_list_every_push_projects() {
    let (work, first) = setup();
    push_change(&work, "other/src.txt", "main");
    assert_eq!(affected(&work, &[], &first), r#"["other"]"#);
    assert_eq!(
        affected(&work, &["--deploy"], &first),
        r#"["other","snap"]"#
    );
}
