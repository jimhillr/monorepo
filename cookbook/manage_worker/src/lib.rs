//! `jimhillr-cookbook-manage`: the cookbook management app's Cloudflare
//! Worker. Workers static assets serve the Dioxus build
//! (`../manage/dist/public`) for free, and `run_worker_first` in
//! `wrangler.toml` sends only `/api/*` here, where every route but health
//! checks the curator's Auth0 access token: its RS256 signature against the
//! tenant's published keys, the issuer, the audience, its lifetime and the
//! `manage:cookbook` permission. This check, not the app's pages, is what
//! keeps everyone but the curators out.
//!
//! The token check is the shared `auth_sdk_token_check` crate
//! (`auth_sdk/token_check`), the routes are in [`api`], plain Rust; this
//! file only connects them to the Workers runtime.

pub mod api;

#[cfg(target_arch = "wasm32")]
mod worker_glue {
    use crate::api::{self, ApiResponse, Caller, Curator, PERMISSION};
    use auth_sdk_token_check::{Policy, Rejection};
    use worker::{Context, Env, Headers, Method, Request, Response, Result, event};

    #[event(fetch)]
    async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
        let path = req.path();
        if !api::is_api(&path) {
            // Only reached if run_worker_first changes: hand the request to
            // the static assets as Cloudflare would.
            return env.assets("ASSETS")?.fetch_request(req).await;
        }
        let headers = Headers::new();
        let origin = req.headers().get("origin").ok().flatten();
        let allowed = env
            .var("COOKBOOK_ORIGINS")
            .map_or_default(|v| v.to_string());
        match api::caller(origin.as_deref(), &allowed) {
            Caller::OtherSite => return respond(api::other_site(), headers),
            Caller::Cookbook(origin) => {
                for (name, value) in api::cors_headers(origin) {
                    headers.set(name, value)?;
                }
                // The browser's preflight, before it sends the token.
                if req.method() == Method::Options {
                    return Ok(Response::empty()?.with_status(204).with_headers(headers));
                }
            }
            Caller::NoOrigin => {}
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
        respond(api::answer(route, curator), headers)
    }

    /// `answer` as JSON that no cache keeps, with `headers` added.
    fn respond(answer: ApiResponse, headers: Headers) -> Result<Response> {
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
            permission: Some(PERMISSION.to_string()),
        })
    }

    async fn check(req: &Request, env: &Env) -> std::result::Result<Curator, Rejection> {
        let policy = policy(env).ok_or(Rejection::KeysUnavailable)?;
        let authorization = req.headers().get("authorization").ok().flatten();
        auth_sdk_token_check::check(&policy, authorization.as_deref()).await
    }
}
