//! The admin's routes on the site's own host and `GET /v1/flags` on the
//! API host (`src/staff.rs`). Logs why a call was refused, never who made
//! it nor their token.

use auth_sdk_access_ui::server::Reply;
use auth_sdk_authz::access::{Access, D1Store};
use auth_sdk_authz::flags::{D1FlagStore, FlagService, api};
use auth_sdk_token_check::{Policy, Rejection, User};
use pay_gate::client::Client;
use worker::{Env, Request, Response, Result, console_log};

use super::fans::on_the_site;
use super::{ADDRESS_HEADER, headers, json_status, now, text, var, visits, watch};
use crate::staff::{self, Page};

const DB: &str = "DB";

fn reply(reply: Reply) -> Result<Response> {
    let h = headers("application/json", "private, no-store")?;
    Ok(Response::ok(reply.body)?
        .with_status(reply.status)
        .with_headers(h))
}

/// Whether this client may call again now. A limiter that can't answer
/// refuses: these routes are never needed by a fan.
async fn allowed(req: &Request, env: &Env) -> Result<bool> {
    let client = Client::of(req.headers().get(ADDRESS_HEADER)?.as_deref());
    let asked = env
        .rate_limiter(staff::LIMITER)?
        .limit(client.limiter_key().into())
        .await;
    Ok(asked.is_ok_and(|a| a.success))
}

/// The owner's email, or nothing when the secret isn't set.
pub(super) fn owner(env: &Env) -> String {
    env.secret(staff::OWNER).map_or_default(|s| s.to_string())
}

/// The signed-in account, from its Auth0 access token for Bear Down's API.
async fn signed_in(req: &Request, env: &Env) -> Result<std::result::Result<User, Rejection>> {
    let policy = Policy {
        issuer: var(env, "AUTH0_ISSUER"),
        audience: var(env, "AUTH0_AUDIENCE"),
        permission: None,
    };
    let authorization = req.headers().get("Authorization")?;
    Ok(auth_sdk_token_check::check(&policy, authorization.as_deref()).await)
}

/// Who may do what, or `None` when the rules or the database don't load.
fn rules(env: &Env) -> Option<Access<D1Store>> {
    let store = D1Store::new(env.d1(DB).ok()?, staff::TENANT).ok()?;
    staff::access(store)
}

/// Deletes the requests for access nobody answered in 30 days, with the
/// email each holds; the `Recorder` calls it once a day.
pub(super) async fn prune_requests(env: &Env, now: u64) -> std::result::Result<(), String> {
    let access = rules(env).ok_or("the access rules or the database didn't load")?;
    access.prune_requests(now).await.map_err(|e| e.to_string())
}

fn flags(env: &Env) -> Option<FlagService<D1FlagStore>> {
    let store = D1FlagStore::new(env.d1(DB).ok()?, staff::TENANT).ok()?;
    staff::flag_service(store)
}

/// A signed-in caller and what decides what they may do.
struct Admitted {
    user: User,
    owner: String,
    access: Access<D1Store>,
}

/// Who calls a route here, on the site's own host only, or the answer that
/// refuses them. It makes the first admin one ([`staff::welcome`]).
async fn admit(req: &Request, env: &Env) -> Result<std::result::Result<Admitted, Response>> {
    if !on_the_site(req, env)? {
        return Ok(Err(text("not found\n", 404, "no-store")?));
    }
    let refuse = |refusal| Ok(Err(reply(refusal)?));
    if !allowed(req, env).await? {
        return refuse(staff::error(429, "too many calls; try again in a minute"));
    }
    let user = match signed_in(req, env).await? {
        Ok(user) => user,
        Err(rejection) => {
            console_log!("staff: refused a call: {}", rejection.reason());
            return refuse(staff::refused(rejection));
        }
    };
    let Some(access) = rules(env) else {
        console_log!("staff: the access rules or the database didn't load");
        return refuse(staff::error(503, staff::UNREADABLE));
    };
    let owner = owner(env);
    let caller = staff::Caller {
        user: &user,
        owner: &owner,
    };
    match staff::welcome(&access, caller, now()).await {
        Ok(done) => {
            if let Some(problem) = done.problem() {
                console_log!("staff: {problem}");
            }
            Ok(Ok(Admitted {
                user,
                owner,
                access,
            }))
        }
        Err(refusal) => refuse(refusal),
    }
}

/// One call to a page's route.
pub(super) async fn page(mut req: Request, env: &Env, page: Page) -> Result<Response> {
    let Admitted {
        user,
        owner,
        access,
    } = match admit(&req, env).await? {
        Ok(caller) => caller,
        Err(refusal) => return Ok(refusal),
    };
    let method = req.method().to_string();
    let body = if method == "POST" {
        req.text().await?
    } else {
        String::new()
    };
    if body.len() > staff::MAX_BODY {
        return reply(staff::error(413, "that is too long"));
    }
    let Some(flags) = flags(env) else {
        console_log!("staff: the flags or the database didn't load");
        return reply(staff::error(503, staff::UNREADABLE));
    };
    let caller = staff::Caller {
        user: &user,
        owner: &owner,
    };
    reply(staff::answer(page, caller, &access, &flags, &method, &body, now()).await)
}

/// The answer that refuses a caller who isn't the admin, or `None`.
async fn not_the_admin(req: &Request, env: &Env) -> Result<Option<Response>> {
    let Admitted { user, access, .. } = match admit(req, env).await? {
        Ok(caller) => caller,
        Err(refusal) => return Ok(Some(refusal)),
    };
    let refusal = staff::admin_only(&user, &access).await;
    refusal.map(reply).transpose()
}

/// `GET /api/traffic`: how many people visit, for the admin.
pub(super) async fn traffic(req: &Request, env: &Env) -> Result<Response> {
    if let Some(refusal) = not_the_admin(req, env).await? {
        return Ok(refusal);
    }
    let body = visits::traffic(env).await?;
    reply(Reply { status: 200, body })
}

/// `GET /api/problems`: what is wrong right now, for the admin.
pub(super) async fn problems(req: &Request, env: &Env) -> Result<Response> {
    if let Some(refusal) = not_the_admin(req, env).await? {
        return Ok(refusal);
    }
    let body = watch::for_the_admin(env, now()).await;
    reply(Reply { status: 200, body })
}

/// `GET /v1/flags`: the caller's own choices, or the state for everyone
/// when they aren't signed in.
pub(super) async fn caller(req: &Request, env: &Env) -> Result<Response> {
    if !allowed(req, env).await? {
        let slow = staff::error(429, "too many calls; try again in a minute");
        return json_status(slow.body, slow.status, req, env);
    }
    let sub = signed_in(req, env).await?.ok().map(|user| user.sub);
    let body = staff::caller_flags(flags(env).as_ref(), sub.as_deref(), now()).await;
    let mut answer = json_status(body, 200, req, env)?;
    for (name, value) in api::HEADERS {
        answer.headers_mut().set(name, value)?;
    }
    Ok(answer)
}
