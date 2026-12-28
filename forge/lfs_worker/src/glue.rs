//! The fetch handler: status paths, then a door ([`crate::doors`]) and its
//! proof, then the batch API from [`forge_lfs`] over the R2 binding `LFS`.

use auth_sdk_edge_flags::access::{self, AccessPolicy};
use auth_sdk_edge_flags::webcrypto;
use forge_lfs::r2::R2Store;
use forge_lfs::{LFS_JSON, Lfs, Limits, Links, Reply, ReplyBody, Route, route};
use worker::{
    ByteStream, Context, Date, Env, Headers, Request, Response, Result, console_log, event,
};

use crate::doors::{self, Door, Verdict};
use crate::oidc_glue;
use crate::status::{self, Check, Deploy};

/// The R2 bucket's binding name (NAM-204: code never names the bucket).
pub const BUCKET: &str = "LFS";

fn var(env: &Env, name: &str) -> Option<String> {
    env.var(name)
        .ok()
        .map(|v| v.to_string())
        .filter(|v| !v.trim().is_empty())
}

fn access_policy(env: &Env) -> std::result::Result<AccessPolicy, access::AccessError> {
    AccessPolicy::from_vars(
        var(env, "ACCESS_TEAM").as_deref(),
        var(env, "ACCESS_AUD").as_deref(),
        var(env, "ACCESS_ALLOWED_EMAILS").as_deref(),
    )
}

fn checks(env: &Env) -> Vec<Check> {
    vec![
        Check {
            name: "config:lfs.toml",
            ok: Limits::committed().is_ok(),
            why: "the committed lfs.toml does not parse",
        },
        Check {
            name: "config:access",
            ok: access_policy(env).is_ok(),
            why: "ACCESS_TEAM or ACCESS_AUD is not set",
        },
        Check {
            name: "binding:LFS",
            ok: env.bucket(BUCKET).is_ok(),
            why: "the R2 bucket binding is missing",
        },
    ]
}

fn deploy(env: &Env) -> Deploy {
    let v = |k: &str| var(env, k).unwrap_or_default();
    Deploy {
        project: v("DEPLOY_PROJECT"),
        commit: v("DEPLOY_COMMIT"),
        time: v("DEPLOY_TIME"),
        run: v("DEPLOY_RUN"),
    }
}

fn message(status: u16, text: &str) -> Result<Response> {
    send(Reply::<ByteStream>::message(status, text))
}

fn send(reply: Reply<ByteStream>) -> Result<Response> {
    let headers = Headers::new();
    headers.set("cache-control", "no-store")?;
    let response = match reply.body {
        ReplyBody::Empty => Response::empty()?,
        ReplyBody::Json(bytes) => {
            headers.set("content-type", LFS_JSON)?;
            Response::from_bytes(bytes)?
        }
        ReplyBody::Object { size, body } => {
            headers.set("content-type", "application/octet-stream")?;
            headers.set("content-length", &size.to_string())?;
            Response::from_stream(body)?
        }
    };
    Ok(response.with_status(reply.status).with_headers(headers))
}

/// Proves the caller for `door`: `None` lets them in, `Some` is the answer
/// that refuses them.
async fn prove(req: &Request, env: &Env, door: Door) -> Result<Option<Response>> {
    match door {
        Door::Jim => {
            let header = req.headers().get(access::ASSERTION_HEADER)?;
            let cookie = req.headers().get("Cookie")?;
            let token = header
                .as_deref()
                .or_else(|| access::cookie_token(cookie.as_deref()));
            let verdict = match access_policy(env) {
                Ok(policy) => {
                    webcrypto::verify(&policy, token, Date::now().as_millis() / 1000).await
                }
                Err(e) => Err(e),
            };
            match verdict {
                Ok(_who) => Ok(None),
                Err(e) => message(e.status, &e.message).map(Some),
            }
        }
        Door::Ci => {
            let auth = req.headers().get("Authorization")?;
            let bearer = auth.as_deref().and_then(|a| a.strip_prefix("Bearer "));
            match oidc_glue::verify(env, bearer).await? {
                Ok(_forge) => Ok(None),
                Err(why) => message(401, &format!("CI token refused: {why}")).map(Some),
            }
        }
    }
}
#[event(fetch)]
async fn fetch(mut req: Request, env: Env, _ctx: Context) -> Result<Response> {
    let url = req.url()?;
    let method = req.method().to_string();
    let path = url.path().to_owned();
    let checks = checks(&env);
    if let Some(a) = status::answer(&method, &path, &checks, &deploy(&env)) {
        let failing = status::failing(&checks);
        if status::looks_at_checks(&path) && !failing.is_empty() {
            console_log!("status: degraded: {}", failing.join(", "));
        }
        let headers = Headers::new();
        headers.set("content-type", a.content_type)?;
        headers.set("cache-control", a.cache_control)?;
        return Ok(Response::ok(a.body)?
            .with_status(a.status)
            .with_headers(headers));
    }
    let Some((door, rest)) = doors::split(&path) else {
        return message(
            404,
            "not an LFS path: set lfs.url to https://forge-lfs.jimhillr.com/ci (CI) or /jim (Jim)",
        );
    };
    let rest = rest.to_owned();
    if let Some(refused) = prove(&req, &env, door).await? {
        return Ok(refused);
    }
    let lfs_route = route(&method, &rest);
    let verdict = doors::verdict(door, &lfs_route);
    if verdict == Verdict::ReadOnly {
        return message(403, doors::READ_ONLY);
    }
    let limits = match Limits::committed() {
        Ok(l) => l,
        Err(_) => return message(503, "the LFS store's limits don't parse"),
    };
    let lfs = Lfs::new(R2Store::new(env.bucket(BUCKET)?), limits);
    let origin = url.origin().ascii_serialization();
    let links = Links::new(&format!("{origin}{}", door.base()));
    let reply = match lfs_route {
        Route::Batch => {
            let body = req.bytes().await?;
            if verdict == Verdict::AllowIfDownload && !doors::is_download_batch(&body) {
                return message(403, doors::READ_ONLY);
            }
            lfs.batch(&links, &body).await
        }
        Route::Verify => lfs.verify(&req.bytes().await?).await,
        Route::Upload(oid) => {
            let length = req
                .headers()
                .get("Content-Length")?
                .and_then(|l| l.parse::<u64>().ok());
            let Some(body) = req.inner().body() else {
                return message(411, "an upload needs a body");
            };
            lfs.upload(&oid, length, body).await
        }
        Route::Download(oid) => lfs.download(&oid).await,
        Route::Locks => lfs.locks(),
        Route::MethodNotAllowed => Reply::message(405, "method not allowed"),
        Route::NotFound => Reply::message(404, "not an LFS path"),
    };
    send(reply)
}
