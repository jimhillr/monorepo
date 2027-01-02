//! Secret management relay's client (forge decision 0014). Agent sessions push
//! `claude/*` branches and open, edit, comment on and read their changes
//! through secret management, which holds every forge token and picks the forge
//! for each branch. The session needs no token: in the cloud environment
//! the network secret adds the agent key to every request to secret management.
//!
//! - `chores creds push`: `git push <secret management>/git/push/<branch>.git`,
//!   after sending the branch's Git LFS objects ([`relay_lfs`]).
//! - `chores creds delete`: the same URL with a delete refspec.
//! - `chores creds pr`: `POST /changes`.
//! - `chores creds change status|checks|reviews|update|comment`:
//!   `/changes/<branch>`. `status` puts the change, its checks and who
//!   approved it in one answer, so a thread never asks Jim to approve a
//!   change he already approved, and `gate`, what the merge gate knows
//!   about its head (why it holds it).
//! - `chores creds change ask`: whether to ask Jim about it now (`ask.rs`).

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::time::Duration;

use anyhow::{Context, Result, bail};
use clap::Subcommand;

use crate::creds::{secrets_key, secrets_url, split_status};
use crate::relay_lfs;

/// The URL a branch is pushed to, through secret management.
pub fn push_url(base: &str, branch: &str) -> String {
    format!("{}/git/push/{branch}.git", base.trim_end_matches('/'))
}

/// GitLab's own copy of a branch whose change is on GitHub. The relay sends
/// each push there itself; git pushed here sends whatever that copy lacks.
pub fn copy_url(base: &str, branch: &str) -> String {
    format!("{}/git/copy/{branch}.git", base.trim_end_matches('/'))
}

/// The `git` arguments that bring GitLab's copy to the head just pushed.
/// Nothing is sent when it is there already.
pub fn copy_args(url: &str, branch: &str, named: bool) -> Vec<String> {
    let from = if named {
        format!("refs/heads/{branch}")
    } else {
        "HEAD".to_string()
    };
    let refspec = format!("+{from}:refs/heads/{branch}");
    ["push", "--quiet", "--no-verify", "-o", "ci.skip", url]
        .into_iter()
        .map(str::to_string)
        .chain([refspec])
        .collect()
}

/// The URL a clone or fetch goes through, from whichever forge is up.
pub fn fetch_url(base: &str) -> String {
    format!("{}/git/monorepo.git", base.trim_end_matches('/'))
}

/// Only `claude/*` branches go through the relay; secret management refuses the rest.
pub fn check_branch(branch: &str) -> Result<()> {
    if !branch.starts_with("claude/") || branch.len() <= "claude/".len() {
        bail!("the relay pushes only claude/* branches, not {branch:?}");
    }
    Ok(())
}

/// The `git` arguments for a relayed push (or a delete). The agent key, if
/// the session holds one, goes in an `http.extraHeader` from the
/// environment, never on argv.
/// A named branch pushes itself, not whatever is checked out: on 2026-12-06
/// naming four branches from one checkout set three open changes to the same
/// commit.
pub fn push_args(url: &str, branch: &str, delete: bool, named: bool) -> Vec<String> {
    let refspec = if delete {
        format!(":refs/heads/{branch}")
    } else if named {
        format!("refs/heads/{branch}:refs/heads/{branch}")
    } else {
        format!("HEAD:refs/heads/{branch}")
    };
    vec!["push".into(), "--quiet".into(), url.to_string(), refspec]
}

/// Whether nothing but documents changed, so PR CI, which scans for secrets,
/// may not run (forge decision 0024). Wider than the gate's list on purpose:
/// a scan too many costs a second.
fn only_documents(changed: &str) -> bool {
    let mut files = changed.lines().filter(|l| !l.is_empty()).peekable();
    files.peek().is_some()
        && files.all(|f| {
            Path::new(f)
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("md"))
        })
}

/// SEC-001 before a push of documents only: no CI scans them later, so here a
/// missing gitleaks is an error, as it is in CI.
fn scan_documents(root: &Path, rev: &str) -> Result<()> {
    let git = |args: &[&str]| -> Result<String> {
        let out = Command::new("git").current_dir(root).args(args).output()?;
        if !out.status.success() {
            bail!(
                "git {} failed; run `git fetch origin main` and push again: {}",
                args.join(" "),
                String::from_utf8_lossy(&out.stderr).trim()
            );
        }
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
    };
    let base = git(&["merge-base", "origin/main", rev])?;
    // A moved file counts under both names.
    let changed = git(&["diff", "--name-only", "--no-renames", &base, rev])?;
    if !only_documents(&changed) {
        return Ok(());
    }
    let ok = Command::new(root.join("standards/scripts/secrets-check.sh"))
        .current_dir(root)
        .args(["range", &base, rev])
        .env("CI", "1")
        .status()
        .context("running secrets-check.sh")?
        .success();
    if !ok {
        bail!(
            "not pushed: this change is documents only, so no CI scans it for secrets, and the scan here failed (above)"
        );
    }
    println!("relay: documents only, scanned for secrets");
    Ok(())
}

fn git_push(root: &Path, branch: &str, delete: bool, named: bool) -> Result<bool> {
    check_branch(branch)?;
    let base = secrets_url();
    let url = push_url(&base, branch);
    let key = secrets_key()?;
    if !delete {
        // A named branch pushes itself, so its objects are read from it.
        let rev = if named {
            format!("refs/heads/{branch}")
        } else {
            "HEAD".to_string()
        };
        scan_documents(root, &rev)?;
        if !relay_lfs::push(root, &rev, &relay_lfs::lfs_url(&base), key.as_deref())? {
            eprintln!(
                "relay: the LFS store didn't take the branch's big files, so the branch isn't pushed"
            );
            return Ok(false);
        }
    }
    let args = push_args(&url, branch, delete, named);
    let pushed = run_push(root, args, key.as_deref())?;
    if pushed && !delete {
        // The relay's own copy fails when GitLab never got a commit this
        // push builds on: a branch older than the copies, or GitLab down at
        // the last push. The push itself is done, so this only warns.
        let args = copy_args(&copy_url(&base, branch), branch, named);
        if run_push(root, args, key.as_deref())? {
            println!("relay: GitLab has the same head");
        } else {
            eprintln!("relay: pushed, but GitLab has no copy; a big change can't land without it");
        }
    }
    Ok(pushed)
}

fn run_push(root: &Path, args: Vec<String>, key: Option<&str>) -> Result<bool> {
    let mut cmd = Command::new("git");
    cmd.current_dir(root).args(args);
    // The branch's LFS objects are in the store already; the hook would
    // ask for all of main's too (relay_lfs).
    cmd.env("GIT_LFS_SKIP_PUSH", "1");
    if let Some(key) = key {
        cmd.envs(relay_lfs::config_env(&[(
            "http.extraHeader".into(),
            format!("Authorization: Bearer {key}"),
        )]));
    }
    Ok(cmd.status().context("running git push")?.success())
}

/// Refuses a named branch this clone doesn't have, before anything is sent.
fn check_local(root: &Path, branch: &str) -> Result<()> {
    let known = Command::new("git")
        .current_dir(root)
        .args(["show-ref", "--verify", "--quiet"])
        .arg(format!("refs/heads/{branch}"))
        .status()
        .context("running git show-ref")?
        .success();
    if !known {
        bail!("not pushed: there is no local branch {branch}; `git branch` lists yours");
    }
    Ok(())
}

/// Push a branch through the relay. Secret management sends it to the forge it
/// chose for the branch on its first push.
pub fn push(root: &Path, branch: &str, named: bool) -> Result<bool> {
    if named {
        check_local(root, branch)?;
    }
    let ok = git_push(root, branch, false, named)?;
    println!("relay: {}", if ok { "pushed" } else { "FAILED" });
    Ok(ok)
}

/// Delete a branch through the relay.
pub fn delete(root: &Path, branch: &str) -> Result<bool> {
    let ok = git_push(root, branch, true, true)?;
    println!("relay: {}", if ok { "deleted" } else { "FAILED" });
    Ok(ok)
}

/// The curl config for one `/changes` call, sent on stdin so no key is on
/// argv.
pub fn curl_config(method: &str, url: &str, key: Option<&str>, body: Option<&str>) -> String {
    let q = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
    let auth = key.map_or(String::new(), |k| {
        format!("header = \"Authorization: Bearer {}\"\n", q(k))
    });
    let data = body.map_or(String::new(), |b| {
        format!(
            "header = \"Content-Type: application/json\"\ndata = \"{}\"\n",
            q(b)
        )
    });
    format!(
        "url = \"{}\"\nrequest = \"{method}\"\nsilent\nshow-error\n{auth}{data}write-out = \"\\n%{{http_code}}\"\n",
        q(url)
    )
}

/// The `/changes` path for a branch, with an optional suffix.
pub fn change_path(branch: &str, suffix: &str) -> String {
    format!("/changes/{branch}{suffix}")
}

pub(crate) fn call(
    method: &str,
    path: &str,
    body: Option<&serde_json::Value>,
) -> Result<serde_json::Value> {
    let url = format!("{}{path}", secrets_url());
    let body = body.map(serde_json::Value::to_string);
    let mut child = Command::new("curl")
        .args(["-K", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .context("running curl")?;
    if let Some(mut stdin) = child.stdin.take() {
        let key = secrets_key()?;
        stdin.write_all(curl_config(method, &url, key.as_deref(), body.as_deref()).as_bytes())?;
    }
    let out = child.wait_with_output()?;
    let (text, status) = split_status(&String::from_utf8_lossy(&out.stdout));
    let v: serde_json::Value = serde_json::from_str(&text).unwrap_or_default();
    if !(200..300).contains(&status) {
        let why = v["error"].as_str().unwrap_or("no answer");
        bail!("secret management answered {status}: {why}");
    }
    Ok(v)
}

/// Open the branch's change (a draft unless `ready`), or find the open one.
/// Prints its URL.
pub fn open(branch: &str, title: &str, body: &str, ready: bool) -> Result<String> {
    check_branch(branch)?;
    let v = call(
        "POST",
        "/changes",
        Some(&serde_json::json!({
            "branch": branch,
            "title": title,
            "body": body,
            "draft": !ready,
        })),
    )?;
    Ok(v["url"].as_str().unwrap_or_default().to_string())
}

/// The forge a branch's change is on, or `None` while it has none or the
/// relay can't say.
pub fn forge_of(branch: &str) -> Option<String> {
    check_branch(branch).ok()?;
    let change = call("GET", &change_path(branch, ""), None).ok()?;
    change["forge"].as_str().map(str::to_string)
}

#[derive(Subcommand)]
pub enum ChangeAction {
    /// Whether Jim may be asked about this change now: exit 1, saying why,
    /// when it already landed, is closed, a draft, not green or already
    /// approved on its head commit. Run it right before any ask about one.
    Ask { branch: String },
    /// The branch's change (forge, number, URL, state, draft flag, head),
    /// its head's checks, its approvals and what the merge gate knows
    /// about its head (`gate`: why it holds it), in one answer.
    Status { branch: String },
    /// The checks on the change's head commit.
    Checks { branch: String },
    /// The change's reviews and who approved its current head.
    Reviews { branch: String },
    /// Edit the title or description, move to draft or ready, or close it.
    /// `--ready` first waits for the draft's own CI run to end, two minutes
    /// at most, so the two runs don't cancel each other.
    Update {
        branch: String,
        #[arg(long)]
        title: Option<String>,
        /// The new description, from a file (`chores pr-body --out`).
        #[arg(long)]
        body_file: Option<PathBuf>,
        #[arg(long, conflicts_with = "ready")]
        draft: bool,
        #[arg(long)]
        ready: bool,
        /// Close it without merging.
        #[arg(long)]
        close: bool,
    },
    /// Add a comment, from a file.
    Comment {
        branch: String,
        #[arg(long)]
        body_file: PathBuf,
    },
}

/// The `PATCH /changes/<branch>` body for an update.
pub fn edit_body(
    title: Option<String>,
    body: Option<String>,
    draft: bool,
    ready: bool,
    close: bool,
) -> serde_json::Value {
    let mut m = serde_json::Map::new();
    if let Some(t) = title {
        m.insert("title".into(), t.into());
    }
    if let Some(b) = body {
        m.insert("body".into(), b.into());
    }
    if draft || ready {
        m.insert("draft".into(), draft.into());
    }
    if close {
        m.insert("close".into(), true.into());
    }
    serde_json::Value::Object(m)
}

fn read(path: &Path) -> Result<String> {
    std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))
}

/// `status`: the change, then its checks and reviews (each answered from
/// the relay's webhook-fed record while it is fresh), and what the merge
/// gate knows about its head (`GET /gate?head=`, forge merger README
/// "Agents read the gate").
fn status(branch: &str) -> Result<serde_json::Value> {
    let change = call("GET", &change_path(branch, ""), None)?;
    let checks = call("GET", &change_path(branch, "/checks"), None);
    let reviews = call("GET", &change_path(branch, "/reviews"), None);
    let gate = gate_path(&change).map(|p| call("GET", &p, None));
    let mut v = merge_status(change, checks, reviews);
    add_gate(&mut v, gate);
    Ok(v)
}

/// The `/gate` path for the change's head, or `None` when the change has
/// no head (nothing for the gate to know).
pub fn gate_path(change: &serde_json::Value) -> Option<String> {
    let head = change["head_sha"].as_str().filter(|h| !h.is_empty())?;
    Some(format!("/gate?head={head}"))
}

/// Puts the gate's answer under `gate`, or names a failed read under
/// `errors`, like the other reads.
pub fn add_gate(v: &mut serde_json::Value, gate: Option<Result<serde_json::Value>>) {
    match gate {
        Some(Ok(g)) => v["gate"] = g,
        Some(Err(e)) => {
            let mut errors = v["errors"].as_array().cloned().unwrap_or_default();
            errors.push(format!("gate: {e}").into());
            v["errors"] = errors.into();
        }
        None => {}
    }
}

/// One answer from the three reads. The change's own fields stay at the
/// top level; a read that failed is named under `errors`, not fatal.
/// `landed` is true once the forge shows the change merged (the gate makes
/// a landed change show Merged, forge decision 0018).
pub fn merge_status(
    mut change: serde_json::Value,
    checks: Result<serde_json::Value>,
    reviews: Result<serde_json::Value>,
) -> serde_json::Value {
    let mut errors = Vec::new();
    change["landed"] = (change["state"] == "merged").into();
    match checks {
        Ok(v) => change["checks"] = v["checks"].clone(),
        Err(e) => errors.push(format!("checks: {e}")),
    }
    match reviews {
        Ok(v) => {
            for k in [
                "approved_by",
                "approved_older_head",
                "changes_requested_by",
                "reviews",
            ] {
                change[k] = v[k].clone();
            }
        }
        Err(e) => errors.push(format!("reviews: {e}")),
    }
    if !errors.is_empty() {
        change["errors"] = errors.into();
    }
    change
}

/// The checks still to finish, by name.
fn unfinished(checks: &serde_json::Value) -> Vec<&str> {
    let list = checks.as_array().map_or(&[][..], Vec::as_slice);
    list.iter()
        .filter(|c| c["status"] != "completed")
        .map(|c| c["name"].as_str().unwrap_or("a check"))
        .collect()
}

/// Waits, two minutes at most, until a draft's own CI run has ended. Marked
/// ready before that, its two runs cancel each other, and the cancelled one
/// can leave a check behind that only a new commit clears (pull requests
/// 2144 and 2231). A draft's run skips every job, so it ends in seconds.
fn settle(branch: &str) -> Result<()> {
    const PAUSE: Duration = Duration::from_secs(10);
    const LOOKS: u32 = 12;
    if call("GET", &change_path(branch, ""), None)?["draft"] != true {
        return Ok(());
    }
    for look in 1..=LOOKS {
        let v = call("GET", &change_path(branch, "/checks"), None)?;
        let none = v["checks"].as_array().is_none_or(Vec::is_empty);
        let left = unfinished(&v["checks"]);
        // None at all: the push may be too new, or it is documents only and
        // gets no CI (forge decision 0024), so look once more.
        if left.is_empty() && !(none && look == 1) {
            return Ok(());
        }
        if look == LOOKS {
            eprintln!(
                "relay: marking it ready though the draft's run hasn't ended: {}",
                left.join(", ")
            );
        } else {
            std::thread::sleep(PAUSE);
        }
    }
    Ok(())
}

pub fn run(action: ChangeAction) -> Result<ExitCode> {
    let v = match action {
        ChangeAction::Ask { branch } => return crate::ask::run(&branch),
        ChangeAction::Status { branch } => status(&branch)?,
        ChangeAction::Checks { branch } => call("GET", &change_path(&branch, "/checks"), None)?,
        ChangeAction::Reviews { branch } => call("GET", &change_path(&branch, "/reviews"), None)?,
        ChangeAction::Update {
            branch,
            title,
            body_file,
            draft,
            ready,
            close,
        } => {
            let body = body_file.as_deref().map(read).transpose()?;
            let edit = edit_body(title, body, draft, ready, close);
            if ready {
                // Only to avoid a mess: the change can be marked ready anyway.
                if let Err(e) = settle(&branch) {
                    eprintln!("relay: couldn't read the draft's checks: {e:#}");
                }
            }
            call("PATCH", &change_path(&branch, ""), Some(&edit))?
        }
        ChangeAction::Comment { branch, body_file } => {
            let body = serde_json::json!({ "body": read(&body_file)? });
            call("POST", &change_path(&branch, "/comments"), Some(&body))?
        }
    };
    println!("{}", serde_json::to_string_pretty(&v)?);
    Ok(ExitCode::SUCCESS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_documents_is_only_md_files() {
        assert!(only_documents("a/issues/x.md\nAGENTS.md\n"));
        assert!(!only_documents("a/x.md\na/x.rs"));
        assert!(!only_documents(".github/workflows/x.yml"));
        assert!(!only_documents(""));
    }

    #[test]
    fn status_asks_the_gate_about_the_head() {
        let change = serde_json::json!({"head_sha": "abc1234"});
        assert_eq!(gate_path(&change).as_deref(), Some("/gate?head=abc1234"));
        assert_eq!(gate_path(&serde_json::json!({"head_sha": ""})), None);
        let mut v = serde_json::json!({});
        add_gate(&mut v, Some(Ok(serde_json::json!({"queue_entry": null}))));
        assert_eq!(v["gate"]["queue_entry"], serde_json::Value::Null);
        add_gate(&mut v, Some(Err(anyhow::anyhow!("no answer"))));
        assert_eq!(v["errors"][0], "gate: no answer");
    }

    #[test]
    fn urls_name_the_branch() {
        assert_eq!(
            push_url("https://b.example/", "claude/x"),
            "https://b.example/git/push/claude/x.git"
        );
        assert_eq!(
            fetch_url("https://b.example"),
            "https://b.example/git/monorepo.git"
        );
    }

    #[test]
    fn the_copy_is_the_same_head_with_no_pipeline() {
        let url = copy_url("https://b.example/", "claude/x");
        assert_eq!(url, "https://b.example/git/copy/claude/x.git");
        let a = copy_args(&url, "claude/x", false).join(" ");
        assert_eq!(
            a,
            format!("push --quiet --no-verify -o ci.skip {url} +HEAD:refs/heads/claude/x")
        );
        let a = copy_args(&url, "claude/x", true);
        assert_eq!(
            a.last().map(String::as_str),
            Some("+refs/heads/claude/x:refs/heads/claude/x")
        );
    }

    #[test]
    fn only_claude_branches() {
        assert!(check_branch("claude/x").is_ok());
        assert!(check_branch("main").is_err());
        assert!(check_branch("claude/").is_err());
    }

    #[test]
    fn push_and_delete_refspecs() {
        let last = |a: Vec<String>| a.last().cloned().unwrap_or_default();
        assert_eq!(
            last(push_args("u", "claude/x", false, false)),
            "HEAD:refs/heads/claude/x"
        );
        assert_eq!(
            last(push_args("u", "claude/x", false, true)),
            "refs/heads/claude/x:refs/heads/claude/x"
        );
        let a = push_args("u", "claude/x", true, true);
        assert_eq!(a.last().map(String::as_str), Some(":refs/heads/claude/x"));
    }

    #[test]
    fn a_named_branch_must_exist_here() {
        let tmp = tempfile::tempdir().unwrap();
        let git = |args: &[&str]| {
            let mut c = Command::new("git");
            for k in ["GIT_DIR", "GIT_INDEX_FILE", "GIT_WORK_TREE"] {
                c.env_remove(k);
            }
            let id = ["-c", "user.name=a", "-c", "user.email=a@example.com"];
            assert!(
                c.current_dir(tmp.path())
                    .args(id)
                    .args(args)
                    .status()
                    .unwrap()
                    .success()
            );
        };
        git(&["init", "-q", "-b", "claude/here"]);
        git(&["commit", "-q", "--allow-empty", "-m", "a"]);
        assert!(check_local(tmp.path(), "claude/here").is_ok());
        let e = check_local(tmp.path(), "claude/gone")
            .unwrap_err()
            .to_string();
        assert!(e.contains("no local branch claude/gone"), "{e}");
    }

    #[test]
    fn a_drafts_run_has_ended_once_every_check_has() {
        let c = |name: &str, status: &str| serde_json::json!({"name": name, "status": status});
        let v = serde_json::json!([c("plan", "completed"), c("ci", "in_progress")]);
        assert_eq!(unfinished(&v), ["ci"]);
        assert!(unfinished(&serde_json::json!([c("ci", "completed")])).is_empty());
        assert!(unfinished(&serde_json::Value::Null).is_empty());
    }

    #[test]
    fn curl_config_keeps_the_key_and_body_quoted() {
        let c = curl_config(
            "PATCH",
            "https://b/changes/claude/x",
            Some("k\"1"),
            Some("{\"a\":1}"),
        );
        assert!(c.contains("request = \"PATCH\""));
        assert!(c.contains("Authorization: Bearer k\\\"1"));
        assert!(c.contains("data = \"{\\\"a\\\":1}\""));
        let c = curl_config("GET", "https://b/changes/claude/x", None, None);
        assert!(!c.contains("Authorization"));
        assert!(!c.contains("data ="));
    }

    #[test]
    fn edits_send_only_what_changes() {
        let e = edit_body(None, None, false, true, false);
        assert_eq!(e, serde_json::json!({ "draft": false }));
        let e = edit_body(Some("T".into()), None, false, false, true);
        assert_eq!(e, serde_json::json!({ "title": "T", "close": true }));
    }

    #[test]
    fn status_puts_checks_and_approvals_beside_the_change() {
        use serde_json::json;
        let change = json!({"number": 7, "state": "open", "head_sha": "h"});
        let checks = Ok(json!({"change": {}, "checks": [{"name": "CI result"}]}));
        let reviews = Ok(
            json!({"approved_by": ["jimhillr"], "approved_older_head": [],
            "changes_requested_by": [], "reviews": [], "change": {}}),
        );
        let v = merge_status(change.clone(), checks, reviews);
        assert_eq!(v["number"], 7);
        assert_eq!(v["landed"], false);
        assert_eq!(v["approved_by"][0], "jimhillr");
        assert_eq!(v["checks"][0]["name"], "CI result");
        assert!(v.get("errors").is_none());
        let merged = json!({"number": 7, "state": "merged"});
        let v = merge_status(merged, Err(anyhow::anyhow!("x")), Err(anyhow::anyhow!("y")));
        assert_eq!(v["landed"], true);
        assert_eq!(v["errors"].as_array().map(Vec::len), Some(2));
    }
}
