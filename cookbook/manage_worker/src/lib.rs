//! `jimhillr-cookbook-manage`: the cookbook management app's Cloudflare
//! Worker. Workers static assets serve the Dioxus build
//! (`../manage/dist/public`) for free, and `run_worker_first` in
//! `wrangler.toml` sends only `/api/*` here, where every route but health
//! checks the curator's Auth0 access token: its RS256 signature against the
//! tenant's published keys, the issuer, the audience, its lifetime and the
//! `manage:cookbook` permission. This check, not the app's pages, is what
//! keeps everyone but the curators out.
//!
//! The rules are in [`token`] and the routes in [`api`], both plain Rust;
//! this file and [`webcrypto`] only connect them to the Workers runtime.

pub mod api;
pub mod token;

#[cfg(target_arch = "wasm32")]
mod webcrypto;

#[cfg(target_arch = "wasm32")]
mod worker_glue {
    use crate::api::{self, PERMISSION};
    use crate::token::{self, Curator, Policy, Rejection};
    use crate::webcrypto;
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
        let curator = if route.needs_curator() {
            check(&req, &env).await
        } else {
            Err(Rejection::NoToken)
        };
        if let Err(rejection) = &curator
            && route.needs_curator()
        {
            // The reason only, never the token.
            worker::console_log!("refused {path}: {}", rejection.reason());
        }
        let answer = api::answer(route, curator);
        let headers = Headers::new();
        headers.set("content-type", "application/json; charset=utf-8")?;
        headers.set("cache-control", "no-store")?;
        Ok(Response::ok(answer.body)?
            .with_status(answer.status)
            .with_headers(headers))
    }

    /// The tenant and API from `[vars]` in `wrangler.toml`.
    fn policy(env: &Env) -> Option<Policy> {
        Some(Policy {
            issuer: env.var("AUTH0_ISSUER").ok()?.to_string(),
            audience: env.var("AUTH0_AUDIENCE").ok()?.to_string(),
            permission: PERMISSION.to_string(),
        })
    }

    async fn check(req: &Request, env: &Env) -> std::result::Result<Curator, Rejection> {
        let policy = policy(env).ok_or(Rejection::KeysUnavailable)?;
        let authorization = req.headers().get("authorization").ok().flatten();
        let unverified = token::parse(token::bearer(authorization.as_deref())?)?;
        let key = webcrypto::key(&policy, &unverified.kid).await?;
        let ok = webcrypto::verify_rs256(
            &key,
            unverified.signing_input.as_bytes(),
            &unverified.signature,
        )
        .await;
        let now = worker::Date::now().as_millis() / 1000;
        unverified.verified(ok)?.check(&policy, now)
    }
}
