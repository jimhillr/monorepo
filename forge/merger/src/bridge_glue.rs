//! The bridge on Workers (`crate::bridge` has the rules): every five
//! minutes, on the coordinator's minute cron, it reads a few open GitHub pull
//! requests and takes at most one step for one of them, so each run stays
//! well inside 50 subrequests and the hourly write budget.

use serde_json::{Value, json};
use worker::{Env, Method, Result, console_log};

use crate::bridge::{self, GlMr, Step};
use crate::coord::Seen;
use crate::coord_glue::{GitLab, github_change, rotate};
use crate::github_glue::Hub;

/// Pull requests read closely per run (about 7 GitHub calls each).
const READ_PER_RUN: usize = 3;

fn s<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or("")
}

/// A branch name as one GitLab path segment.
fn enc(name: &str) -> String {
    name.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                char::from(b).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// Open, non-draft pull requests into main from this repository's own
/// branches (a fork's branch can't be on GitLab).
async fn pulls(hub: &mut Hub, repo: &str) -> Result<Vec<Value>> {
    let all = hub
        .get("pulls?state=open&base=main&sort=created&direction=asc&per_page=100")
        .await?;
    Ok(all
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter(|p| p.get("draft") != Some(&Value::Bool(true)))
        .filter(|p| p.pointer("/head/repo/full_name").and_then(Value::as_str) == Some(repo))
        .collect())
}

/// What GitLab has for the branch: its MRs, the branch head when no MR is
/// open, and whether the open MR carries the pull request's head.
async fn gitlab_view(
    gl: &mut GitLab,
    branch: &str,
    seen: &Seen,
) -> Result<(Vec<GlMr>, Option<String>, bool)> {
    let raw = gl
        .list(&format!(
            "merge_requests?source_branch={}&target_branch=main&state=all&per_page=20",
            enc(branch)
        ))
        .await?;
    let mrs: Vec<GlMr> = raw
        .into_iter()
        .filter_map(|m| serde_json::from_value(m).ok())
        .collect();
    let open: Vec<&GlMr> = mrs.iter().filter(|m| m.state == "opened").collect();
    let head = if open.is_empty() {
        gl.get(&format!("repository/branches/{}", enc(branch)))
            .await
            .ok()
            .and_then(|b| {
                b.pointer("/commit/id")
                    .and_then(Value::as_str)
                    .map(str::to_string)
            })
    } else {
        None
    };
    let carries = match open.as_slice() {
        [m] if m.sha == seen.head_sha => true,
        [m] => {
            let versions = gl
                .list(&format!("merge_requests/{}/versions", m.iid))
                .await?;
            crate::decide::github_ci_heads(&versions, &m.sha, 3).contains(&seen.head_sha)
        }
        _ => false,
    };
    Ok((mrs, head, carries))
}

/// Take one step (one GitLab write, or a GitHub comment and close).
async fn act(
    hub: &mut Hub,
    gl: &mut GitLab,
    p: &Value,
    seen: &Seen,
    mrs: &[GlMr],
    step: Step,
) -> Result<()> {
    let number = p.get("number").and_then(Value::as_u64).unwrap_or(0);
    let branch = p.pointer("/head/ref").and_then(Value::as_str).unwrap_or("");
    match step {
        Step::Wait(_) => {}
        Step::Create => {
            let body = json!({
                "source_branch": branch,
                "target_branch": "main",
                "title": format!("Draft: {}", seen.title),
                "description": format!("{}\n\n{}", s(p, "body"), bridge::marker(&seen.url)),
                "labels": bridge::LABEL,
                "squash": true,
                "remove_source_branch": true,
            });
            gl.write(Method::Post, "merge_requests", Some(&body))
                .await?;
        }
        Step::MarkReady(iid) => {
            let body = json!({ "title": seen.title });
            gl.write(Method::Put, &format!("merge_requests/{iid}"), Some(&body))
                .await?;
        }
        Step::Rebase(iid) => {
            gl.write(
                Method::Put,
                &format!("merge_requests/{iid}/rebase?skip_ci=true"),
                None,
            )
            .await?;
        }
        Step::Merge { iid, sha } => {
            let Some(m) = mrs.iter().find(|m| m.iid == iid) else {
                return Ok(());
            };
            let body = json!({
                "sha": sha,
                "squash": true,
                "squash_commit_message": bridge::message(seen, m),
                "should_remove_source_branch": true,
            });
            gl.write(
                Method::Put,
                &format!("merge_requests/{iid}/merge"),
                Some(&body),
            )
            .await?;
        }
        Step::Close { sha, mr_url } => {
            let note = json!({ "body": format!(
                "Landed on main as {sha} through GitLab ({mr_url}). GitLab mirrors main here, so both forges have the same commit.\n\n---\n_Generated by the jimhillr-gate merger_"
            ) });
            hub.write(Method::Post, &format!("issues/{number}/comments"), &note)
                .await?;
            hub.write(
                Method::Patch,
                &format!("pulls/{number}"),
                &json!({ "state": "closed" }),
            )
            .await?;
        }
    }
    Ok(())
}

pub async fn run(env: &Env, minute: u64) -> Result<()> {
    if !crate::github_glue::enabled(env) {
        return Ok(());
    }
    let dry = env.var("DRY_RUN").map_or(true, |v| v.to_string() != "0");
    let mut hub = Hub::sign_in_with(
        env,
        json!({"contents": "read", "pull_requests": "write",
            "checks": "read", "metadata": "read"}),
    )
    .await?;
    let repo = env
        .var("GITHUB_REPO")
        .map_or_else(|_| "jimhillr/monorepo".into(), |v| v.to_string());
    let pulls = pulls(&mut hub, &repo).await?;
    let mut gl = GitLab::new(env)?;
    let mut policy = None;
    let mut collaborators = None;
    let turn = usize::try_from(minute / 5).unwrap_or(0) * 2;
    for p in rotate(&pulls, turn, READ_PER_RUN) {
        let number = p.get("number").and_then(Value::as_u64).unwrap_or(0);
        let branch = p.pointer("/head/ref").and_then(Value::as_str).unwrap_or("");
        let seen = match github_change(&mut hub, &mut policy, &mut collaborators, &p).await {
            Ok(x) => x,
            Err(e) => {
                console_log!("bridge #{number}: {e}");
                continue;
            }
        };
        // Nobody approved it: nothing to land or close, and no GitLab calls.
        if seen.approvals.is_empty() {
            console_log!("bridge #{number}: wait (no counted approval on the head)");
            continue;
        }
        let (mrs, head, carries) = gitlab_view(&mut gl, branch, &seen).await?;
        let step = bridge::next(&seen, &mrs, head.as_deref(), carries);
        if let Step::Wait(why) = &step {
            console_log!("bridge #{number}: wait ({why})");
            continue;
        }
        console_log!("bridge #{number}: {step:?} (dry={dry})");
        if !dry {
            act(&mut hub, &mut gl, &p, &seen, &mrs, step).await?;
        }
        // One step per run keeps landings in order.
        return Ok(());
    }
    Ok(())
}
