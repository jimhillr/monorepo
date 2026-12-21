//! The workers-rs glue for pushing to GitHub through its REST Git Data API
//! (secrets/issues/relay-github-push-off-shared-ips.md). The rules and the
//! pack reading are in `github_push` and `pack`, which `cargo test` checks
//! natively against real git. `GITHUB_PUSH = "git"` turns it off and
//! sends GitHub pushes over git smart HTTP again.
//!
//! Every answer GitHub gives here comes from `api.github.com`, so a stop
//! names GitHub's request id and rate-limit headers. Any rate-limit answer
//! stops GitHub writes for as long as GitHub asked; nothing is retried.

use std::collections::HashMap;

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
        let url = format!("https://api.github.com/repos/{OWNER}/{REPO}{path}");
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
    let mut refs = Vec::new();
    for name in [
        format!("refs/heads/{branch}"),
        "refs/heads/main".to_string(),
    ] {
        match api.ref_sha(&name).await? {
            Ok(Some(sha)) => refs.push((name, sha)),
            Ok(None) => {}
            Err(e) if e.contains("rate limited") => return json_err(429, &e),
            Err(e) => return json_err(502, &e),
        }
    }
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
    let steps = match gp::plan(&objects) {
        Ok(s) => s,
        Err(why) => return fail(why),
    };
    let n = u64::try_from(steps.len() + updates.len()).unwrap_or(u64::MAX);
    let spent = budget_call(env, CONTENT, "content", json!({ "host": CONTENT, "n": n })).await?;
    if let Some(why) = spent["refuse"].as_str() {
        return fail(format!(
            "{why}; wait for the hour to turn, or push a new branch (it goes to GitLab while GitHub is busy)"
        ));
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
    for s in &steps {
        match make(&api, s, &mut calls).await? {
            Ok(true) => {}
            Ok(false) if !s.fallback.is_empty() => {
                // GitHub wrote an inline file differently: make the files
                // on their own, then the tree again.
                console_log!(
                    "relay: tree {} came back different; making its files one by one",
                    s.sha
                );
                let extra = u64::try_from(s.fallback.len()).unwrap_or(u64::MAX);
                let spent = budget_call(
                    env,
                    CONTENT,
                    "content",
                    json!({ "host": CONTENT, "n": extra }),
                )
                .await?;
                if let Some(why) = spent["refuse"].as_str() {
                    return fail(format!(
                        "{why}; nothing moved, push again after the hour turns"
                    ));
                }
                for f in &s.fallback {
                    match make(&api, f, &mut calls).await? {
                        Ok(true) => {}
                        Ok(false) => return fail(mismatch(f)),
                        Err(e) => return fail(e),
                    }
                }
            }
            Ok(false) => return fail(mismatch(s)),
            Err(e) => return fail(e),
        }
    }
    let mut results = Vec::new();
    for u in &updates {
        pace(&mut calls).await;
        results.push((u.name.clone(), move_ref(&api, u).await?));
    }
    let progress = vec![format!(
        "pushed through GitHub's API: {} objects in {calls} calls, {} bases read",
        objects.len(),
        bases.len()
    )];
    console_log!(
        "relay: {branch} pushed through GitHub's API ({} objects, {calls} calls)",
        objects.len()
    );
    git_answer(gp::report(Ok(()), &results, &progress, sideband), "result")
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
