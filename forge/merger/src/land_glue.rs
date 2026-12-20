//! The coordinator lands a lease itself on Workers (forge decision 0007):
//! takes the lease, fetches the head's history, builds the commit, pushes it
//! to main on each forge over git's HTTP protocol, and reports. The rules
//! are in [`crate::land`]; this file only talks to the forges.
//!
//! On when `COORD_LIVE` and `COORD_PUSH` are both `1`, from the coordinator's
//! alarm, set as soon as a lease is ready, with the every-2-minutes cron as
//! the backstop. Each run has its own 50 subrequests: up to [`crate::land::LEASES_PER_RUN`] leases
//! one after another, while a worst-case lease ([`crate::land::LEASE_WORST`]) still fits.
//! A plain landing is about 9 (lease, history, a main read and push per
//! forge, report), plus the GitHub token once a run.

use serde_json::{Value, json};
use worker::{Env, Fetch, Headers, Method, Request, RequestInit, Result, console_log};

use crate::coord::{Lease, LeaseKind, RUNNERS, Report, SELF_RUNNER};
use crate::coord_glue::{Coordinator, call_do};
use crate::fetch::{Ask, fetch_request, parse_fetch, unpack};
use crate::github_glue::Hub;
use crate::land::{
    AGENT, Base, MAIN, Outcome, WALK_DEPTH, another, base, basic_auth, before_push, branch_update,
    landing_commit, merge_base, objects, outcome, summary, tree_of, update,
};
use crate::stack::{stack_base, stacked_on};
use crate::trees::{Entry, Merged, merge, parse_tree};
use std::collections::HashMap;

/// Fetch rounds a tree swap may take: one per directory level of the
/// deepest changed path.
const SWAP_ROUNDS: usize = 8;
use crate::wire::{
    Kind, Object, Update, hex, parse_advertisement, parse_id, parse_report, push_request,
};

/// Subrequests this invocation has made (forge HTTP and coordinator calls).
static CALLS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

fn count() {
    CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

fn calls() -> u32 {
    CALLS.load(std::sync::atomic::Ordering::Relaxed)
}

/// A forge that rate limited this run's git, with its `Retry-After`: the
/// run stops and the coordinator holds leases (see [`crate::coord::State::git_wait`]).
static RATE_LIMITED: std::sync::Mutex<Option<(String, Option<String>)>> =
    std::sync::Mutex::new(None);

fn rate_limited() -> Option<(String, Option<String>)> {
    RATE_LIMITED.lock().ok().and_then(|g| g.clone())
}

fn set_rate_limited(v: Option<(String, Option<String>)>) {
    if let Ok(mut g) = RATE_LIMITED.lock() {
        *g = v;
    }
}

fn err(e: impl std::fmt::Display) -> worker::Error {
    worker::Error::RustError(e.to_string())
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
        count();
        let mut r = Fetch::Request(req).send().await?;
        let code = r.status_code();
        let retry_after = r.headers().get("retry-after").ok().flatten();
        let out = r.bytes().await?;
        if code == 429 {
            set_rate_limited(Some((self.forge.clone(), retry_after)));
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

    /// Main on this forge right now, from its ref advertisement; `None` if
    /// it can't be read.
    async fn main_now(&self) -> Option<String> {
        let h = Headers::new();
        h.set("Authorization", &self.auth).ok()?;
        h.set("User-Agent", AGENT).ok()?;
        let mut init = RequestInit::new();
        init.with_method(Method::Get);
        init.with_headers(h);
        let url = format!("{}/info/refs?service=git-receive-pack", self.url);
        let req = Request::new_with_init(&url, &init).ok()?;
        count();
        let mut r = Fetch::Request(req).send().await.ok()?;
        if r.status_code() != 200 {
            return None;
        }
        let body = r.bytes().await.ok()?;
        parse_advertisement(&body)
            .ok()?
            .into_iter()
            .find(|(name, _)| name == MAIN)
            .map(|(_, id)| hex(&id))
    }

    /// Pushes `u` unless main already says how it ends: at the new commit
    /// (landed) or somewhere else (diverged). With `branch` (`SHOW_MERGED`),
    /// first tries main and the change's branch in one atomic push, so the
    /// forge shows the change merged; if the forge answers that main wasn't
    /// taken, main is pushed alone, exactly as without it.
    async fn land_one(
        &self,
        u: &Update,
        objects: &[Object],
        branch: Option<&Update>,
    ) -> Result<Outcome> {
        let now = self.main_now().await;
        if let Some(o) = before_push(now.as_deref(), &hex(&u.old), &hex(&u.new)) {
            return Ok(o);
        }
        if let Some(b) = branch {
            let body = push_request(&[u.clone(), b.clone()], objects, AGENT).map_err(err)?;
            // A failed request may have been applied: leave it to the next
            // run's main read, as for a plain push.
            let answer = self.post("git-receive-pack", body, false).await?;
            let got = outcome(&parse_report(&answer), u);
            if got == Outcome::Landed {
                console_log!("land: {} took main and {} together", self.forge, b.name);
                return Ok(got);
            }
            console_log!(
                "land: {} refused main with {} ({got:?}); pushing main alone",
                self.forge,
                b.name
            );
        }
        self.push(u, objects).await
    }

    async fn push(&self, u: &Update, objects: &[Object]) -> Result<Outcome> {
        let body = push_request(std::slice::from_ref(u), objects, AGENT).map_err(err)?;
        let answer = self.post("git-receive-pack", body, false).await?;
        Ok(outcome(&parse_report(&answer), u))
    }
}

/// `SHOW_MERGED` is `1`: a landing also moves the change's branch to the
/// landing commit, so GitHub shows the pull request merged rather than
/// closed (forge/docs/research/2026-12-merged-not-closed.md).
fn show_merged(env: &Env) -> bool {
    env.var("SHOW_MERGED")
        .is_ok_and(|v| v.to_string().trim() == "1")
}

/// The gate App's push token for GitHub: contents and workflows write.
/// GitHub declines any App push that changes `.github/workflows/` without
/// the workflows permission (2026-12-08: GH013 "refusing to allow a GitHub
/// App to create or update workflow ... without `workflows` permission",
/// #1193). Until Jim grants the App that permission the mint fails, so it
/// falls back to contents only, as before, and such changes are refused
/// on GitHub and land nowhere.
async fn push_token(env: &Env) -> Result<Hub> {
    match Hub::sign_in_with(
        env,
        json!({"contents": "write", "workflows": "write", "metadata": "read"}),
    )
    .await
    {
        Ok(hub) => Ok(hub),
        Err(e) => {
            console_log!("land: no workflows-write token ({e}); pushing with contents only");
            Hub::sign_in_with(env, json!({"contents": "write", "metadata": "read"})).await
        }
    }
}

/// Every forge's remote, in runner order. GitHub gets a one-hour push
/// token from the gate App ([`push_token`]), which main's ruleset lets
/// push; GitLab the merger's Maintainer token.
async fn remotes(env: &Env) -> Result<Vec<Remote>> {
    let var = |k: &str, d: &str| env.var(k).map_or_else(|_| d.into(), |v| v.to_string());
    let mut out = vec![];
    for forge in RUNNERS {
        let r = if forge == "github" {
            if !crate::github_glue::enabled(env) {
                continue;
            }
            let hub = push_token(env).await?;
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

/// How a landing run reaches the coordinator: through its binding from the
/// cron, or directly from inside the object when its alarm runs.
pub enum Coord<'a> {
    Stub(&'a Env),
    Here(&'a Coordinator),
}

impl Coord<'_> {
    fn env(&self) -> &Env {
        match self {
            Coord::Stub(env) => env,
            Coord::Here(c) => c.env(),
        }
    }

    /// One coordinator call. Not an external subrequest either way (calls
    /// to Durable Objects count toward the separate 1,000), but counted, to
    /// keep the budget on the safe side.
    async fn call(&self, path: &str, body: &Value) -> Result<Value> {
        count();
        match self {
            Coord::Stub(env) => {
                call_do(env, Method::Post, path, Some(body))
                    .await?
                    .json()
                    .await
            }
            Coord::Here(c) => c
                .handle(Method::Post, path, Some(body.clone()))
                .await?
                .ok_or_else(|| err(format!("no coordinator route {path}"))),
        }
    }
}

/// One landing run: take a lease if there is one for the coordinator, land
/// or catch up, and report. A run that can't reach any forge reports
/// nothing, so the lease runs out and a later run tries again.
pub async fn run(coord: &Coord<'_>) -> Result<()> {
    CALLS.store(0, std::sync::atomic::Ordering::Relaxed);
    set_rate_limited(None);
    let mut remotes: Option<Vec<Remote>> = None;
    let mut done = 0;
    while another(done, calls()) {
        let Some(ran) = run_one(coord, &mut remotes).await? else {
            break;
        };
        done += 1;
        if !ran || rate_limited().is_some() {
            break;
        }
    }
    // A forge rate limited our git: no lease until it says, instead of
    // the next cron trying again in 2 minutes and re-arming the limit.
    if let Some((forge, retry_after)) = rate_limited() {
        let wait = crate::coord::git_wait_ms(retry_after.as_deref());
        let until = worker::Date::now().as_millis() as i64 + wait;
        let why = format!("{forge} rate limited the gate's git");
        console_log!("land: {why}; no leases for {} s", wait / 1000);
        coord
            .call("/git-wait", &json!({ "until_ms": until, "why": why }))
            .await?;
    }
    Ok(())
}

/// Takes and lands one lease. `None` when there was none; `Some(false)`
/// when it didn't finish, so the run stops.
async fn run_one(coord: &Coord<'_>, remotes: &mut Option<Vec<Remote>>) -> Result<Option<bool>> {
    let v = coord
        .call("/lease", &json!({ "runner": SELF_RUNNER }))
        .await?;
    let Some(lease) = v.get("lease").filter(|l| !l.is_null()) else {
        return Ok(None);
    };
    let lease: Lease = serde_json::from_value(lease.clone()).map_err(err)?;
    if remotes.is_none() {
        // The GitHub token: about 2 subrequests, once a run.
        CALLS.fetch_add(2, std::sync::atomic::Ordering::Relaxed);
        *remotes = Some(self::remotes(coord.env()).await?);
    }
    let rs = remotes.as_deref().unwrap_or_default();
    let report = match lease.kind {
        LeaseKind::Land => land(&lease, rs, show_merged(coord.env())).await?,
        LeaseKind::CatchUp => catch_up(&lease, rs).await?,
    };
    let Some(report) = report else {
        console_log!(
            "land: lease {} not finished; it runs out and is tried again",
            lease.lease_id
        );
        return Ok(Some(false));
    };
    console_log!("land: lease {} report {report:?}", lease.lease_id);
    let body = serde_json::to_value(&report).map_err(err)?;
    coord.call("/report", &body).await?;
    Ok(Some(true))
}

fn failed(lease: &Lease, why: String) -> Report {
    Report {
        lease_id: lease.lease_id,
        new_sha: None,
        forges: vec![],
        error: Some(why),
        ..Default::default()
    }
}

async fn land(lease: &Lease, remotes: &[Remote], show_merged: bool) -> Result<Option<Report>> {
    let head = parse_id(&lease.head_sha).map_err(err)?;
    let main = parse_id(&lease.main_sha).map_err(err)?;
    let in_lease: Vec<&Remote> = remotes
        .iter()
        .filter(|r| lease.forges.contains(&r.forge))
        .collect();
    // The head's history from the first forge that has it.
    let mut found = None;
    for r in &in_lease {
        match r.fetch(&history(&[head])).await {
            Ok(commits) => match base(&commits, &lease.head_sha, &lease.main_sha) {
                Base::NoHead => console_log!("land: {} has no {}", r.forge, lease.head_sha),
                b => {
                    found = Some((*r, commits, b));
                    break;
                }
            },
            Err(e) => console_log!("land: fetch from {} failed: {e}", r.forge),
        }
    }
    let Some((source, commits, b)) = found else {
        return Ok(None);
    };
    // Stacked on open changes (forge decision 0011): wait for them, unless
    // Jim's merge-next asks to land them together here.
    let landed_heads: Vec<String> = lease.landed.iter().map(|(h, _)| h.clone()).collect();
    let lower = stacked_on(
        &commits,
        &lease.head_sha,
        &lease.main_sha,
        &lease.open_heads,
        &landed_heads,
    );
    if !lower.is_empty() && !lease.fold {
        return Ok(Some(Report {
            lease_id: lease.lease_id,
            waits_for: lower,
            ..Default::default()
        }));
    }
    let (tree, new_trees) = match b {
        Base::OnMain { tree } => (tree, vec![]),
        // A depth-limited walk that misses main almost always ends at the
        // fetch's cut (TooDeep), since main's history is longer than the
        // walk: both mean main moved, and the swap finds the merge base.
        Base::Moved | Base::TooDeep => match swap(lease, source, &commits).await? {
            Ok(t) => t,
            Err(why) => return Ok(Some(failed(lease, why))),
        },
        Base::NoHead => return Ok(None),
    };
    let commit = landing_commit(lease, &tree).map_err(err)?;
    let new = hex(&commit.id());
    let u = update(&lease.main_sha, &new).map_err(err)?;
    let ours = objects(commit, new_trees);
    let mut landed = vec![];
    let mut diverged = vec![];
    for r in &in_lease {
        let branch = show_merged
            .then(|| branch_update(lease, &r.forge, &new))
            .flatten();
        let mut out = r.land_one(&u, &ours, branch.as_ref()).await;
        if let Ok(Outcome::Missing(why)) = &out {
            console_log!("land: {} is missing objects ({why}); sending them", r.forge);
            out = send_missing(r, &in_lease, &u, &ours, head, main).await;
        }
        match out {
            Ok(Outcome::Landed) => landed.push(r.forge.clone()),
            Ok(Outcome::Diverged(why)) => diverged.push(format!("{} ({why})", r.forge)),
            Ok(Outcome::Refused(why)) if landed.is_empty() && diverged.is_empty() => {
                // GitHub goes first (RUNNERS): a forge that declines the
                // commit by its own rules will decline the catch-up too, so
                // landing it on the others alone would split main.
                console_log!("land: {} refused main: {why}", r.forge);
                return Ok(Some(failed(
                    lease,
                    format!("{} refused main: {why}", r.forge),
                )));
            }
            Ok(Outcome::Refused(why) | Outcome::Missing(why) | Outcome::Failed(why)) => {
                console_log!("land: push to {} failed: {why}", r.forge);
            }
            Err(e) => console_log!("land: push to {} failed: {e}", r.forge),
        }
    }
    Ok(summary(lease, new, landed, &diverged).map(|mut r| {
        if r.new_sha.is_some() {
            r.carried = lower;
        }
        r
    }))
}

/// Commits only, [`WALK_DEPTH`] deep.
fn history(wants: &[[u8; 20]]) -> Ask<'_> {
    Ask {
        wants,
        filter: Some("tree:0"),
        depth: Some(WALK_DEPTH),
        ..Ask::default()
    }
}

/// Main moved since the branch's base: merge the trees (`crate::trees`),
/// fetching only the trees along changed paths. `Ok(Err(why))` holds the
/// change: both sides changed a file, or the histories don't meet.
async fn swap(
    lease: &Lease,
    source: &Remote,
    head_commits: &[Object],
) -> Result<std::result::Result<(String, Vec<Object>), String>> {
    let main = parse_id(&lease.main_sha).map_err(err)?;
    let main_commits = source.fetch(&history(&[main])).await?;
    let shared = merge_base(
        head_commits,
        &main_commits,
        &lease.head_sha,
        &lease.main_sha,
    );
    let all: Vec<Object> = head_commits.iter().chain(&main_commits).cloned().collect();
    // A stack whose lower change landed merges from that change's head,
    // whose changes main already has (forge decision 0011).
    let Some(mb) = stack_base(&all, &lease.head_sha, shared.as_deref(), &lease.landed) else {
        return Ok(Err(format!(
            "this branch and main don't meet within {WALK_DEPTH} commits: update the branch onto main"
        )));
    };
    let tree = |c: &str| -> Result<[u8; 20]> {
        let t = tree_of(&all, c).ok_or_else(|| err(format!("no tree for {c}")))?;
        parse_id(&t).map_err(err)
    };
    let (tb, th, tm) = (tree(&mb)?, tree(&lease.head_sha)?, tree(&lease.main_sha)?);
    let mut have: HashMap<[u8; 20], Vec<Entry>> = HashMap::new();
    let mut blobs: HashMap<[u8; 20], Vec<u8>> = HashMap::new();
    for _ in 0..SWAP_ROUNDS {
        match merge(tb, th, tm, &have, &blobs) {
            Merged::Done { root, new } => return Ok(Ok((hex(&root), new))),
            Merged::Conflict(path) => {
                return Ok(Err(format!(
                    "this branch and main both changed {path} since {}, {} {}: update the branch onto main",
                    &mb[..8],
                    crate::coord::BASE_NOTE,
                    crate::coord::LINES_NOTE
                )));
            }
            Merged::Need { trees, blobs: want } => {
                if !trees.is_empty() {
                    let ask = Ask {
                        wants: &trees,
                        filter: Some("tree:0"),
                        ..Ask::default()
                    };
                    for o in source.fetch(&ask).await? {
                        if o.kind == Kind::Tree
                            && let Some(entries) = parse_tree(&o.data)
                        {
                            have.insert(o.id(), entries);
                        }
                    }
                }
                // Files both sides changed: a blob has nothing below it,
                // so no filter.
                if !want.is_empty() {
                    let ask = Ask {
                        wants: &want,
                        ..Ask::default()
                    };
                    for o in source.fetch(&ask).await? {
                        if o.kind == Kind::Blob {
                            blobs.insert(o.id(), o.data);
                        }
                    }
                    for id in &want {
                        if !blobs.contains_key(id) {
                            return Ok(Err(format!(
                                "{} didn't send file {}: update the branch onto main",
                                source.forge,
                                &hex(id)[..8]
                            )));
                        }
                    }
                }
            }
        }
    }
    Ok(Err(format!(
        "the changed paths are more than {SWAP_ROUNDS} directories deep: update the branch onto main"
    )))
}

/// Fetches what a forge lacks (everything the head reaches that main
/// doesn't) from another forge, and pushes it with the commit.
async fn send_missing(
    to: &Remote,
    all: &[&Remote],
    u: &Update,
    ours: &[Object],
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
            Ok(extra) => {
                let mut all = ours.to_vec();
                all.extend(extra);
                let first = all.remove(0);
                return to.push(u, &objects(first, all)).await;
            }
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
            match to.land_one(&u, &objs, None).await {
                Ok(Outcome::Landed) => landed.push(to.forge.clone()),
                Ok(Outcome::Diverged(why)) => diverged.push(format!("{} ({why})", to.forge)),
                Ok(Outcome::Refused(why) | Outcome::Missing(why) | Outcome::Failed(why)) => {
                    console_log!("land: catch-up push to {} failed: {why}", to.forge);
                }
                Err(e) => console_log!("land: catch-up push to {} failed: {e}", to.forge),
            }
            break;
        }
    }
    // A catch-up that reached nothing ends its lease now (it blocks no
    // change), so the next run tries again.
    Ok(summary(lease, lease.main_sha.clone(), landed, &diverged)
        .or_else(|| Some(failed(lease, "catch-up reached no forge".into()))))
}
