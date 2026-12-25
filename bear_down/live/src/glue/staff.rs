//! The admin's routes on the site's own host and `GET /v1/flags` on the
//! API host (`src/staff.rs`). Logs why a call was refused, never who made
//! it nor their token.

use auth_sdk_access_ui::server::Reply;
use auth_sdk_authz::access::D1Store;
use auth_sdk_authz::flags::{D1FlagStore, FlagService, api};
use auth_sdk_token_check::{Policy, Rejection, User};
use pay_gate::client::Client;
use worker::{Env, Request, Response, Result, console_log};

use super::fans::on_the_site;
use super::{ADDRESS_HEADER, headers, json_status, now, text, var};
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

fn flags(env: &Env) -> Option<FlagService<D1FlagStore>> {
    let store = D1FlagStore::new(env.d1(DB).ok()?, staff::TENANT).ok()?;
    staff::flag_service(store)
}

/// One call to a page's route, on the site's own host only.
pub(super) async fn page(mut req: Request, env: &Env, page: Page) -> Result<Response> {
    if !on_the_site(&req, env)? {
        return text("not found\n", 404, "no-store");
    }
    if !allowed(&req, env).await? {
        return reply(staff::error(429, "too many calls; try again in a minute"));
    }
    let user = match signed_in(&req, env).await? {
        Ok(user) => user,
        Err(rejection) => {
            console_log!("staff: refused a call: {}", rejection.reason());
            return reply(staff::refused(rejection));
        }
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
    let access = env
        .d1(DB)
        .ok()
        .and_then(|db| D1Store::new(db, staff::TENANT).ok())
        .and_then(staff::access);
    let (Some(access), Some(flags)) = (access, flags(env)) else {
        console_log!("staff: the access rules or the database didn't load");
        return reply(staff::error(503, staff::UNREADABLE));
    };
    let expected = env
        .secret(staff::FIRST_ADMIN)
        .map_or_default(|s| s.to_string());
    if let Err(refusal) = staff::welcome(&access, &expected, &user, now()).await {
        return reply(refusal);
    }
    reply(staff::answer(page, &user, &access, &flags, &method, &body, now()).await)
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
