//! `jimhillr-pane`: pane's Cloudflare Worker. With `run_worker_first = true` in
//! `wrangler.toml`, every request enters the Worker first: `GET`/`HEAD`
//! `/version.json` bypasses Access for deploy verification, while every other
//! static-asset and `/api/*` request enforces fail-closed Cloudflare Access
//! verification (`Cf-Access-Jwt-Assertion` header or `CF_Authorization` cookie)
//! via [`auth_sdk_edge_flags::webcrypto`] before serving assets or reaching
//! [`api::route`].

pub mod api;
pub mod github_app;
pub mod redirect;

/// The Cloudflare Access check, from the shared crate.
pub use auth_sdk_edge_flags::access;

#[cfg(target_arch = "wasm32")]
mod worker_glue {
    use crate::access::{self, AccessError, AccessPolicy};
    use crate::api::{self, ApiResponse};
    use crate::github_app;
    use crate::redirect;
    use auth_sdk_edge_flags::webcrypto;
    use js_sys::{Array, Function, Object, Promise, Reflect, Uint8Array};
    use pane_model::lights::{self, Lookup, Report, Run};
    use pane_model::repo_health::RepoHealth;
    use serde_json::Value;
    use std::collections::HashMap;
    use wasm_bindgen::{JsCast, JsValue};
    use wasm_bindgen_futures::JsFuture;
    use worker::{
        Cache, Context, Date, Env, Fetch, Headers, Method, Request, RequestInit, Response, Result,
        Url, event,
    };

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

    async fn sign_rs256(pkcs8: &[u8], data: &[u8]) -> std::result::Result<Vec<u8>, JsValue> {
        let crypto = Reflect::get(&js_sys::global(), &"crypto".into())?;
        let subtle = Reflect::get(&crypto, &"subtle".into())?;
        let algo = Object::new();
        Reflect::set(&algo, &"name".into(), &"RSASSA-PKCS1-v1_5".into())?;
        Reflect::set(&algo, &"hash".into(), &"SHA-256".into())?;
        let usages = Array::of1(&"sign".into());
        let import: Function = Reflect::get(&subtle, &"importKey".into())?.dyn_into()?;
        let args = Array::of5(
            &"pkcs8".into(),
            &Uint8Array::from(pkcs8).into(),
            &algo,
            &JsValue::FALSE,
            &usages,
        );
        let key = JsFuture::from(Promise::from(import.apply(&subtle, &args)?)).await?;
        let sign: Function = Reflect::get(&subtle, &"sign".into())?.dyn_into()?;
        let args = Array::of3(&algo, &key, &Uint8Array::from(data).into());
        let sig = JsFuture::from(Promise::from(sign.apply(&subtle, &args)?)).await?;
        Ok(Uint8Array::new(&sig).to_vec())
    }

    async fn github_call(
        api: &str,
        bearer: &str,
        method: Method,
        path: &str,
        body: Option<&Value>,
    ) -> std::result::Result<(u16, String), String> {
        let headers = Headers::new();
        let _ = headers.set("Authorization", &format!("Bearer {bearer}"));
        let _ = headers.set("Accept", "application/vnd.github+json");
        let _ = headers.set("User-Agent", "jimhillr-pane");
        let _ = headers.set("X-GitHub-Api-Version", "2022-11-28");
        let mut init = RequestInit::new();
        init.with_method(method);
        if let Some(b) = body {
            let _ = headers.set("Content-Type", "application/json");
            init.with_body(Some(b.to_string().into()));
        }
        init.with_headers(headers);
        let req =
            Request::new_with_init(&format!("{api}{path}"), &init).map_err(|e| e.to_string())?;
        let mut resp = Fetch::Request(req)
            .send()
            .await
            .map_err(|e| e.to_string())?;
        let status = resp.status_code();
        let text = resp.text().await.map_err(|e| e.to_string())?;
        Ok((status, text))
    }

    /// The forge API base, the repository, and a fresh installation token of
    /// pane's read-only GitHub App with the permissions in `request` (one
    /// hour at most, minted per call: no standing token).
    async fn installation_token(
        env: &Env,
        now: u64,
        request: fn(&str) -> Value,
    ) -> std::result::Result<(String, String, String), ApiResponse> {
        let repo = read_var(env, "GITHUB_REPO").unwrap_or_else(|| "jimhillr/monorepo".to_string());
        let app_id = env
            .secret("GITHUB_APP_ID")
            .map(|v| v.to_string())
            .or_else(|_| env.var("GITHUB_APP_ID").map(|v| v.to_string()));
        let pem = env.secret("GITHUB_APP_KEY").map(|s| s.to_string());
        let (Ok(app_id), Ok(pem)) = (app_id, pem) else {
            return Err(ApiResponse::error(
                503,
                "pane GitHub App credentials (GITHUB_APP_ID / GITHUB_APP_KEY) not configured",
            ));
        };
        let der = github_app::pkcs8_der(&pem).map_err(|e| ApiResponse::error(500, &e))?;
        let input = github_app::jwt_signing_input(app_id.trim(), now);
        let sig = sign_rs256(&der, input.as_bytes())
            .await
            .map_err(|_| ApiResponse::error(500, "GitHub App JWT sign failed"))?;
        let jwt = github_app::jwt(&input, &sig);
        let api =
            read_var(env, "GITHUB_API").unwrap_or_else(|| "https://api.github.com".to_string());
        let (status, text) = github_call(
            &api,
            &jwt,
            Method::Get,
            &format!("/repos/{repo}/installation"),
            None,
        )
        .await
        .map_err(|e| ApiResponse::error(502, &e))?;
        if !(200..300).contains(&status) {
            return Err(ApiResponse::error(
                502,
                &format!("GitHub App installation lookup failed (HTTP {status})"),
            ));
        }
        let inst_id = serde_json::from_str::<Value>(&text)
            .ok()
            .and_then(|v| v["id"].as_u64())
            .ok_or_else(|| ApiResponse::error(502, "no GitHub App installation id"))?;
        let repo_name = repo.split_once('/').map(|(_, r)| r).unwrap_or(&repo);
        let req_body = request(repo_name);
        let (status, text) = github_call(
            &api,
            &jwt,
            Method::Post,
            &format!("/app/installations/{inst_id}/access_tokens"),
            Some(&req_body),
        )
        .await
        .map_err(|e| ApiResponse::error(502, &e))?;
        if !(200..300).contains(&status) {
            return Err(ApiResponse::error(
                502,
                &format!("GitHub App token mint failed (HTTP {status})"),
            ));
        }
        let token = serde_json::from_str::<Value>(&text)
            .ok()
            .and_then(|v| v["token"].as_str().map(ToOwned::to_owned))
            .ok_or_else(|| ApiResponse::error(502, "missing installation token"))?;
        Ok((api, repo, token))
    }

    async fn handle_github_read(env: &Env, req: &Request, now: u64) -> Result<Response> {
        let url = req.url()?;
        let subpath = url.path().strip_prefix("/api/github").unwrap_or_default();
        let repo = read_var(env, "GITHUB_REPO").unwrap_or_else(|| "jimhillr/monorepo".to_string());
        let Some(gh_path) = github_app::allowlisted_github_path(&repo, subpath, url.query()) else {
            return json_response(ApiResponse::error(404, "no such GitHub route"));
        };
        let (api, _, token) =
            match installation_token(env, now, github_app::read_only_token_request).await {
                Ok(t) => t,
                Err(answer) => return json_response(answer),
            };
        let (status, body) = match github_call(&api, &token, Method::Get, &gh_path, None).await {
            Ok(r) => r,
            Err(e) => return json_response(ApiResponse::error(502, &e)),
        };
        let headers = Headers::new();
        headers.set("content-type", "application/json; charset=utf-8")?;
        headers.set("cache-control", "no-store")?;
        Ok(Response::ok(body)?
            .with_status(status)
            .with_headers(headers))
    }

    /// How long a built lights report is reused, so a busy page or agent
    /// costs GitHub one read per workflow every five minutes at most.
    const CHECKS_CACHE_SECS: u32 = 300;
    const CHECKS_CACHE_KEY: &str = "https://pane-cache.invalid/api/v1/checks";

    /// The checks the snapshot was built with (`standards/repo-health.toml`
    /// at pane's last deploy), read from the Worker's own assets.
    async fn snapshot_health(env: &Env) -> std::result::Result<RepoHealth, ApiResponse> {
        #[derive(serde::Deserialize)]
        struct Part {
            #[serde(default)]
            repo_health: RepoHealth,
        }
        let fail =
            |what: &str| ApiResponse::error(500, &format!("couldn't read the snapshot: {what}"));
        let assets = env.assets("ASSETS").map_err(|_| fail("no ASSETS"))?;
        let mut resp = assets
            .fetch("https://assets.invalid/data/snapshot.json", None)
            .await
            .map_err(|_| fail("fetch"))?;
        let text = resp.text().await.map_err(|_| fail("body"))?;
        serde_json::from_str::<Part>(&text)
            .map(|p| p.repo_health)
            .map_err(|_| fail("JSON"))
    }

    /// Builds every check's light: one forge read per workflow, stopping at
    /// the first rate-limit answer (forge decision 0019).
    async fn build_report(env: &Env, now: u64) -> std::result::Result<Report, ApiResponse> {
        let health = snapshot_health(env).await?;
        let mut found: HashMap<String, Lookup> = HashMap::new();
        match installation_token(env, now, github_app::actions_token_request).await {
            Err(answer) => {
                let why = serde_json::from_str::<Value>(&answer.body)
                    .ok()
                    .and_then(|v| v["error"].as_str().map(ToOwned::to_owned))
                    .unwrap_or_else(|| format!("HTTP {}", answer.status));
                for file in lights::workflows(&health) {
                    found.insert(file, Lookup::Failed(why.clone()));
                }
            }
            Ok((api, repo, token)) => {
                let mut stopped: Option<String> = None;
                for file in lights::workflows(&health) {
                    if let Some(why) = &stopped {
                        found.insert(file, Lookup::Failed(why.clone()));
                        continue;
                    }
                    let Some(path) = github_app::latest_main_run_path(&repo, &file) else {
                        found.insert(file, Lookup::Failed("not a workflow file".into()));
                        continue;
                    };
                    let lookup = match github_call(&api, &token, Method::Get, &path, None).await {
                        Err(e) => Lookup::Failed(e),
                        Ok((403 | 429, _)) => {
                            let why = "GitHub limit reached; stopped reading".to_string();
                            stopped = Some(why.clone());
                            Lookup::Failed(why)
                        }
                        Ok((200, text)) => {
                            let run = serde_json::from_str::<Value>(&text)
                                .ok()
                                .and_then(|v| v["workflow_runs"].get(0).cloned())
                                .and_then(|r| serde_json::from_value::<Run>(r).ok());
                            Lookup::Found(run)
                        }
                        Ok((status, _)) => Lookup::Failed(format!("HTTP {status}")),
                    };
                    found.insert(file, lookup);
                }
            }
        }
        let lookup = |file: &str| {
            found
                .get(file)
                .cloned()
                .unwrap_or_else(|| Lookup::Failed("not read".into()))
        };
        Ok(lights::report(&health, &lookup, now))
    }

    thread_local! {
        /// The last report this isolate built, and when. The Cache API does
        /// nothing on `*.workers.dev`, where pane lives until it moves to
        /// `pane.jimhillr.com`, so a warm isolate reuses its own copy first.
        static LAST_REPORT: std::cell::RefCell<Option<(u64, Report)>> =
            const { std::cell::RefCell::new(None) };
    }

    /// `GET /api/v1/checks[/<id>]`: the lights, from this isolate's copy or the cache when it is
    /// under five minutes old.
    async fn handle_checks(env: &Env, id: Option<&str>, now: u64) -> Result<Response> {
        let warm = LAST_REPORT.with(|last| {
            last.borrow()
                .as_ref()
                .filter(|(at, _)| now.saturating_sub(*at) < u64::from(CHECKS_CACHE_SECS))
                .map(|(_, report)| report.clone())
        });
        if let Some(report) = warm {
            return json_response(api::checks_answer(&report, id));
        }
        let cache = Cache::default();
        if let Ok(Some(mut hit)) = cache.get(CHECKS_CACHE_KEY, false).await
            && let Ok(text) = hit.text().await
            && let Ok(report) = serde_json::from_str::<Report>(&text)
        {
            return json_response(api::checks_answer(&report, id));
        }
        let report = match build_report(env, now).await {
            Ok(r) => r,
            Err(answer) => return json_response(answer),
        };
        LAST_REPORT.with(|last| *last.borrow_mut() = Some((now, report.clone())));
        if let Ok(text) = serde_json::to_string(&report) {
            let headers = Headers::new();
            headers.set("content-type", "application/json; charset=utf-8")?;
            headers.set("cache-control", &format!("max-age={CHECKS_CACHE_SECS}"))?;
            if let Ok(stored) = Response::ok(text) {
                // A failed cache write only costs the next caller a rebuild.
                let _ = cache
                    .put(CHECKS_CACHE_KEY, stored.with_headers(headers))
                    .await;
            }
        }
        json_response(api::checks_answer(&report, id))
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
        let now = now_secs();
        if matches!(method.as_str(), "GET" | "HEAD") && path == redirect::AUTHORIZED_CALLBACK_PATH {
            return handle_authorized_callback(&req, &policy, now).await;
        }
        let header = req.headers().get(access::ASSERTION_HEADER).ok().flatten();
        let cookie = req.headers().get("Cookie").ok().flatten();
        let assertion = redirect::extract_assertion(header.as_deref(), cookie.as_deref());
        if let Err(err) = webcrypto::verify(&policy, assertion, now).await {
            return handle_access_error(&req, &method, &path, &policy, &err);
        }
        if path.starts_with("/api/github/") {
            if method != "GET" {
                return json_response(ApiResponse::error(405, "use GET"));
            }
            return handle_github_read(&env, &req, now).await;
        }
        if let Some(id) = api::checks_target(&path) {
            if !matches!(method.as_str(), "GET" | "HEAD") {
                return json_response(ApiResponse::error(405, "use GET"));
            }
            return handle_checks(&env, id, now).await;
        }
        if api::is_api(&path) {
            json_response(api::route(&method, &path))
        } else {
            serve_asset(&env, req, "private, no-store", true).await
        }
    }
}
