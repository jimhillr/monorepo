//! Secret management relay's client (forge decision 0014). Agent sessions push
//! `claude/*` branches and open, edit, comment on and read their changes
//! through secret management, which holds every forge token and picks the forge
//! for each branch. The session needs no token: in the cloud environment
//! the network secret adds the agent key to every request to secret management.
//!
//! - `chores creds push`: `git push <secret management>/git/push/<branch>.git`.
//! - `chores creds delete`: the same URL with a delete refspec.
//! - `chores creds pr`: `POST /changes`.
//! - `chores creds change status|checks|reviews|update|comment`:
//!   `/changes/<branch>`. `status` puts the change, its checks and who
//!   approved it in one answer, so a thread never asks Jim to approve a
//!   change he already approved, and `gate`, what the merge gate knows
//!   about its head (why it holds it).
//! - `chores creds change own|events`: `POST /changes/<branch>/owner` and
//!   `GET /events`, the thread events that tell the owning thread its
//!   change was approved, landed or closed (secrets/service README).

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{Context, Result, bail};
use clap::Subcommand;

use crate::creds::{secrets_key, secrets_url, split_status};

/// The URL a branch is pushed to, through secret management.
pub fn push_url(base: &str, branch: &str) -> String {
    format!("{}/git/push/{branch}.git", base.trim_end_matches('/'))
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
/// A named branch pushes itself, not whatever is checked out
/// (chores/issues/creds-push-named-branch.md).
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

fn git_push(root: &Path, branch: &str, delete: bool, named: bool) -> Result<bool> {
    check_branch(branch)?;
    let url = push_url(&secrets_url(), branch);
    let mut cmd = Command::new("git");
    cmd.current_dir(root)
        .args(push_args(&url, branch, delete, named));
    // The relay doesn't serve Git LFS yet (secrets/issues/relay-lfs.md), and
    // the objects already on main are on both forges.
    cmd.env("GIT_LFS_SKIP_PUSH", "1");
    if let Some(key) = secrets_key()? {
        // GIT_CONFIG_* keeps the key off argv, where `ps` could see it.
        cmd.env("GIT_CONFIG_COUNT", "1")
            .env("GIT_CONFIG_KEY_0", "http.extraHeader")
            .env("GIT_CONFIG_VALUE_0", format!("Authorization: Bearer {key}"));
    }
    Ok(cmd.status().context("running git push")?.success())
}

/// Push a branch through the relay. Secret management sends it to the forge it
/// chose for the branch on its first push.
pub fn push(root: &Path, branch: &str, named: bool) -> Result<bool> {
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

/// This Claude Code session's id as `send_message` names it: the cloud
/// sets `CLAUDE_CODE_REMOTE_SESSION_ID` to `cse_<id>`, and the session is
/// `session_<id>`.
pub fn session_id(remote: Option<&str>) -> Option<String> {
    let id = remote?.trim().strip_prefix("cse_")?;
    (!id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric()))
        .then(|| format!("session_{id}"))
}

fn this_session() -> Option<String> {
    session_id(
        std::env::var("CLAUDE_CODE_REMOTE_SESSION_ID")
            .ok()
            .as_deref(),
    )
}

/// The `POST /changes/<branch>/owner` body, or `None` with nothing to send.
pub fn owner_body(session: Option<String>, thread: Option<String>) -> Option<serde_json::Value> {
    let session = session.unwrap_or_default();
    let thread = thread.unwrap_or_default();
    if session.is_empty() && thread.is_empty() {
        return None;
    }
    Some(serde_json::json!({ "session": session, "thread": thread }))
}

/// Records which session and project thread own the branch, so secret
/// management pushes its approve, land and close events to them
/// (secrets/service README "Thread events"). The session is this one
/// unless given.
pub fn own(
    branch: &str,
    session: Option<String>,
    thread: Option<String>,
) -> Result<serde_json::Value> {
    check_branch(branch)?;
    let Some(body) = owner_body(session.or_else(this_session), thread) else {
        bail!(
            "no session to record: pass --thread or --session (CLAUDE_CODE_REMOTE_SESSION_ID is unset)"
        );
    };
    call("POST", &change_path(branch, "/owner"), Some(&body))
}

/// The `/events` path: thread events after `since` (Unix ms).
pub fn events_path(since: Option<u64>) -> String {
    match since {
        Some(s) => format!("/events?since={s}"),
        None => "/events".to_string(),
    }
}

#[derive(Subcommand)]
pub enum ChangeAction {
    /// The branch's change (forge, number, URL, state, draft flag, head),
    /// its head's checks, its approvals and what the merge gate knows
    /// about its head (`gate`: why it holds it), in one answer.
    Status { branch: String },
    /// The checks on the change's head commit.
    Checks { branch: String },
    /// The change's reviews and who approved its current head.
    Reviews { branch: String },
    /// Edit the title or description, move to draft or ready, or close it.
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
    /// Record this session (and the project thread, `--thread cmsg_...`)
    /// as the branch's owner, so its approve, land and close events reach
    /// them. `creds pr` does this for you.
    Own {
        branch: String,
        /// The project thread's id (`cmsg_...`).
        #[arg(long)]
        thread: Option<String>,
        /// Another session than this one (`session_...`).
        #[arg(long)]
        session: Option<String>,
    },
    /// Recent approve, land and close events on `claude/*` changes, from
    /// the forge webhooks (newest last), and whether they are pushed.
    Events {
        /// Only events after this time (Unix milliseconds).
        #[arg(long)]
        since: Option<u64>,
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

pub fn run(action: ChangeAction) -> Result<()> {
    let v = match action {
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
            call("PATCH", &change_path(&branch, ""), Some(&edit))?
        }
        ChangeAction::Comment { branch, body_file } => {
            let body = serde_json::json!({ "body": read(&body_file)? });
            call("POST", &change_path(&branch, "/comments"), Some(&body))?
        }
        ChangeAction::Own {
            branch,
            thread,
            session,
        } => own(&branch, session, thread)?,
        ChangeAction::Events { since } => call("GET", &events_path(since), None)?,
    };
    println!("{}", serde_json::to_string_pretty(&v)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn session_ids_come_from_the_cloud_id() {
        assert_eq!(
            session_id(Some("cse_012EWF9ci8")),
            Some("session_012EWF9ci8".to_string())
        );
        assert_eq!(session_id(Some("cse_")), None);
        assert_eq!(session_id(Some("cse_a b")), None);
        assert_eq!(session_id(Some("7a2c0c6b")), None);
        assert_eq!(session_id(None), None);
    }

    #[test]
    fn owner_bodies_need_something_to_send() {
        assert_eq!(owner_body(None, None), None);
        let b = owner_body(None, Some("cmsg_1".into()));
        assert_eq!(b.map(|v| v["thread"].clone()), Some("cmsg_1".into()));
        assert_eq!(events_path(Some(5)), "/events?since=5");
        assert_eq!(events_path(None), "/events");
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
