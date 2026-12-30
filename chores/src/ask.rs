//! `chores creds change ask <branch>`: whether Jim may be asked about a
//! change right now (operate decision 0004, point 10). It reads the change,
//! its reviews and its checks through the relay and looks for its landing
//! commit on main, so nobody asks him about one he already approved or that
//! already landed. Exit 0: ask. Exit 1: don't, and the reasons are printed.
//! Exit 2: the relay couldn't say, so don't ask yet either.

use std::process::{Command, ExitCode};

use anyhow::{Context, Result, bail};
use serde_json::Value;

use crate::creds::{secrets_key, secrets_url};
use crate::relay::{call, change_path, check_branch, fetch_url, gate_path};

/// The GitHub check that sums up CI, which the merge gate requires
/// (`REQUIRED_CHECK` in `forge/merger/src/hub.rs`).
const CI_RESULT: &str = "CI result";

/// Whether to ask: `reasons` not to (empty means ask), and `notes` to pass
/// on with the ask.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Verdict {
    pub reasons: Vec<String>,
    pub notes: Vec<String>,
}

fn names(v: &Value) -> String {
    let list = v.as_array().map_or(&[][..], Vec::as_slice);
    let names: Vec<&str> = list.iter().filter_map(Value::as_str).collect();
    names.join(", ")
}

/// Whether the merge gate's record of the head (`GET /gate?head=`) says its
/// checks passed. The gate knows which cancelled runs a newer run replaced
/// (`forge/merger/src/hub.rs`); the relay's list of checks doesn't.
pub fn gate_green(forge: &str, gate: &Value) -> bool {
    gate["queue_entry"]["seen"][forge]["checks_ok"] == true
}

/// Why the head's checks aren't green, by the merge gate's rule: every
/// check finished and passed, and CI's own result is a success. `None` when
/// they are green. A cancelled check doesn't count once the gate itself says
/// the head is green (`gate_green`).
pub fn not_green(forge: &str, checks: &Value, gate_green: bool) -> Option<String> {
    let list = checks.as_array().map_or(&[][..], Vec::as_slice);
    let field = |c: &Value, k: &str| c[k].as_str().unwrap_or_default().to_string();
    let bad: Vec<String> = list
        .iter()
        .filter_map(|c| {
            let (name, ended) = (field(c, "name"), field(c, "conclusion"));
            if c["status"] != "completed" {
                return Some(format!("{name} hasn't finished"));
            }
            let passed = matches!(ended.as_str(), "success" | "neutral" | "skipped")
                || (gate_green && ended == "cancelled");
            (!passed).then(|| format!("{name} ended {ended}"))
        })
        .collect();
    if !bad.is_empty() {
        return Some(format!("its checks aren't green: {}", bad.join("; ")));
    }
    let passed = list
        .iter()
        .any(|c| c["conclusion"] == "success" && (forge != "github" || c["name"] == CI_RESULT));
    // A change of documents only gets no CI (forge decision 0024); the gate
    // knows, and says the head is green.
    (!passed && !gate_green)
        .then(|| "its checks aren't green: CI hasn't passed on the head commit yet".into())
}

/// The verdict from the relay's four answers and the commit on main that
/// landed the change, if any. A change that landed or closed gives only
/// that reason: nothing else about it matters any more.
pub fn verdict(
    change: &Value,
    reviews: &Value,
    checks: &Value,
    gate: &Value,
    landed: Option<&str>,
) -> Verdict {
    let mut v = Verdict::default();
    let state = change["state"].as_str().unwrap_or_default();
    if let Some(sha) = landed {
        v.reasons
            .push(format!("it already landed on main as {sha}"));
    } else if state == "merged" {
        v.reasons.push("it already landed".into());
    } else if state != "open" {
        v.reasons
            .push(format!("it isn't open (its state is {state:?})"));
    }
    if !v.reasons.is_empty() {
        return v;
    }
    if change["draft"] != false {
        v.reasons.push("it is a draft".into());
    }
    let approved = names(&reviews["approved_by"]);
    if !approved.is_empty() {
        v.reasons.push(format!(
            "{approved} already approved its head commit, so the gate lands it"
        ));
    }
    let forge = change["forge"].as_str().unwrap_or_default();
    v.reasons
        .extend(not_green(forge, checks, gate_green(forge, gate)));
    let older = names(&reviews["approved_older_head"]);
    if !older.is_empty() {
        v.notes.push(format!(
            "{older} approved an older commit: say it needs a fresh approval, and why"
        ));
    }
    let wants_changes = names(&reviews["changes_requested_by"]);
    if !wants_changes.is_empty() {
        v.notes.push(format!(
            "{wants_changes} asked for changes: say what you changed"
        ));
    }
    v
}

/// The commit in `git log --format='%h %(trailers:...)'` output whose
/// `Merge-request:` trailer is exactly `url`.
pub fn landing_commit(log: &str, url: &str) -> Option<String> {
    log.lines().find_map(|l| {
        let (sha, trailers) = l.split_once(' ')?;
        trailers
            .split(' ')
            .any(|t| t == url)
            .then(|| sha.to_string())
    })
}

/// Fetches main through the relay and looks for the change's landing
/// commit. The gate writes the change's URL in a `Merge-request:` trailer.
/// The forge's own state isn't enough: changes that landed before
/// 2026-12-23 04:57 UTC (#1958) read closed there, not merged.
fn landed_on_main(url: &str) -> Result<Option<String>> {
    let mut fetch = Command::new("git");
    fetch.args(["fetch", "--quiet", &fetch_url(&secrets_url()), "main"]);
    if let Some(key) = secrets_key()? {
        // GIT_CONFIG_* keeps the key off argv, where `ps` could see it.
        fetch
            .env("GIT_CONFIG_COUNT", "1")
            .env("GIT_CONFIG_KEY_0", "http.extraHeader")
            .env("GIT_CONFIG_VALUE_0", format!("Authorization: Bearer {key}"));
    }
    if !fetch.status().context("running git fetch")?.success() {
        bail!("git fetch of main failed");
    }
    let log = Command::new("git")
        .args(["log", "FETCH_HEAD", "--fixed-strings", "--grep", url])
        .arg("--format=%h %(trailers:key=Merge-request,valueonly,separator=%x20)")
        .output()
        .context("running git log")?;
    if !log.status.success() {
        bail!("git log of main failed");
    }
    Ok(landing_commit(&String::from_utf8_lossy(&log.stdout), url))
}

/// Reads the change, prints the verdict and gives the exit code.
pub fn run(branch: &str) -> Result<ExitCode> {
    check_branch(branch)?;
    let change = call("GET", &change_path(branch, ""), None)?;
    let url = change["url"].as_str().unwrap_or_default();
    if url.is_empty() {
        bail!("the relay gave no URL for {branch}'s change");
    }
    let landed = landed_on_main(url);
    let missed = landed
        .as_ref()
        .err()
        .map(|e| format!("couldn't check main: {e:#}"));
    let landed = landed.ok().flatten();
    // A change that is over needs no more reads.
    let (reviews, checks, gate) = if landed.is_none() && change["state"] == "open" {
        (
            call("GET", &change_path(branch, "/reviews"), None)?,
            call("GET", &change_path(branch, "/checks"), None)?,
            // Without the gate's record the checks alone decide, as strictly.
            gate_path(&change)
                .and_then(|p| call("GET", &p, None).ok())
                .unwrap_or_default(),
        )
    } else {
        (Value::Null, Value::Null, Value::Null)
    };
    let mut v = verdict(
        &change,
        &reviews,
        &checks["checks"],
        &gate,
        landed.as_deref(),
    );
    v.notes.extend(missed);
    let ask = v.reasons.is_empty();
    println!("{}: {url}", if ask { "ask" } else { "don't ask" });
    for r in &v.reasons {
        println!("- {r}");
    }
    for n in &v.notes {
        println!("note: {n}");
    }
    Ok(if ask {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn change(state: &str, draft: bool) -> Value {
        json!({"forge": "github", "number": 7, "state": state, "draft": draft, "head_sha": "h"})
    }

    fn check(name: &str, status: &str, conclusion: &str) -> Value {
        json!({"name": name, "status": status, "conclusion": conclusion})
    }

    fn green() -> Value {
        json!([
            check(CI_RESULT, "completed", "success"),
            check("evals", "completed", "skipped")
        ])
    }

    #[test]
    fn asks_about_an_open_green_unapproved_change() {
        let v = verdict(
            &change("open", false),
            &json!({"approved_by": []}),
            &green(),
            &Value::Null,
            None,
        );
        assert_eq!(v, Verdict::default());
    }

    #[test]
    fn never_asks_about_one_already_approved() {
        let r = json!({"approved_by": ["jimhillr"]});
        let v = verdict(&change("open", false), &r, &green(), &Value::Null, None);
        assert_eq!(v.reasons.len(), 1);
        assert!(v.reasons[0].contains("jimhillr already approved"));
    }

    #[test]
    fn a_landed_or_closed_change_gives_only_that_reason() {
        let none = Value::Null;
        // Landed before the forge showed Merged: it reads closed.
        let v = verdict(
            &change("closed", false),
            &none,
            &none,
            &none,
            Some("abc1234"),
        );
        assert_eq!(v.reasons, ["it already landed on main as abc1234"]);
        let v = verdict(&change("merged", false), &none, &none, &none, None);
        assert_eq!(v.reasons, ["it already landed"]);
        for state in ["closed", ""] {
            let v = verdict(&change(state, true), &none, &none, &none, None);
            assert_eq!(v.reasons.len(), 1);
            assert!(v.reasons[0].contains("isn't open"));
        }
    }

    #[test]
    fn a_draft_with_red_checks_names_both() {
        let checks = json!([check("ci", "completed", "failure")]);
        let v = verdict(
            &change("open", true),
            &Value::Null,
            &checks,
            &Value::Null,
            None,
        );
        assert_eq!(v.reasons.len(), 2);
        assert!(v.reasons[1].contains("ci ended failure"));
    }

    #[test]
    fn an_older_approval_or_a_request_for_changes_is_only_a_note() {
        let r = json!({"approved_older_head": ["jimhillr"], "changes_requested_by": ["ann"]});
        let v = verdict(&change("open", false), &r, &green(), &Value::Null, None);
        assert!(v.reasons.is_empty());
        assert!(v.notes[0].contains("fresh approval"));
        assert!(v.notes[1].contains("ann asked for changes"));
    }

    #[test]
    fn green_needs_every_check_done_and_ci_passed() {
        assert_eq!(not_green("github", &green(), false), None);
        let running = json!([
            check(CI_RESULT, "completed", "success"),
            check("ci", "queued", "")
        ]);
        assert!(
            not_green("github", &running, false).is_some_and(|w| w.contains("ci hasn't finished"))
        );
        let skipped = json!([check(CI_RESULT, "completed", "skipped")]);
        assert!(not_green("github", &skipped, false).is_some());
        assert!(not_green("github", &json!([]), false).is_some());
        assert!(not_green("github", &Value::Null, false).is_some());
        // Documents only: no CI runs, and the gate says so.
        assert_eq!(not_green("github", &json!([]), true), None);
        assert_eq!(not_green("github", &skipped, true), None);
        assert!(not_green("github", &running, true).is_some());
        // GitLab answers one check, the pipeline.
        let pipeline = |c: &str| json!([check("pipeline", "completed", c)]);
        assert_eq!(not_green("gitlab", &pipeline("success"), false), None);
        assert!(not_green("gitlab", &pipeline("canceled"), false).is_some());
        assert!(not_green("gitlab", &pipeline("skipped"), false).is_some());
    }

    /// Pull request 2280: a cancelled twin run left a matrix entry behind.
    #[test]
    fn a_cancelled_leftover_is_green_when_the_gate_says_so() {
        let gate = |ok: bool| json!({"queue_entry": {"seen": {"github": {"checks_ok": ok}}}});
        assert!(gate_green("github", &gate(true)));
        assert!(!gate_green("github", &gate(false)));
        assert!(!gate_green("github", &json!({"queue_entry": null})));
        let left = |ended: &str| {
            json!([
                check(CI_RESULT, "completed", "success"),
                check("ci / ci (${{ matrix.project }})", "completed", ended)
            ])
        };
        assert!(not_green("github", &left("cancelled"), false).is_some());
        assert_eq!(not_green("github", &left("cancelled"), true), None);
        // The gate reads every few minutes, so a newer failure still counts.
        assert!(not_green("github", &left("failure"), true).is_some());
    }

    #[test]
    fn the_landing_commit_carries_the_exact_url() {
        let log = "aaa https://f/pull/199\nbbb https://f/pull/18 https://f/pull/19\nccc \n";
        assert_eq!(
            landing_commit(log, "https://f/pull/19").as_deref(),
            Some("bbb")
        );
        assert_eq!(landing_commit(log, "https://f/pull/1"), None);
        assert_eq!(landing_commit("", "https://f/pull/19"), None);
    }
}
