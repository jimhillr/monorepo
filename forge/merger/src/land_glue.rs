//! The coordinator lands a lease itself on Workers (forge decision 0007):
//! takes the lease, fetches the head's history, builds the commit, pushes it
//! to main on each forge over git's HTTP protocol, and reports. The rules
//! are in [`crate::land`]; this file only talks to the forges.
//!
//! On when `COORD_LIVE` and `COORD_PUSH` are both `1`, on the minute cron
//! every fifth minute (`land_due`), with its own 50 subrequests: about 7 for
//! a landing (lease, GitHub token, fetch, two pushes, report), up to 4 more
//! when a forge is missing objects.

use serde_json::{Value, json};
use worker::{Env, Fetch, Headers, Method, Request, RequestInit, Result, console_log};

use crate::coord::{Lease, LeaseKind, RUNNERS, Report, SELF_RUNNER};
use crate::coord_glue::call_do;
use crate::fetch::{Ask, fetch_request, parse_fetch, unpack};
use crate::github_glue::Hub;
use crate::land::{
    AGENT, Base, Outcome, WALK_DEPTH, base, basic_auth, landing_commit, objects, outcome, summary,
    update,
};
use crate::wire::{Object, Update, hex, parse_id, parse_report, push_request};

fn err(e: impl std::fmt::Display) -> worker::Error {
    worker::Error::RustError(e.to_string())
}

/// Whether this minute is the landing's (the bridge has `minute % 5 == 2`).
#[must_use]
pub fn land_due(minute: u64) -> bool {
    minute % 5 == 4
}

/// One forge's git remote.
struct Remote {
    forge: String,
    url: String,
    auth: String,
}

impl Remote {
    async fn post(&self, service: &str, body: Vec<u8>, v2: bool) -> Result<Vec<u8>> {
        let h = Headers::new();
        h.set("Authorization", &self.auth)?;
        h.set("User-Agent", AGENT)?;
        h.set("Content-Type", &format!("application/x-{service}-request"))?;
        h.set("Accept", &format!("application/x-{service}-result"))?;
        if v2 {
            h.set("Git-Protocol", "version=2")?;
        }
        let mut init = RequestInit::new();
        init.with_method(Method::Post);
        init.with_headers(h);
        let bytes = worker::js_sys::Uint8Array::from(body.as_slice());
        init.with_body(Some(bytes.into()));
        let req = Request::new_with_init(&format!("{}/{service}", self.url), &init)?;
        let mut r = Fetch::Request(req).send().await?;
        let code = r.status_code();
        let out = r.bytes().await?;
        if code == 429 {
            return Err(err(format!(
                "{} rate-limited the push or fetch",
                self.forge
            )));
        }
        if !(200..300).contains(&code) && service == "git-upload-pack" {
            return Err(err(format!(
                "{} fetch: {code} {}",
                self.forge,
                String::from_utf8_lossy(&out[..out.len().min(200)])
            )));
        }
        // A refused push (403 with text) reads as a bad report: Failed.
        Ok(out)
    }

    async fn fetch(&self, ask: &Ask<'_>) -> Result<Vec<Object>> {
        let body = fetch_request(ask, AGENT).map_err(err)?;
        let answer = self.post("git-upload-pack", body, true).await?;
        let pack = parse_fetch(&answer).map_err(err)?;
        unpack(&pack).map_err(err)
    }

    async fn push(&self, u: &Update, objects: &[Object]) -> Result<Outcome> {
        let body = push_request(std::slice::from_ref(u), objects, AGENT).map_err(err)?;
        let answer = self.post("git-receive-pack", body, false).await?;
        Ok(outcome(&parse_report(&answer), u))
    }
}

/// Every forge's remote, in runner order. GitHub gets a one-hour
/// contents-write token from the gate App, which main's ruleset lets push;
/// GitLab the merger's Maintainer token.
async fn remotes(env: &Env) -> Result<Vec<Remote>> {
    let var = |k: &str, d: &str| env.var(k).map_or_else(|_| d.into(), |v| v.to_string());
    let mut out = vec![];
    for forge in RUNNERS {
        let r = if forge == "github" {
            if !crate::github_glue::enabled(env) {
                continue;
            }
            let hub =
                Hub::sign_in_with(env, json!({"contents": "write", "metadata": "read"})).await?;
            Remote {
                forge: forge.into(),
                url: format!(
                    "https://github.com/{}.git",
                    var("GITHUB_REPO", "jimhillr/monorepo")
                ),
                auth: basic_auth("x-access-token", hub.token()),
            }
        } else {
            Remote {
                forge: forge.into(),
                url: format!(
                    "https://gitlab.com/{}.git",
                    var("GITLAB_PROJECT_PATH", "jim.hill.r/monorepo")
                ),
                auth: basic_auth("oauth2", &env.secret("MERGE_TOKEN")?.to_string()),
            }
        };
        out.push(r);
    }
    Ok(out)
}

/// One landing run: take a lease if there is one for the coordinator, land
/// or catch up, and report. A run that can't reach any forge reports
/// nothing, so the lease runs out and a later run tries again.
pub async fn run(env: &Env) -> Result<()> {
    let mut r = call_do(
        env,
        Method::Post,
        "/lease",
        Some(&json!({ "runner": SELF_RUNNER })),
    )
    .await?;
    let v: Value = r.json().await?;
    let Some(lease) = v.get("lease").filter(|l| !l.is_null()) else {
        return Ok(());
    };
    let lease: Lease = serde_json::from_value(lease.clone()).map_err(err)?;
    let remotes = remotes(env).await?;
    let report = match lease.kind {
        LeaseKind::Land => land(&lease, &remotes).await?,
        LeaseKind::CatchUp => catch_up(&lease, &remotes).await?,
    };
    let Some(report) = report else {
        console_log!(
            "land: lease {} not finished; it runs out and is tried again",
            lease.lease_id
        );
        return Ok(());
    };
    console_log!("land: lease {} report {report:?}", lease.lease_id);
    let body = serde_json::to_value(&report).map_err(err)?;
    call_do(env, Method::Post, "/report", Some(&body)).await?;
    Ok(())
}

fn failed(lease: &Lease, why: String) -> Report {
    Report {
        lease_id: lease.lease_id,
        new_sha: None,
        forges: vec![],
        error: Some(why),
    }
}

async fn land(lease: &Lease, remotes: &[Remote]) -> Result<Option<Report>> {
    let head = parse_id(&lease.head_sha).map_err(err)?;
    let main = parse_id(&lease.main_sha).map_err(err)?;
    let in_lease: Vec<&Remote> = remotes
        .iter()
        .filter(|r| lease.forges.contains(&r.forge))
        .collect();
    // The head's history from the first forge that answers.
    let mut found = None;
    for r in &in_lease {
        let ask = Ask {
            wants: &[head],
            filter: Some("tree:0"),
            depth: Some(WALK_DEPTH),
            ..Ask::default()
        };
        match r.fetch(&ask).await {
            Ok(commits) => match base(&commits, &lease.head_sha, &lease.main_sha) {
                Base::NoHead => console_log!("land: {} has no {}", r.forge, lease.head_sha),
                b => {
                    found = Some(b);
                    break;
                }
            },
            Err(e) => console_log!("land: fetch from {} failed: {e}", r.forge),
        }
    }
    let tree = match found {
        Some(Base::OnMain { tree }) => tree,
        Some(Base::Moved) => {
            return Ok(Some(failed(
                lease,
                "main moved since this branch's base: update the branch onto main (the gate can't swap trees yet)".into(),
            )));
        }
        Some(Base::TooDeep) => {
            return Ok(Some(failed(
                lease,
                format!("the branch is more than {WALK_DEPTH} commits from main"),
            )));
        }
        Some(Base::NoHead) | None => return Ok(None),
    };
    let commit = landing_commit(lease, &tree).map_err(err)?;
    let new = hex(&commit.id());
    let u = update(&lease.main_sha, &new).map_err(err)?;
    let mut landed = vec![];
    let mut diverged = vec![];
    for r in &in_lease {
        let mut out = r.push(&u, std::slice::from_ref(&commit)).await;
        if let Ok(Outcome::Missing(why)) = &out {
            console_log!("land: {} is missing objects ({why}); sending them", r.forge);
            out = send_missing(r, &in_lease, &u, &commit, head, main).await;
        }
        match out {
            Ok(Outcome::Landed) => landed.push(r.forge.clone()),
            Ok(Outcome::Diverged(why)) => diverged.push(format!("{} ({why})", r.forge)),
            Ok(Outcome::Missing(why) | Outcome::Failed(why)) => {
                console_log!("land: push to {} failed: {why}", r.forge);
            }
            Err(e) => console_log!("land: push to {} failed: {e}", r.forge),
        }
    }
    Ok(summary(lease, new, landed, &diverged))
}

/// Fetches what a forge lacks (everything the head reaches that main
/// doesn't) from another forge, and pushes it with the commit.
async fn send_missing(
    to: &Remote,
    all: &[&Remote],
    u: &Update,
    commit: &Object,
    head: [u8; 20],
    main: [u8; 20],
) -> Result<Outcome> {
    for from in all.iter().filter(|r| r.forge != to.forge) {
        let ask = Ask {
            wants: &[head],
            haves: &[main],
            ..Ask::default()
        };
        match from.fetch(&ask).await {
            Ok(extra) => return to.push(u, &objects(commit.clone(), extra)).await,
            Err(e) => console_log!("land: fetch from {} failed: {e}", from.forge),
        }
    }
    Ok(Outcome::Failed(
        "no other forge could send the missing objects".into(),
    ))
}

async fn catch_up(lease: &Lease, remotes: &[Remote]) -> Result<Option<Report>> {
    let main = parse_id(&lease.main_sha).map_err(err)?;
    let sources: Vec<&Remote> = remotes
        .iter()
        .filter(|r| !lease.forges.contains(&r.forge))
        .collect();
    let mut landed = vec![];
    let mut diverged = vec![];
    for to in remotes.iter().filter(|r| lease.forges.contains(&r.forge)) {
        let Some(old) = lease.forge_main.get(&to.forge) else {
            console_log!("land: no main known for {}", to.forge);
            continue;
        };
        let old_id = parse_id(old).map_err(err)?;
        let u = update(old, &lease.main_sha).map_err(err)?;
        for from in &sources {
            let ask = Ask {
                wants: &[main],
                haves: &[old_id],
                ..Ask::default()
            };
            let objs = match from.fetch(&ask).await {
                Ok(o) => o,
                Err(e) => {
                    console_log!("land: fetch from {} failed: {e}", from.forge);
                    continue;
                }
            };
            match to.push(&u, &objs).await {
                Ok(Outcome::Landed) => landed.push(to.forge.clone()),
                Ok(Outcome::Diverged(why)) => diverged.push(format!("{} ({why})", to.forge)),
                Ok(Outcome::Missing(why) | Outcome::Failed(why)) => {
                    console_log!("land: catch-up push to {} failed: {why}", to.forge);
                }
                Err(e) => console_log!("land: catch-up push to {} failed: {e}", to.forge),
            }
            break;
        }
    }
    Ok(summary(lease, lease.main_sha.clone(), landed, &diverged))
}
