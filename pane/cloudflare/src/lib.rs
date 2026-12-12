//! `jimhillr-pane`: pane's Cloudflare Worker. Workers static assets serve the
//! Dioxus build (`../web/dist/public`) for free, and `run_worker_first` in
//! `wrangler.toml` sends only `/api/*` here. Every `/api/*` request must pass
//! fail-closed Cloudflare Access JWT verification (`Cf-Access-Jwt-Assertion`)
//! against the team's keys before reaching [`api::route`]. The Access rules
//! and the WebCrypto signature check are shared with the sites' edge Workers
//! in `auth_sdk/edge_flags`.

pub mod api;

/// The Cloudflare Access check, from the shared crate.
pub use auth_sdk_edge_flags::access;

#[cfg(target_arch = "wasm32")]
mod worker_glue {
    use crate::access::{self, AccessError, AccessPolicy};
    use crate::api::{self, ApiResponse};
    use auth_sdk_edge_flags::webcrypto;
    use worker::{Context, Date, Env, Headers, Request, Response, Result, event};

    fn now_secs() -> u64 {
        Date::now().as_millis() / 1000
    }

    fn read_var(env: &Env, name: &str) -> Option<String> {
        env.var(name).ok().map(|v| v.to_string())
    }

    fn read_access_policy(env: &Env) -> std::result::Result<AccessPolicy, AccessError> {
        let team = read_var(env, "ACCESS_TEAM");
        let aud = read_var(env, "ACCESS_AUD");
        let allowed_emails = read_var(env, "ACCESS_ALLOWED_EMAILS");
        AccessPolicy::from_vars(team.as_deref(), aud.as_deref(), allowed_emails.as_deref())
    }

    async fn verify_access(
        req: &Request,
        env: &Env,
        now: u64,
    ) -> std::result::Result<String, AccessError> {
        let policy = read_access_policy(env)?;
        let assertion = req.headers().get(access::ASSERTION_HEADER).ok().flatten();
        webcrypto::verify(&policy, assertion.as_deref(), now).await
    }

    fn json_response(answer: ApiResponse) -> Result<Response> {
        let headers = Headers::new();
        headers.set("content-type", "application/json; charset=utf-8")?;
        headers.set("cache-control", "no-store")?;
        Ok(Response::ok(answer.body)?
            .with_status(answer.status)
            .with_headers(headers))
    }

    #[event(fetch)]
    async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
        let path = req.path();
        if !api::is_api(&path) {
            // Only reached if run_worker_first changes: hand the request to
            // the static assets as Cloudflare would.
            return env.assets("ASSETS")?.fetch_request(req).await;
        }
        if let Err(err) = verify_access(&req, &env, now_secs()).await {
            return json_response(ApiResponse::error(err.status, &err.message));
        }
        let answer = api::route(req.method().as_ref(), &path);
        json_response(answer)
    }
}
