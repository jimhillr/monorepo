//! `jimhillr-blue-eel-manage`: Blue Eel's management app Worker. Workers
//! static assets serve the Dioxus build (`../blue_eel_manage/dist/public`)
//! for free, and `run_worker_first` in `wrangler.toml` sends only `/api/*`
//! here. Every route but health checks two things, in order:
//!
//! 1. **Who:** the adult's Auth0 access token, with the shared
//!    `auth_sdk_token_check` crate: its RS256 signature against the
//!    tenant's published keys, the issuer, the audience and its lifetime.
//!    Blue Eel keeps no role or permission in Auth0, so the policy names
//!    none.
//! 2. **What they may do:** [`access`], from `../authz/schema.zed` and the
//!    relationships the Worker holds (sparkhill decision 0002).
//!
//! This check, not the app's pages, is what keeps everyone else out. The
//! routes are in [`api`], plain Rust; this file only connects them to the
//! Workers runtime.

pub mod access;
pub mod api;

#[cfg(target_arch = "wasm32")]
mod worker_glue {
    use crate::access::Access;
    use crate::api;
    use auth_sdk_token_check::{Policy, Rejection, User};
    use worker::{Context, Env, Headers, Request, Response, Result, event};

    #[event(fetch)]
    async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
        let path = req.path();
        if !api::is_api(&path) {
            // Only reached if run_worker_first changes: hand the request to
            // the static assets as Cloudflare would.
            return env.assets("ASSETS")?.fetch_request(req).await;
        }
        let route = api::route(req.method().as_ref(), &path);
        let user = if route.needs_user() {
            check(&req, &env).await
        } else {
            Err(Rejection::NoToken)
        };
        if let Err(rejection) = &user
            && route.needs_user()
        {
            // The reason only, never the token.
            worker::console_log!("refused {path}: {}", rejection.reason());
        }
        let access = access(&env);
        if !access.is_loaded() {
            worker::console_log!("AUTHZ_RELATIONSHIPS doesn't match ../authz/schema.zed");
        }
        let answer = api::answer(route, user, &access);
        let headers = Headers::new();
        headers.set("content-type", "application/json; charset=utf-8")?;
        headers.set("cache-control", "no-store")?;
        Ok(Response::ok(answer.body)?
            .with_status(answer.status)
            .with_headers(headers))
    }

    /// The tenant and API from `[vars]` in `wrangler.toml`. No permission:
    /// Auth0 only says who the adult is.
    fn policy(env: &Env) -> Option<Policy> {
        Some(Policy {
            issuer: env.var("AUTH0_ISSUER").ok()?.to_string(),
            audience: env.var("AUTH0_AUDIENCE").ok()?.to_string(),
            permission: None,
        })
    }

    /// The relationships from the `AUTHZ_RELATIONSHIPS` secret; none until
    /// the admin's grant is deployed, which lets nobody in.
    fn access(env: &Env) -> Access {
        let relationships = env
            .secret("AUTHZ_RELATIONSHIPS")
            .map_or_default(|s| s.to_string());
        Access::load(&relationships)
    }

    async fn check(req: &Request, env: &Env) -> std::result::Result<User, Rejection> {
        let policy = policy(env).ok_or(Rejection::KeysUnavailable)?;
        let authorization = req.headers().get("authorization").ok().flatten();
        auth_sdk_token_check::check(&policy, authorization.as_deref()).await
    }
}
