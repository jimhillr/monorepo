//! The relay's workers-rs glue (forge decision 0014), built only for wasm.
//! The rules live in `git_relay`, `routing` and `changes`, which `cargo
//! test` checks natively. Forge tokens are made here per request and never
//! leave the Worker: the session sees only the forge's answer.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Value, json};
#[expect(
    clippy::disallowed_types,
    reason = "this module calls the forges and vendors; each call site has its own expect"
)]
use worker::Fetch;
use worker::js_sys::Uint8Array;
use worker::{Env, Headers, Method, Request, RequestInit, Response, Result, console_log};

use crate::change_feed;
use crate::changes::{self, Call, Change, Op};
use crate::git_relay::{self, GitRoute, Service};
use crate::glue::{budget_call, forge_token, json_err, now_secs};
use crate::routing::{self, Forge, Signals};

const UA: &str = "jimhillr-secrets";

/// The Durable Object (in the `BUDGET` namespace) that records each
/// branch's forge.
const ROUTES: &str = "routes";

fn default_forge(env: &Env) -> Forge {
    env.var("FORGE_DEFAULT")
        .ok()
        .and_then(|v| Forge::parse(&v.to_string()))
        .unwrap_or(Forge::GitHub)
}

/// The forge that serves plain clones and fetches. `FORGE_FETCH` (default
/// GitLab) keeps the heavy read traffic off GitHub, whose git endpoint rate
/// limited the relay three times on Dec 19 and 20 while threads cloned
/// through it; main is identical on both forges.
fn fetch_preferred(env: &Env) -> Forge {
    env.var("FORGE_FETCH")
        .ok()
        .and_then(|v| Forge::parse(&v.to_string()))
        .unwrap_or(Forge::GitLab)
}

/// Forges whose writes are stopped: by a rate-limit stop in the budget
/// object, or by Jim's `FORGE_STOPPED` var during an outage.
async fn stopped_forges(env: &Env) -> Result<Vec<Forge>> {
    let mut out = env
        .var("FORGE_STOPPED")
        .map(|v| routing::forges_in(&v.to_string()))
        .unwrap_or_default();
    let now = now_secs();
    for f in Forge::ALL {
        let b = budget_call(env, f.host(), "status", json!({})).await?;
        if b["stopped_until"].as_u64().unwrap_or(0) > now && !out.contains(&f) {
            out.push(f);
        }
    }
    Ok(out)
}

async fn recorded_forge(env: &Env, branch: &str) -> Result<Option<Forge>> {
    let v = budget_call(env, ROUTES, "route/get", json!({ "branch": branch })).await?;
    Ok(v["forge"].as_str().and_then(Forge::parse))
}

/// Count one write against the forge's relay budget; `Err` says why not.
pub(crate) async fn spend_write(
    env: &Env,
    forge: Forge,
) -> Result<std::result::Result<(), String>> {
    let body = json!({ "host": forge.host() });
    let v = budget_call(env, &format!("relay:{}", forge.host()), "writes", body).await?;
    Ok(match v["refuse"].as_str() {
        Some(why) => Err(why.to_string()),
        None => Ok(()),
    })
}

/// Stop writes to a forge for as long as it asked (Jim, 2026-11-28: stop
/// on any rate-limit answer).
pub(crate) async fn stop_forge(env: &Env, forge: Forge, reason: &str, secs: u64) {
    let body = json!({ "host": forge.host(), "reason": reason, "secs": secs });
    if budget_call(env, forge.host(), "stop-for", body)
        .await
        .is_err()
    {
        console_log!("relay: recording the stop for {} failed", forge.host());
    }
}

/// `/git/...`: forward a smart-HTTP request to the branch's forge (pushes)
/// or a healthy forge (fetches), with a token the session never sees.
pub async fn handle_git(mut req: Request, env: &Env, route: GitRoute) -> Result<Response> {
    let body = match req.method() {
        Method::Post => Some(req.bytes().await?),
        _ => None,
    };
    let stopped = stopped_forges(env).await?;
    // GitHub is spoken to over git only when its pushes are, too
    // (`GITHUB_PUSH = "git"`); otherwise reads go to GitLab.
    let github_git = !crate::glue_github_push::enabled(env);
    let forge = match route.branch() {
        None => match routing::fetch_forge(&stopped, fetch_preferred(env), github_git) {
            Ok(f) => f,
            Err(e) => return json_err(503, &e),
        },
        // A fetch on a push URL (push negotiation) reads the branch's forge
        // if it has one and that forge isn't stopped (GitLab for a GitHub
        // branch), and records nothing.
        Some(branch) if route.service() == Service::UploadPack => {
            let recorded = recorded_forge(env, branch).await?;
            match routing::branch_fetch_forge(recorded, &stopped, fetch_preferred(env), github_git)
            {
                Ok(f) => f,
                Err(e) => return json_err(503, &e),
            }
        }
        Some(branch) => {
            let recorded = recorded_forge(env, branch).await?;
            let existing = match recorded {
                Some(_) => Vec::new(),
                None => existing_forges(env, branch).await,
            };
            let s = Signals {
                recorded,
                existing,
                stopped,
                gitlab_minutes_low: env
                    .var("GITLAB_MINUTES_LOW")
                    .is_ok_and(|v| v.to_string() == "true"),
                default: default_forge(env),
            };
            let (mut forge, mut why) = match routing::choose(&s) {
                Ok(c) => c,
                Err(e) => return json_err(503, &e),
            };
            // A new branch whose push is too big for GitHub's API path goes
            // to GitLab (main is identical there, so a thin pack's bases are
            // too). A branch already on GitHub is told why in its report.
            if forge == Forge::GitHub
                && recorded.is_none()
                && s.existing.is_empty()
                && crate::glue_github_push::enabled(env)
                && !s.stopped.contains(&Forge::GitLab)
                && body.as_deref().is_some_and(too_big_for_github)
            {
                forge = Forge::GitLab;
                why = "the push is too big for GitHub's API path";
            }
            // Record the forge only when a push is sent, not on the ref
            // lookup before it, so a lookup alone never claims a forge.
            let pushing = matches!(route, GitRoute::Rpc { .. });
            if recorded.is_none() && pushing {
                match record(env, branch, forge).await? {
                    Some(won) => {
                        console_log!("relay: {branch} goes to {} ({why})", won.host());
                        won
                    }
                    None => return json_err(500, "could not record the branch's forge"),
                }
            } else {
                forge
            }
        }
    };
    forward_git(req, env, route, forge, body).await
}

/// Whether a receive-pack body is over the GitHub API path's caps.
fn too_big_for_github(body: &[u8]) -> bool {
    use crate::github_push as gp;
    match gp::split_push(body) {
        Ok((_, pack)) => {
            gp::too_big(pack.len()).is_some() || gp::pack_count(pack) > gp::MAX_PACK_OBJECTS_API
        }
        Err(_) => false,
    }
}

/// Set-if-absent: the object answers with the forge that won.
async fn record(env: &Env, branch: &str, forge: Forge) -> Result<Option<Forge>> {
    let v = budget_call(
        env,
        ROUTES,
        "route/set",
        json!({ "branch": branch, "forge": forge }),
    )
    .await?;
    Ok(v["forge"].as_str().and_then(Forge::parse))
}

/// The forges where `branch` already exists (pushed before the relay knew
/// it). A forge that can't be asked counts as not having it.
async fn existing_forges(env: &Env, branch: &str) -> Vec<Forge> {
    let mut out = Vec::new();
    for f in Forge::ALL {
        let Ok(token) = forge_token(env, f).await else {
            continue;
        };
        if send(env, f, &token, &changes::branch_call(f, branch))
            .await
            .is_ok()
        {
            out.push(f);
        }
    }
    out
}

async fn forward_git(
    req: Request,
    env: &Env,
    route: GitRoute,
    forge: Forge,
    body: Option<Vec<u8>>,
) -> Result<Response> {
    // GitHub pushes go through its REST API, not git smart HTTP from
    // Cloudflare's shared IPs (secrets/issues/relay-github-429-cause.md).
    if forge == Forge::GitHub
        && route.service() == Service::ReceivePack
        && crate::glue_github_push::enabled(env)
        && let Some(branch) = route.branch()
    {
        return match &route {
            GitRoute::Advertise { .. } => crate::glue_github_push::advertise(env, branch).await,
            GitRoute::Rpc { .. } => {
                crate::glue_github_push::push(env, branch, body.as_deref().unwrap_or_default())
                    .await
            }
        };
    }
    if let (
        Some(b),
        GitRoute::Rpc {
            service: Service::ReceivePack,
            branch: Some(branch),
        },
    ) = (&body, &route)
        && !git_relay::is_probe(b)
    {
        if let Err(why) = git_relay::check_push(branch, b) {
            console_log!("relay: refused a push to {branch}: {why}");
            return json_err(403, &why);
        }
        if let Err(why) = spend_write(env, forge).await? {
            return json_err(429, &why);
        }
        // The push moves the branch: reads go to GitHub until the
        // `synchronize` webhook names the new head.
        crate::glue_feed::mark_stale(env, branch).await;
    }
    // Nothing reaches GitHub's git endpoint from Cloudflare unless
    // `GITHUB_PUSH = "git"` asks for it (secrets/issues/relay-github-429-cause.md).
    if forge == Forge::GitHub && crate::glue_github_push::enabled(env) {
        return json_err(
            503,
            "the relay doesn't speak git to GitHub (its git endpoint rate limits Cloudflare); fetch from /git/monorepo.git, which GitLab serves",
        );
    }
    send_git(&req, env, &route, forge, body).await
}

#[expect(
    clippy::disallowed_methods,
    reason = "the relay's job: forward git smart HTTP to the forge"
)]
async fn send_git(
    req: &Request,
    env: &Env,
    route: &GitRoute,
    forge: Forge,
    body: Option<Vec<u8>>,
) -> Result<Response> {
    let token = match forge_token(env, forge).await {
        Ok(t) => t,
        Err(e) => return json_err(502, &e),
    };
    let h = Headers::new();
    let basic = STANDARD.encode(format!("{}:{token}", forge.git_user()));
    h.set("Authorization", &format!("Basic {basic}"))?;
    for name in ["Content-Type", "Accept", "Git-Protocol", "Content-Encoding"] {
        if let Some(v) = req.headers().get(name)? {
            h.set(name, &v)?;
        }
    }
    // GitHub serves smart HTTP to git's user agent.
    let ua = req
        .headers()
        .get("User-Agent")?
        .unwrap_or_else(|| "git/2".to_string());
    h.set("User-Agent", &ua)?;
    let mut init = RequestInit::new();
    init.with_method(req.method()).with_headers(h);
    if let Some(b) = &body {
        init.with_body(Some(Uint8Array::from(b.as_slice()).into()));
    }
    let url = format!("{}{}", forge.git_url(), route.upstream_suffix());
    let up = Request::new_with_init(&url, &init)?;
    let mut r = Fetch::Request(up).send().await?;
    let status = r.status_code();
    let hdr = |n: &str| r.headers().get(n).ok().flatten();
    let remaining = hdr("x-ratelimit-remaining");
    console_log!(
        "relay: {} {} on {} answered {status}",
        route.service().name(),
        route.branch().unwrap_or("fetch"),
        forge.host()
    );
    if changes::is_rate_limit(status, remaining.as_deref(), "") {
        let secs = crate::policy::wait_secs(
            hdr("retry-after").as_deref(),
            hdr("x-ratelimit-reset").as_deref(),
            now_secs(),
        );
        let headers: Vec<(&str, Option<String>)> = [
            "retry-after",
            "x-ratelimit-remaining",
            "x-ratelimit-reset",
            "x-ratelimit-resource",
            "x-github-request-id",
            "server",
            "cf-ray",
        ]
        .into_iter()
        .map(|n| (n, hdr(n)))
        .collect();
        let body = r.text().await.unwrap_or_default();
        // The forge's own words on why (no token in them), kept in the stop
        // so a session reading `/mint` sees the cause.
        let why = crate::git_relay::rate_limit_detail(status, &headers, &body);
        console_log!("relay: {} rate limit: {why}", forge.host());
        stop_forge(env, forge, &why, secs).await;
        return json_err(
            429,
            &format!(
                "{} rate limited the relay ({why}); writes to it stop for {secs} s",
                forge.host()
            ),
        );
    }
    if status == 401 || status == 403 {
        // Never let git ask the session for a password.
        return json_err(
            502,
            &format!("{} refused the relay's token ({status})", forge.host()),
        );
    }
    Ok(r)
}

/// `/changes...`: the allowlisted PR and MR calls.
pub async fn handle_changes(mut req: Request, env: &Env) -> Result<Response> {
    let method = req.method().to_string();
    let path = req.path();
    let bytes = if matches!(req.method(), Method::Post | Method::Patch) {
        req.bytes().await?
    } else {
        Vec::new()
    };
    let (branch, op) = match changes::parse(&method, &path, &bytes) {
        Ok(p) => p,
        Err(e) => return json_err(400, &e),
    };
    if let Op::Own(owner) = &op {
        let body = json!({ "branch": branch, "owner": owner });
        return match crate::glue::budget_call(env, "changes", "change/own", body).await {
            Ok(v) => Response::from_json(&v),
            Err(e) => json_err(502, &e.to_string()),
        };
    }
    if let Some(v) = from_record(env, &branch, &op).await {
        return Response::from_json(&v);
    }
    let forge = match recorded_forge(env, &branch).await? {
        Some(f) => f,
        // A branch pushed before the relay knew it: adopt the one forge
        // that has it (on both, the default), and record that.
        None => {
            let existing = existing_forges(env, &branch).await;
            let pick = if existing.contains(&default_forge(env)) {
                Some(default_forge(env))
            } else {
                existing.first().copied()
            };
            let Some(f) = pick else {
                return json_err(
                    409,
                    &format!(
                        "{branch} is on no forge yet: push it through /git/push/{branch}.git first"
                    ),
                );
            };
            match record(env, &branch, f).await? {
                Some(won) => won,
                None => return json_err(500, "could not record the branch's forge"),
            }
        }
    };
    let token = match forge_token(env, forge).await {
        Ok(t) => t,
        Err(e) => return json_err(502, &e),
    };
    let found = match find(env, forge, &token, &branch).await {
        Ok(f) => f,
        Err(e) => return json_err(502, &e),
    };
    let result = match op {
        Op::Create(n) => {
            if let Some(c) = found.filter(|c| c.state == "open") {
                return Response::from_json(&c);
            }
            let made = write(env, forge, &token, &changes::create_call(forge, &n))
                .await
                .and_then(|v| changes::read_change(forge, &v).ok_or("unexpected answer".into()));
            if let Ok(c) = &made {
                crate::glue_feed::seed(env, &branch, c, None).await;
            }
            made.map(|c| json!(c))
        }
        Op::Get => match found {
            Some(c) => {
                crate::glue_feed::seed(env, &branch, &c, None).await;
                Ok(json!(c))
            }
            None => return json_err(404, &format!("{branch} has no change on {}", forge.host())),
        },
        Op::Update(e) => {
            let Some(c) = found else {
                return json_err(404, "no change to edit");
            };
            let mut out = Ok(json!(c));
            for call in changes::update_calls(&c, &e) {
                if let Err(err) = write(env, forge, &token, &call).await {
                    out = Err(err);
                    break;
                }
            }
            match out {
                Ok(_) => match find(env, forge, &token, &branch).await {
                    Ok(Some(c)) => {
                        crate::glue_feed::seed(env, &branch, &c, None).await;
                        Ok(json!(c))
                    }
                    other => other.map(|c| json!(c)),
                },
                err => err,
            }
        }
        Op::Comment(body) => {
            let Some(c) = found else {
                return json_err(404, "no change to comment on");
            };
            write(env, forge, &token, &changes::comment_call(&c, &body))
                .await
                .map(|v| json!({ "url": v["html_url"].as_str().or(v["id"].as_u64().map(|_| c.url.as_str())) }))
        }
        Op::Checks => {
            let Some(c) = found else {
                return json_err(404, "no change");
            };
            let read = send(env, forge, &token, &changes::checks_call(&c)).await;
            if let Ok(v) = &read {
                crate::glue_feed::seed(env, &branch, &c, Some(v)).await;
            }
            read.map(|v| json!({ "change": c, "checks": changes::read_checks(forge, &v) }))
        }
        Op::Reviews => {
            let Some(c) = found else {
                return json_err(404, "no change");
            };
            match send(env, forge, &token, &changes::reviews_call(&c)).await {
                Ok(v) => {
                    let reviews = changes::read_reviews(forge, &v);
                    crate::glue_feed::seed_reviews(env, &branch, &c, &reviews).await;
                    Ok(reviews_answer(&c, &reviews))
                }
                Err(e) => Err(e),
            }
        }
        // Answered above, before any forge call.
        Op::Own(_) => return json_err(500, "owner is recorded before forge calls"),
    };
    match result {
        Ok(v) => Response::from_json(&v),
        Err(e) => json_err(502, &e),
    }
}

/// A `GET` answered from the webhook-fed record (`crate::change_feed`)
/// while it is fresh, marked `"from": "webhooks"`; `None` reads the forge.
/// Only GitHub branches have records.
async fn from_record(env: &Env, branch: &str, op: &Op) -> Option<Value> {
    if !matches!(op, Op::Get | Op::Checks | Op::Reviews) {
        return None;
    }
    let rec = crate::glue_feed::cached(env, branch).await?;
    let now = crate::glue_feed::now_ms();
    let mut v = match op {
        Op::Get => json!(change_feed::cached_change(Some(&rec), now)?),
        Op::Reviews => {
            let (c, reviews) = change_feed::cached_reviews(Some(&rec), now)?;
            reviews_answer(&c, &reviews)
        }
        _ => {
            let (c, checks) = change_feed::cached_checks(Some(&rec), now)?;
            json!({ "change": c, "checks": checks })
        }
    };
    v["from"] = json!("webhooks");
    Some(v)
}

/// `GET /changes/<branch>/reviews`: the change, its reviews (oldest first)
/// and who stands where ([`changes::approval`]).
fn reviews_answer(c: &Change, reviews: &[changes::Review]) -> Value {
    let mut v = json!(changes::approval(&c.head_sha, reviews));
    v["change"] = json!(c);
    v["reviews"] = json!(reviews);
    v
}

async fn find(
    env: &Env,
    forge: Forge,
    token: &str,
    branch: &str,
) -> std::result::Result<Option<Change>, String> {
    let v = send(env, forge, token, &changes::find_call(forge, branch)).await?;
    Ok(changes::pick(forge, &v))
}

async fn write(
    env: &Env,
    forge: Forge,
    token: &str,
    call: &Call,
) -> std::result::Result<Value, String> {
    match spend_write(env, forge).await {
        Ok(Ok(())) => send(env, forge, token, call).await,
        Ok(Err(why)) => Err(why),
        Err(e) => Err(format!("budget: {e}")),
    }
}

#[expect(
    clippy::disallowed_methods,
    reason = "the relay's job: one allowlisted call to the forge API"
)]
pub(crate) async fn send(
    env: &Env,
    forge: Forge,
    token: &str,
    call: &Call,
) -> std::result::Result<Value, String> {
    let run = async {
        let h = Headers::new();
        match forge {
            Forge::GitHub => {
                h.set("Authorization", &format!("Bearer {token}"))?;
                h.set("Accept", "application/vnd.github+json")?;
                h.set("X-GitHub-Api-Version", "2022-11-28")?;
            }
            Forge::GitLab => h.set("PRIVATE-TOKEN", token)?,
        }
        h.set("User-Agent", UA)?;
        let mut init = RequestInit::new();
        if let Some(b) = &call.body {
            h.set("Content-Type", "application/json")?;
            init.with_body(Some(b.to_string().into()));
        }
        let method = Method::from(call.method.to_string());
        init.with_method(method).with_headers(h);
        let url = format!("{}{}", changes::api_base(forge), call.path);
        let mut r = Fetch::Request(Request::new_with_init(&url, &init)?)
            .send()
            .await?;
        let status = r.status_code();
        let remaining = r.headers().get("x-ratelimit-remaining")?;
        let secs = crate::policy::wait_secs(
            r.headers().get("retry-after")?.as_deref(),
            r.headers().get("x-ratelimit-reset")?.as_deref(),
            now_secs(),
        );
        let text = r.text().await.unwrap_or_default();
        Ok::<_, worker::Error>((status, remaining, secs, text))
    };
    let (status, remaining, secs, text) =
        run.await.map_err(|e| format!("{}: {e}", forge.host()))?;
    if changes::is_rate_limit(status, remaining.as_deref(), &text) {
        console_log!(
            "relay: {} rate limit on the API ({status}), stopping {secs} s",
            forge.host()
        );
        stop_forge(env, forge, "rate limit on a relayed API call", secs).await;
        return Err(format!(
            "{} rate limit; writes stop for an hour",
            forge.host()
        ));
    }
    let v: Value = serde_json::from_str(&text).unwrap_or_default();
    if !(200..300).contains(&status) {
        let why = v["message"].as_str().unwrap_or("no reason given");
        return Err(format!("{} answered {status}: {why}", forge.host()));
    }
    // GraphQL answers 200 with errors.
    if let Some(errs) = v["errors"].as_array().filter(|e| !e.is_empty()) {
        let why = errs[0]["message"].as_str().unwrap_or("GraphQL error");
        return Err(format!("{}: {why}", forge.host()));
    }
    Ok(v)
}
