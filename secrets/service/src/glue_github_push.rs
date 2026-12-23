//! The workers-rs glue for pushing to GitHub through its REST Git Data API
//! (secrets/issues/relay-github-push-off-shared-ips.md). The rules and the
//! pack reading are in `github_push` and `pack`, which `cargo test` checks
//! natively against real git. `GITHUB_PUSH = "git"` turns it off and
//! sends GitHub pushes over git smart HTTP again.
//!
//! Every answer GitHub gives here comes from `api.github.com`, so a stop
//! names GitHub's request id and rate-limit headers. Any rate-limit answer
//! stops GitHub writes for as long as GitHub asked; nothing is retried.

use std::collections::{HashMap, HashSet};

use serde_json::{Value, json};
#[expect(
    clippy::disallowed_types,
    reason = "this module calls GitHub's Git Data API; each call site has its own expect"
)]
use worker::Fetch;
use worker::{Env, Headers, Method, Request, RequestInit, Response, Result, console_log};

use crate::git_relay::{self, RefUpdate};
use crate::github::{OWNER, REPO};
use crate::github_push::{self as gp, MAX_BASES, PACE_MS, Step};
use crate::github_tree::{self as gt, Known};
use crate::glue::{budget_call, forge_token, json_err, now_secs};
use crate::pack::{self, Id, Kind, Object, Unpacked, hex};
use crate::routing::Forge;

const UA: &str = "jimhillr-secrets";

/// The budget object for GitHub content made through the API.
const CONTENT: &str = "content:github.com";

/// Whether GitHub pushes take the API path (the default).
pub fn enabled(env: &Env) -> bool {
    env.var("GITHUB_PUSH")
        .map(|v| v.to_string() != "git")
        .unwrap_or(true)
}

/// One GitHub API session for one push.
struct Api<'a> {
    env: &'a Env,
    token: String,
}

impl Api<'_> {
    /// One call below `/repos/<owner>/<repo>`. `Ok(Err(why))` is a rate
    /// limit (the stop is recorded) or a network failure; any other status
    /// comes back with its body.
    #[expect(
        clippy::disallowed_methods,
        reason = "the relay's job: one Git Data call to GitHub"
    )]
    async fn call(
        &self,
        method: &str,
        path: &str,
        body: Option<&Value>,
    ) -> Result<std::result::Result<(u16, Value), String>> {
        let h = Headers::new();
        h.set("Authorization", &format!("Bearer {}", self.token))?;
        h.set("Accept", "application/vnd.github+json")?;
        h.set("X-GitHub-Api-Version", "2022-11-28")?;
        h.set("User-Agent", UA)?;
        let mut init = RequestInit::new();
        if let Some(b) = body {
            h.set("Content-Type", "application/json")?;
            init.with_body(Some(b.to_string().into()));
        }
        init.with_method(Method::from(method.to_string()))
            .with_headers(h);
        let url = if path.starts_with("https://") {
            path.to_string()
        } else {
            format!("https://api.github.com/repos/{OWNER}/{REPO}{path}")
        };
        let mut r = match Fetch::Request(Request::new_with_init(&url, &init)?)
            .send()
            .await
        {
            Ok(r) => r,
            Err(e) => return Ok(Err(format!("api.github.com: {e}"))),
        };
        let status = r.status_code();
        let hdr = |n: &str| r.headers().get(n).ok().flatten();
        let remaining = hdr("x-ratelimit-remaining");
        let headers: Vec<(&str, Option<String>)> = [
            "retry-after",
            "x-ratelimit-remaining",
            "x-ratelimit-reset",
            "x-ratelimit-resource",
            "x-github-request-id",
        ]
        .into_iter()
        .map(|n| (n, hdr(n)))
        .collect();
        let secs = crate::policy::wait_secs(
            hdr("retry-after").as_deref(),
            hdr("x-ratelimit-reset").as_deref(),
            now_secs(),
        );
        let text = r.text().await.unwrap_or_default();
        if crate::changes::is_rate_limit(status, remaining.as_deref(), &text) {
            let why = git_relay::rate_limit_detail(status, &headers, &text)
                .replace("relayed git request", "relayed GitHub API call");
            console_log!("relay: github.com API rate limit: {why}");
            crate::glue_relay::stop_forge(self.env, Forge::GitHub, &why, secs).await;
            return Ok(Err(format!(
                "GitHub rate limited the relay ({why}); GitHub writes stop for {secs} s, don't retry before then"
            )));
        }
        Ok(Ok((
            status,
            serde_json::from_str(&text).unwrap_or_default(),
        )))
    }

    /// One GraphQL query (a read: several refs or folders in one call).
    async fn graphql(&self, query: &str) -> Result<std::result::Result<Value, String>> {
        let body = json!({ "query": query });
        Ok(
            match self
                .call("POST", "https://api.github.com/graphql", Some(&body))
                .await?
            {
                Ok((200, v)) => Ok(v),
                Ok((s, v)) => Err(answered(s, &v)),
                Err(e) => Err(e),
            },
        )
    }

    /// The sha a branch points at, `None` when it doesn't exist.
    async fn ref_sha(&self, name: &str) -> Result<std::result::Result<Option<String>, String>> {
        let short = name.trim_start_matches("refs/");
        Ok(
            match self.call("GET", &format!("/git/ref/{short}"), None).await? {
                Ok((200, v)) => Ok(v["object"]["sha"].as_str().map(str::to_string)),
                Ok((404, _)) => Ok(None),
                Ok((s, v)) => Err(answered(s, &v)),
                Err(e) => Err(e),
            },
        )
    }

    /// A delta base GitHub already has: a blob, else a tree.
    async fn base(&self, id: &Id) -> Result<std::result::Result<Object, String>> {
        let sha = hex(id);
        match self.call("GET", &format!("/git/blobs/{sha}"), None).await? {
            Ok((200, v)) => {
                let o = gp::blob_from_api(&v).map(|d| gp::check_base(id, Kind::Blob, d));
                if let Ok(Some(o)) = o {
                    return Ok(Ok(o));
                }
            }
            Ok(_) => {}
            Err(e) => return Ok(Err(e)),
        }
        match self.call("GET", &format!("/git/trees/{sha}"), None).await? {
            Ok((200, v)) => Ok(gp::tree_from_api(&v)
                .ok()
                .and_then(|d| gp::check_base(id, Kind::Tree, d))
                .ok_or_else(|| format!("GitHub's copy of {sha} doesn't match its id"))),
            Ok(_) => Ok(Err(format!(
                "a delta's base {sha} isn't a blob or tree GitHub has; push with --no-thin"
            ))),
            Err(e) => Ok(Err(e)),
        }
    }
}

fn answered(status: u16, v: &Value) -> String {
    format!(
        "GitHub answered {status}: {}",
        v["message"].as_str().unwrap_or("no reason given")
    )
}

fn git_answer(body: Vec<u8>, kind: &str) -> Result<Response> {
    let mut r = Response::from_bytes(body)?;
    r.headers_mut().set(
        "Content-Type",
        &format!("application/x-git-receive-pack-{kind}"),
    )?;
    r.headers_mut().set("Cache-Control", "no-cache")?;
    Ok(r)
}

async fn api(env: &Env) -> std::result::Result<Api<'_>, String> {
    let token = forge_token(env, Forge::GitHub).await?;
    Ok(Api { env, token })
}

/// `GET /git/push/<branch>.git/info/refs?service=git-receive-pack` for a
/// GitHub branch: the branch and main, read through the API. Main is
/// listed so git sends only what main doesn't have.
pub async fn advertise(env: &Env, branch: &str) -> Result<Response> {
    let api = match api(env).await {
        Ok(a) => a,
        Err(e) => return json_err(502, &e),
    };
    // Both refs in one GraphQL read.
    let names = vec![
        format!("refs/heads/{branch}"),
        "refs/heads/main".to_string(),
    ];
    let q = gt::refs_query(OWNER, REPO, &names);
    let refs = match api.graphql(&q).await? {
        Ok(v) => match gt::read_refs(&v, &names) {
            Ok(r) => r,
            Err(e) => return json_err(502, &e),
        },
        Err(e) if e.contains("rate limited") => return json_err(429, &e),
        Err(e) => return json_err(502, &e),
    };
    git_answer(gp::advertisement(&refs), "advertisement")
}

/// `POST /git/push/<branch>.git/git-receive-pack` for a GitHub branch:
/// make the pushed objects through the API, then move the branch. Every
/// outcome goes back to git as a report, so the session sees the reason.
pub async fn push(env: &Env, branch: &str, body: &[u8]) -> Result<Response> {
    if git_relay::is_probe(body) {
        return git_answer(Vec::new(), "result");
    }
    let updates = match git_relay::check_push(branch, body) {
        Ok(u) => u,
        Err(why) => {
            console_log!("relay: refused a push to {branch}: {why}");
            return json_err(403, &why);
        }
    };
    let (caps, pack_bytes) = match gp::split_push(body) {
        Ok(s) => s,
        Err(why) => return json_err(400, &why),
    };
    let sideband = caps.iter().any(|c| c == "side-band-64k");
    let names: Vec<String> = updates.iter().map(|u| u.name.clone()).collect();
    let fail = |why: String| {
        console_log!("relay: GitHub API push of {branch} failed: {why}");
        let refs: Vec<(String, std::result::Result<(), String>)> = names
            .iter()
            .map(|n| (n.clone(), Err(why.clone())))
            .collect();
        git_answer(gp::report(Ok(()), &refs, &[], sideband), "result")
    };
    if let Err(why) = crate::glue_relay::spend_write(env, Forge::GitHub).await? {
        return fail(why);
    }
    let api = match api(env).await {
        Ok(a) => a,
        Err(e) => return fail(e),
    };
    // The objects, reading a thin pack's bases back from GitHub.
    let mut bases: HashMap<Id, Object> = HashMap::new();
    let objects = if pack_bytes.is_empty() {
        Vec::new()
    } else {
        if let Some(why) = gp::too_big(pack_bytes.len()) {
            return fail(format!(
                "{why}; push it under a new branch name and the relay sends it to GitLab"
            ));
        }
        loop {
            match pack::unpack(pack_bytes, &bases) {
                Ok(Unpacked::Objects(o)) => break o,
                Ok(Unpacked::NeedBases(need)) => {
                    if bases.len() + need.len() > MAX_BASES {
                        return fail(format!(
                            "the pack needs more than {MAX_BASES} bases from GitHub; push fewer commits at a time"
                        ));
                    }
                    for id in need {
                        match api.base(&id).await? {
                            Ok(o) => {
                                bases.insert(id, o);
                            }
                            Err(e) => return fail(e),
                        }
                    }
                }
                Err(why) => {
                    let refs: Vec<(String, std::result::Result<(), String>)> = names
                        .iter()
                        .map(|n| (n.clone(), Err("unpacker error".to_string())))
                        .collect();
                    return git_answer(gp::report(Err(&why), &refs, &[], sideband), "result");
                }
            }
        }
    };
    let by_id: HashMap<Id, &Object> = objects.iter().map(|o| (o.id(), o)).collect();
    let commits = match gt::commits_in_order(&objects) {
        Ok(c) => c,
        Err(why) => return fail(why),
    };
    let estimate = gt::estimate(&commits, &objects, &by_id);
    if estimate > gp::MAX_CALLS {
        return fail(format!(
            "this push needs about {estimate} GitHub API calls, more than the {} one push may make; push fewer commits at a time",
            gp::MAX_CALLS
        ));
    }
    if let Some(why) = spend(env, estimate + updates.len()).await? {
        return fail(why);
    }
    crate::glue_feed::mark_stale(env, branch).await;
    for u in &updates {
        match api.ref_sha(&u.name).await? {
            Ok(now) if gp::still_at(u, now.as_deref()) => {}
            Ok(_) => {
                return fail("the branch moved on GitHub since git read it; fetch first".into());
            }
            Err(e) => return fail(e),
        }
    }
    let mut calls = 0usize;
    let mut reads = 0usize;
    let mut made: HashSet<Id> = HashSet::new();
    for c in &commits {
        if by_id.contains_key(&c.tree) {
            match make_tree(env, &api, c, &by_id, &mut made, &mut calls, &mut reads).await? {
                Ok(()) => {}
                Err(e) => return fail(e),
            }
        }
        let step = Step {
            kind: Kind::Commit,
            sha: hex(&c.id),
            body: c.body.clone(),
            fallback: Vec::new(),
        };
        match make(&api, &step, &mut calls).await? {
            Ok(true) => {}
            Ok(false) => return fail(mismatch(&step)),
            Err(e) => return fail(e),
        }
    }
    let mut results = Vec::new();
    for u in &updates {
        pace(&mut calls).await;
        results.push((u.name.clone(), move_ref(&api, u).await?));
    }
    let mut progress = vec![format!(
        "pushed through GitHub's API: {} objects in {calls} writes and {reads} reads, {} bases read",
        objects.len(),
        bases.len()
    )];
    console_log!(
        "relay: {branch} pushed through GitHub's API ({} objects, {calls} calls)",
        objects.len()
    );
    // GitLab holds every head, so the merge gate reads the change from its
    // git instead of one GitHub call a file.
    for (u, (_, moved)) in updates.iter().zip(&results) {
        if moved.is_ok() {
            progress.extend(crate::glue_gitlab_copy::copy(env, branch, u, pack_bytes).await);
        }
    }
    git_answer(gp::report(Ok(()), &results, &progress, sideband), "result")
}

/// Where GitHub has `branch` now, `None` when it doesn't have it.
pub(crate) async fn branch_head(
    env: &Env,
    branch: &str,
) -> Result<std::result::Result<Option<String>, String>> {
    match api(env).await {
        Ok(a) => a.ref_sha(&format!("refs/heads/{branch}")).await,
        Err(e) => Ok(Err(e)),
    }
}

/// Spends `n` content calls (hourly budget and write queue); `Some(why)`
/// when refused. Waits its turn in the queue (forge decision 0019).
async fn spend(env: &Env, n: usize) -> Result<Option<String>> {
    let n = u64::try_from(n).unwrap_or(u64::MAX);
    let spent = budget_call(env, CONTENT, "content", json!({ "host": CONTENT, "n": n })).await?;
    if let Some(why) = spent["refuse"].as_str() {
        if why.contains("queued") {
            return Ok(Some(why.to_string()));
        }
        return Ok(Some(format!(
            "{why}; wait for the hour to turn, or push a new branch (it goes to GitLab while GitHub is busy)"
        )));
    }
    let wait = spent["wait"].as_u64().unwrap_or(0);
    if wait > 0 {
        worker::Delay::from(std::time::Duration::from_secs(wait)).await;
    }
    Ok(None)
}

/// Makes commit `c`'s tree with one tree call on its parent's tree (plus a
/// call per file that can't ride inline). The parent's folders come from
/// the pack, else from one GraphQL read. When one call can't make it (the
/// tree comes back different, or a file turned into a folder), makes it
/// object by object instead.
async fn make_tree(
    env: &Env,
    api: &Api<'_>,
    c: &gt::PushCommit,
    by_id: &HashMap<Id, &Object>,
    made: &mut HashSet<Id>,
    calls: &mut usize,
    reads: &mut usize,
) -> Result<std::result::Result<(), String>> {
    let dirs = match gt::changed_dirs(&c.tree, by_id) {
        Ok(d) => d,
        Err(e) => return Ok(Err(e)),
    };
    let local_base = c.parent.and_then(|p| {
        by_id
            .get(&p)
            .and_then(|o| gp::commit_body(&o.data).ok())
            .and_then(|(t, _, _)| crate::pack::parse_id(&t))
    });
    let mut known = Known::new();
    let mut ask: Vec<String> = Vec::new();
    for d in &dirs {
        match local_base.and_then(|b| gt::local_listing(&b, d, by_id)) {
            Some(l) => {
                known.insert(d.clone(), l);
            }
            None => ask.push(d.clone()),
        }
    }
    if local_base.is_none() && !ask.contains(&String::new()) {
        ask.insert(0, String::new());
    }
    if let Some(pos) = ask.iter().position(String::is_empty) {
        ask.swap(0, pos);
    }
    let mut base = local_base;
    if let (Some(parent), false) = (c.parent, ask.is_empty()) {
        *reads += 1;
        let q = gt::listing_query(OWNER, REPO, &hex(&parent), &ask);
        let v = match api.graphql(&q).await? {
            Ok(v) => v,
            Err(e) => return Ok(Err(e)),
        };
        match gt::read_listings(&v, &ask, &mut known) {
            Ok(root) => base = base.or(root),
            Err(e) => return Ok(Err(e)),
        }
    }
    let call = match base.map(|b| gt::tree_call(&c.tree, &b, by_id, &known, made)) {
        Some(Ok(call)) => Some(call),
        Some(Err(why)) => {
            console_log!("relay: tree {} can't be one call: {why}", hex(&c.tree));
            None
        }
        None => None,
    };
    if let Some(call) = call {
        for b in &call.blobs {
            let Some(o) = by_id.get(b) else { continue };
            let step = gp::blob_step(o);
            match make(api, &step, calls).await? {
                Ok(true) => {
                    made.insert(*b);
                }
                Ok(false) => return Ok(Err(mismatch(&step))),
                Err(e) => return Ok(Err(e)),
            }
        }
        let step = Step {
            kind: Kind::Tree,
            sha: call.sha.clone(),
            body: call.body.clone(),
            fallback: Vec::new(),
        };
        match make(api, &step, calls).await? {
            Ok(true) => {
                made.extend(gt::inlined(&call));
                return Ok(Ok(()));
            }
            Ok(false) => {
                console_log!(
                    "relay: tree {} came back different; making it object by object",
                    call.sha
                );
            }
            Err(e) => return Ok(Err(e)),
        }
    }
    // Object by object: the plan PR 1806 used for every push.
    let steps = match gp::plan(&gt::tree_objects(&c.tree, by_id)) {
        Ok(s) => s,
        Err(e) => return Ok(Err(e)),
    };
    if let Some(why) = spend(env, steps.len()).await? {
        return Ok(Err(format!("{why}; nothing moved")));
    }
    for s in &steps {
        let ok = match make(api, s, calls).await? {
            Ok(true) => true,
            Ok(false) if !s.fallback.is_empty() => {
                let mut ok = true;
                for f in &s.fallback {
                    match make(api, f, calls).await? {
                        Ok(true) => {}
                        Ok(false) => ok = false,
                        Err(e) => return Ok(Err(e)),
                    }
                }
                ok
            }
            Ok(false) => false,
            Err(e) => return Ok(Err(e)),
        };
        if !ok {
            return Ok(Err(mismatch(s)));
        }
    }
    Ok(Ok(()))
}

fn mismatch(s: &Step) -> String {
    format!(
        "GitHub didn't make {} {} byte for byte; nothing moved (set GITHUB_PUSH=git to push over git)",
        s.kind.name(),
        s.sha
    )
}

/// Waits [`PACE_MS`] before every write but the first, so writes go one
/// a second, as GitHub asks.
async fn pace(calls: &mut usize) {
    if *calls > 0 {
        worker::Delay::from(std::time::Duration::from_millis(PACE_MS)).await;
    }
    *calls += 1;
}

/// Makes one object: `Ok(true)` when GitHub made the same ID, `Ok(false)`
/// when it made another, `Err` with why when it refused.
async fn make(
    api: &Api<'_>,
    s: &Step,
    calls: &mut usize,
) -> Result<std::result::Result<bool, String>> {
    pace(calls).await;
    Ok(match api.call("POST", s.path(), Some(&s.body)).await? {
        Ok((201 | 200, v)) => Ok(v["sha"].as_str() == Some(s.sha.as_str())),
        Ok((st, v)) => Err(format!(
            "making {} {}: {}",
            s.kind.name(),
            s.sha,
            answered(st, &v)
        )),
        Err(e) => Err(e),
    })
}

async fn move_ref(api: &Api<'_>, u: &RefUpdate) -> Result<std::result::Result<(), String>> {
    let (method, path, body) = gp::ref_call(u);
    Ok(match api.call(method, &path, body.as_ref()).await? {
        Ok((200..=204, _)) => Ok(()),
        Ok((s, v)) => Err(answered(s, &v)),
        Err(e) => Err(e),
    })
}
