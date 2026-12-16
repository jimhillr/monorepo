//! `jimhillr-pane`: pane's Cloudflare Worker. With `run_worker_first = true` in
//! `wrangler.toml`, every request enters the Worker first: `GET`/`HEAD`
//! `/version.json` bypasses Access for deploy verification, while every other
//! static-asset and `/api/*` request enforces fail-closed Cloudflare Access
//! verification (`Cf-Access-Jwt-Assertion` header or `CF_Authorization` cookie)
//! via [`auth_sdk_edge_flags::webcrypto`] before serving assets or reaching
//! [`api::route`].

pub mod api;
pub mod redirect;

/// The Cloudflare Access check, from the shared crate.
pub use auth_sdk_edge_flags::access;

#[cfg(target_arch = "wasm32")]
mod worker_glue {
    use crate::access::{self, AccessError, AccessPolicy};
    use crate::api::{self, ApiResponse};
    use crate::redirect;
    use auth_sdk_edge_flags::webcrypto;
    use worker::{Context, Date, Env, Headers, Request, Response, Result, Url, event};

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

    fn json_response(answer: ApiResponse) -> Result<Response> {
        let headers = Headers::new();
        headers.set("content-type", "application/json; charset=utf-8")?;
        headers.set("cache-control", "no-store")?;
        Ok(Response::ok(answer.body)?
            .with_status(answer.status)
            .with_headers(headers))
    }

    async fn serve_asset(
        env: &Env,
        req: Request,
        cache_control: &str,
        vary_cookie: bool,
    ) -> Result<Response> {
        let resp = env.assets("ASSETS")?.fetch_request(req).await?;
        // Subrequest responses carry immutable Headers in workerd even after
        // cloning; copy entries into a fresh Headers instance.
        let headers = Headers::new();
        for (name, value) in resp.headers().entries() {
            headers.set(&name, &value)?;
        }
        headers.set("cache-control", cache_control)?;
        if vary_cookie {
            headers.set("vary", "Cookie")?;
        }
        let (builder, body) = resp.into_parts();
        Ok(builder.with_headers(headers).body(body))
    }

    fn redirect_response(location: &str, set_cookie: Option<&str>) -> Result<Response> {
        let headers = Headers::new();
        headers.set("location", location)?;
        headers.set("cache-control", "no-store")?;
        if let Some(cookie) = set_cookie {
            headers.set("set-cookie", cookie)?;
        }
        Ok(Response::empty()?.with_status(302).with_headers(headers))
    }

    async fn handle_authorized_callback(
        req: &Request,
        policy: &AccessPolicy,
        now: u64,
    ) -> Result<Response> {
        let url = req.url()?;
        let mut token = None;
        let mut redirect_url = None;
        for (key, value) in url.query_pairs() {
            if key == "token" && token.is_none() {
                token = Some(value.into_owned());
            } else if key == "redirect_url" && redirect_url.is_none() {
                redirect_url = Some(value.into_owned());
            }
        }
        if let Err(err) = webcrypto::verify(policy, token.as_deref(), now).await {
            return json_response(ApiResponse::error(err.status, &err.message));
        }
        let max_age = token
            .as_deref()
            .and_then(|t| access::parse_jwt(t).ok())
            .map_or(0, |p| p.claims.exp.saturating_sub(now));
        let Some(cookie) = token
            .as_deref()
            .and_then(|t| redirect::auth_cookie_header(t, max_age))
        else {
            return json_response(ApiResponse::error(401, "invalid Access JWT cookie"));
        };
        let target = redirect::sanitize_redirect_path(redirect_url.as_deref());
        redirect_response(&target, Some(&cookie))
    }

    fn request_host(req: &Request, url: &Url) -> String {
        if let Ok(Some(host)) = req.headers().get("Host")
            && !host.trim().is_empty()
        {
            return host;
        }
        match (url.host_str(), url.port()) {
            (Some(host), Some(port)) => format!("{host}:{port}"),
            (Some(host), None) => host.to_string(),
            (None, _) => String::new(),
        }
    }

    fn request_path_and_query(url: &Url) -> String {
        match url.query() {
            Some(q) if !q.is_empty() => format!("{}?{q}", url.path()),
            _ => url.path().to_string(),
        }
    }

    fn handle_access_error(
        req: &Request,
        method: &str,
        path: &str,
        policy: &AccessPolicy,
        err: &AccessError,
    ) -> Result<Response> {
        if redirect::should_redirect_to_login(method, path, err.status)
            && let Ok(url) = req.url()
        {
            let host = request_host(req, &url);
            let path_and_query = request_path_and_query(&url);
            if let Some(login_url) = redirect::login_redirect_url(policy, &host, &path_and_query) {
                return redirect_response(&login_url, None);
            }
        }
        json_response(ApiResponse::error(err.status, &err.message))
    }

    #[event(fetch)]
    async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
        let method = req.method().as_ref().to_string();
        let path = req.path();
        if redirect::is_public_bypass(&method, &path) {
            return serve_asset(&env, req, "no-store", false).await;
        }
        let policy = match read_access_policy(&env) {
            Ok(p) => p,
            Err(err) => return json_response(ApiResponse::error(err.status, &err.message)),
        };
        if matches!(method.as_str(), "GET" | "HEAD") && path == redirect::AUTHORIZED_CALLBACK_PATH {
            return handle_authorized_callback(&req, &policy, now_secs()).await;
        }
        let header = req.headers().get(access::ASSERTION_HEADER).ok().flatten();
        let cookie = req.headers().get("Cookie").ok().flatten();
        let assertion = redirect::extract_assertion(header.as_deref(), cookie.as_deref());
        if let Err(err) = webcrypto::verify(&policy, assertion, now_secs()).await {
            return handle_access_error(&req, &method, &path, &policy, &err);
        }
        if api::is_api(&path) {
            json_response(api::route(&method, &path))
        } else {
            serve_asset(&env, req, "private, no-store", true).await
        }
    }
}
