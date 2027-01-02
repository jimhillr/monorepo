//! `jimhillr-pane`: pane's Cloudflare Worker. With `run_worker_first = true` in
//! `wrangler.toml`, every request enters the Worker first: `GET`/`HEAD`
//! `/version.json` bypasses Access for deploy verification, while every other
//! static-asset and `/api/*` request enforces fail-closed Cloudflare Access
//! verification (`Cf-Access-Jwt-Assertion` header or `CF_Authorization` cookie)
//! via [`auth_sdk_edge_flags::webcrypto`] before serving assets or reaching
//! [`api::route`].

pub mod api;
pub mod deletions;
pub mod folders;
pub mod gate;
pub mod github_app;
pub mod github_light;
pub mod redirect;
pub mod reports;
pub mod watched;

/// The Cloudflare Access check, from the shared crate.
pub use auth_sdk_edge_flags::access;

#[cfg(target_arch = "wasm32")]
mod worker_glue {
    use crate::access::{self, AccessError, AccessPolicy};
    use crate::api::{self, ApiResponse};
    use crate::deletions;
    use crate::folders;
    use crate::gate;
    use crate::github_app;
    use crate::github_light::{self, Asked};
    use crate::redirect;
    use crate::reports;
    use crate::watched;
    use auth_sdk_edge_flags::webcrypto;
    use futures_util::future::{Either, select};
    use js_sys::{Array, Function, Object, Promise, Reflect, Uint8Array};
    use pane_model::job_runs::{self, Runs};
    use pane_model::lights::{self, Lookup, Report};
    use pane_model::privacy;
    use pane_model::products::{self, Product};
    use pane_model::repo_health::RepoHealth;
    use pane_model::scale::{SCALE_URL, ScalePage};
    use pane_model::touched;
    use product_db::{Delete, Insert, Op, ProductDb, Select, Write};
    use serde_json::Value;
    use std::collections::BTreeMap;
    use std::pin::pin;
    use std::time::Duration;
    use wasm_bindgen::{JsCast, JsValue};
    use wasm_bindgen_futures::JsFuture;
    use worker::{
        Context, Date, Delay, Env, Fetch, Headers, Method, Request, RequestInit, Response, Result,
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

    /// Calls GitHub, and once more when it was busy for a moment or didn't
    /// answer. Every call pane makes here only reads or mints a token, so
    /// repeating one is safe.
    async fn github_call(
        api: &str,
        bearer: &str,
        method: Method,
        path: &str,
        body: Option<&Value>,
    ) -> std::result::Result<(u16, String), String> {
        let first = github_call_once(api, bearer, method.clone(), path, body).await;
        match &first {
            Ok((status, _)) if !github_app::is_momentary(*status) => return first,
            _ => {}
        }
        Delay::from(Duration::from_millis(500)).await;
        github_call_once(api, bearer, method, path, body).await
    }

    async fn github_call_once(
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

    fn not_set(name: &str) -> ApiResponse {
        ApiResponse::error(503, &format!("pane can't ask GitHub: {name} isn't set"))
    }

    /// The forge API base, the repository, and a fresh installation token of
    /// pane's GitHub App with only the permissions in `request` (one
    /// hour at most, minted per call: no standing token).
    async fn installation_token(
        env: &Env,
        now: u64,
        request: fn(&str) -> Value,
    ) -> std::result::Result<(String, String, String), ApiResponse> {
        let repo = read_var(env, "GITHUB_REPO").unwrap_or_else(|| "jimhillr/monorepo".to_string());
        let app_id = env
            .var(github_app::APP_ID_VAR)
            .map(|v| v.to_string())
            .map_err(|_| not_set(github_app::APP_ID_VAR))?;
        let pem = env
            .secret(github_app::APP_KEY_SECRET)
            .map(|s| s.to_string())
            .map_err(|_| not_set(github_app::APP_KEY_SECRET))?;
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

    /// `GET /api/github/folders/<n>,<n>`: what each pull request named in
    /// `list` changes ([`folders`]).
    async fn handle_folders(env: &Env, list: &str, now: u64) -> Result<Response> {
        let Some(numbers) = touched::parse_numbers(list) else {
            return json_response(ApiResponse::error(404, "no such GitHub route"));
        };
        let (api, repo, token) =
            match installation_token(env, now, github_app::read_only_token_request).await {
                Ok(t) => t,
                Err(answer) => return json_response(answer),
            };
        let Some(mut reader) = folders::Reader::new(&repo, &numbers) else {
            return json_response(ApiResponse::error(500, "GITHUB_REPO isn't owner/name"));
        };
        for _ in 0..folders::MAX_READS {
            let Some(query) = reader.next_query() else {
                break;
            };
            let read = match github_call(&api, &token, Method::Post, "/graphql", Some(&query)).await
            {
                Ok((200, text)) => serde_json::from_str::<Value>(&text)
                    .map_err(|_| "GitHub's answer isn't JSON".to_string())
                    .and_then(|answer| reader.read(&answer)),
                Ok((status, _)) => {
                    return json_response(ApiResponse::error(
                        status,
                        "GitHub didn't say what the pull requests change",
                    ));
                }
                Err(e) => Err(e),
            };
            if let Err(why) = read {
                return json_response(ApiResponse::error(folders::refused_status(&why), &why));
            }
        }
        json_response(ApiResponse {
            status: 200,
            body: serde_json::json!(reader.finish()).to_string(),
        })
    }

    #[wasm_bindgen::prelude::wasm_bindgen]
    extern "C" {
        /// The merge gate Worker's default entrypoint, seen over RPC
        /// (`forge/merger/src/gate_rpc.rs`).
        #[wasm_bindgen(extends = js_sys::Object)]
        type Gate;

        #[wasm_bindgen(method, catch)]
        fn gate_state(this: &Gate, head: String) -> std::result::Result<Promise, JsValue>;
    }

    /// `GET /api/github/ready`: what waits for approval, by the merge
    /// gate's record ([`gate`]), over the `GATE` service binding.
    async fn handle_ready(env: &Env) -> Result<Response> {
        let Ok(binding) = env.service("GATE") else {
            return json_response(ApiResponse::error(
                503,
                "the merge gate isn't bound to pane (GATE in wrangler.toml)",
            ));
        };
        let merger: Gate = binding.into_rpc();
        let answer = match merger.gate_state(String::new()) {
            Ok(promise) => JsFuture::from(promise).await,
            Err(e) => Err(e),
        };
        let said = match answer {
            Ok(text) => gate::ready(&text.as_string().unwrap_or_default()),
            Err(e) => {
                worker::console_log!("asking the merge gate failed: {e:?}");
                Err("the merge gate didn't answer".to_owned())
            }
        };
        match said {
            Ok(ready) => json_response(ApiResponse {
                status: 200,
                body: serde_json::to_string(&ready)?,
            }),
            Err(why) => json_response(ApiResponse::error(502, &why)),
        }
    }

    /// Part `T` of the snapshot pane was deployed with, read from the
    /// Worker's own assets.
    async fn snapshot_part<T: serde::de::DeserializeOwned>(
        env: &Env,
    ) -> std::result::Result<T, ApiResponse> {
        let fail =
            |what: &str| ApiResponse::error(500, &format!("couldn't read the snapshot: {what}"));
        let assets = env.assets("ASSETS").map_err(|_| fail("no ASSETS"))?;
        let mut resp = assets
            .fetch("https://assets.invalid/data/snapshot.json", None)
            .await
            .map_err(|_| fail("fetch"))?;
        let text = resp.text().await.map_err(|_| fail("body"))?;
        serde_json::from_str(&text).map_err(|_| fail("JSON"))
    }

    /// The checks the snapshot was built with (`standards/repo-health.toml`
    /// at pane's last deploy).
    async fn snapshot_health(env: &Env) -> std::result::Result<RepoHealth, ApiResponse> {
        #[derive(serde::Deserialize)]
        struct Part {
            #[serde(default)]
            repo_health: RepoHealth,
        }
        Ok(snapshot_part::<Part>(env).await?.repo_health)
    }

    /// `GET /api/v1/scale`: the Scale page's numbers, as the snapshot has
    /// them.
    async fn handle_scale(env: &Env) -> Result<Response> {
        #[derive(serde::Deserialize)]
        struct Part {
            scale: ScalePage,
        }
        let scale = snapshot_part::<Part>(env).await.map(|part| part.scale);
        json_response(scale.map_or_else(|answer| answer, |s| api::scale_answer(&s)))
    }

    /// Builds every check's light from the latest report of each workflow
    /// in pane's own database (one read of at most one row per workflow),
    /// from what the account service, GitHub and the live products say, and from our
    /// own jobs' reports.
    async fn build_report(env: &Env, now: u64) -> std::result::Result<Report, ApiResponse> {
        let health = snapshot_health(env).await?;
        let read = match ProductDb::open(env) {
            Ok(db) => db
                .all::<reports::LatestRow>(&Select::all(&reports::LATEST).limit(500))
                .await
                .map_err(|e| e.to_string()),
            Err(e) => Err(e.to_string()),
        };
        let deletions = deletions::lookup(ask_account_service(env).await);
        let github = ask_github(env, now).await;
        // Several lights read the same report, so each is read once.
        let mut read_already = BTreeMap::new();
        let mut jobs = Vec::new();
        for &job in pane_model::job_lights::JOBS {
            let name = pane_model::job_lights::report_name(job);
            if !read_already.contains_key(name) {
                let said = read_job_report(env, name).await.map_err(|e| e.to_string());
                read_already.insert(name, said);
            }
            let said = read_already.get(name).cloned().unwrap_or(Ok(None));
            jobs.push((job, pane_model::job_lights::lookup(job, said)));
        }
        let mut products = Vec::new();
        for address in watched::addresses(&health) {
            let said = watched::lookup(ask_product(&address).await);
            products.push((address, said));
        }
        let job = |asked: &str| jobs.iter().find(|(job, _)| *job == asked);
        let lookup = |asked: &str| match &read {
            _ if asked == deletions::SERVICE => deletions.clone(),
            _ if asked == github_light::SERVICE => github.clone(),
            _ if let Some((_, said)) = job(asked) => said.clone(),
            _ if let Some((_, said)) = products.iter().find(|(at, _)| at == asked) => said.clone(),
            Err(why) => Lookup::Failed(why.clone()),
            Ok(rows) => Lookup::Found(rows.iter().find(|r| r.workflow == asked).map(|r| r.run())),
        };
        Ok(lights::report(&health, &lookup, now))
    }

    thread_local! {
        /// Whether pane can read GitHub, and when it last looked (seconds).
        static GITHUB_LIGHT: std::cell::RefCell<Option<(Lookup, u64)>> =
            const { std::cell::RefCell::new(None) };
    }

    /// Whether pane can read GitHub, from this isolate's last look while
    /// that is fresh, otherwise by trying ([`github_light`]).
    async fn ask_github(env: &Env, now: u64) -> Lookup {
        let kept = GITHUB_LIGHT.with(|l| l.borrow().clone());
        if let Some((light, at)) = kept
            && github_light::is_fresh(at, now)
        {
            return light;
        }
        let late = Delay::from(Duration::from_secs(github_light::ANSWER_WITHIN));
        let asked = match select(pin!(read_github(env, now)), late).await {
            Either::Left((asked, _)) => asked,
            Either::Right(_) => Asked::Late,
        };
        let light = github_light::lookup(&asked);
        GITHUB_LIGHT.with(|l| *l.borrow_mut() = Some((light.clone(), now)));
        light
    }

    async fn read_github(env: &Env, now: u64) -> Asked {
        let request = github_app::read_only_token_request;
        let (api, repo, token) = match installation_token(env, now, request).await {
            Ok(minted) => minted,
            Err(answer) => return Asked::NoToken(answer),
        };
        let path = github_light::path(&repo);
        match github_call(&api, &token, Method::Get, &path, None).await {
            Ok((status, _)) => Asked::Read(status),
            Err(_) => Asked::NoAnswer,
        }
    }

    /// The account service's answer about stuck deletions, over its binding:
    /// the status and the body.
    async fn ask_account_service(env: &Env) -> std::result::Result<(u16, String), String> {
        let service = env.service("ACCOUNT").map_err(|e| e.to_string())?;
        let mut answer = service
            .fetch(deletions::url(), None)
            .await
            .map_err(|e| e.to_string())?;
        let body = answer.text().await.map_err(|e| e.to_string())?;
        Ok((answer.status_code(), body))
    }

    /// A live product's public `/infoz` at `address`: the status and the
    /// body, or why there is none within [`watched::ANSWER_WITHIN`].
    async fn ask_product(address: &str) -> std::result::Result<(u16, String), String> {
        let url: Url = address.parse().map_err(|_| "bad address".to_string())?;
        let answer = async {
            let mut answer = Fetch::Url(url).send().await.map_err(|e| e.to_string())?;
            let body = answer.text().await.map_err(|e| e.to_string())?;
            Ok((answer.status_code(), body))
        };
        let late = Delay::from(Duration::from_secs(watched::ANSWER_WITHIN));
        match select(pin!(answer), late).await {
            Either::Left((said, _)) => said,
            Either::Right(_) => Err(format!("no answer in {} seconds", watched::ANSWER_WITHIN)),
        }
    }

    /// `GET /api/v1/checks[/<id>]`: the lights, worked out from the
    /// reports on every request, so a report shows as soon as it lands.
    async fn handle_checks(env: &Env, id: Option<&str>, now: u64) -> Result<Response> {
        match build_report(env, now).await {
            Ok(report) => json_response(api::checks_answer(&report, id)),
            Err(answer) => json_response(answer),
        }
    }

    /// A job's latest report from operate's private bucket, or `None`
    /// before its first run.
    async fn read_job_report(env: &Env, job: &str) -> Result<Option<String>> {
        let object = env
            .bucket("JOB_REPORTS")?
            .get(format!("reports/{job}.json"))
            .execute()
            .await?;
        match object.as_ref().and_then(worker::Object::body) {
            Some(body) => body.text().await.map(Some),
            None => Ok(None),
        }
    }

    /// `/api/jobs/<job>/run`: `POST` asks the job engine or the job runner to
    /// run a job now, over its binding, and `GET` asks the runner whether it
    /// is still running (pane decision 0006). For a signed-in person only,
    /// never a service token.
    async fn handle_job_run(
        env: &Env,
        req: &Request,
        (job, runs): (&str, Runs),
        actor: &str,
    ) -> Result<Response> {
        if !privacy::is_person(actor) {
            return json_response(ApiResponse::error(403, "only a person can start a job"));
        }
        let method = req.method();
        if method == Method::Post {
            if !sends_json(req) {
                return json_response(ApiResponse::error(415, "send it as application/json"));
            }
        } else if method != Method::Get || !runs.can_be_followed() {
            return json_response(ApiResponse::error(405, "use POST"));
        }
        match ask_to_run(env, method, job, runs).await {
            Ok((status, body)) => json_response(ApiResponse { status, body }),
            Err(e) => {
                worker::console_log!("{} call failed: {e}", runs.binding());
                json_response(ApiResponse::error(
                    502,
                    "what runs this check didn't answer",
                ))
            }
        }
    }

    /// Whether the body is said to be JSON, which a cross-site form can't do.
    fn sends_json(req: &Request) -> bool {
        req.headers()
            .get("content-type")
            .ok()
            .flatten()
            .is_some_and(|t| t.starts_with("application/json"))
    }

    /// The answer of the Worker that runs `job`: the status and the body.
    async fn ask_to_run(env: &Env, method: Method, job: &str, runs: Runs) -> Result<(u16, String)> {
        let mut init = RequestInit::new();
        init.with_method(method);
        let mut answer = env
            .service(runs.binding())?
            .fetch(runs.url(job), Some(init))
            .await?;
        Ok((answer.status_code(), answer.text().await?))
    }

    thread_local! {
        /// GitHub's OIDC signing keys and when they were fetched (seconds).
        static GITHUB_KEYS: std::cell::RefCell<Option<(Value, u64)>> =
            const { std::cell::RefCell::new(None) };
    }

    /// GitHub's OIDC signing key `kid`, from this isolate's copy while it
    /// is under ten minutes old, otherwise fetched again.
    async fn github_key(kid: &str, now: u64) -> std::result::Result<Value, String> {
        let cached = GITHUB_KEYS.with(|k| k.borrow().clone());
        if let Some((keys, at)) = cached
            && now.saturating_sub(at) < 600
            && let Some(key) = access::find_jwk(&keys, kid)
        {
            return Ok(key);
        }
        let url: Url = reports::GITHUB_JWKS_URL
            .parse()
            .map_err(|_| "bad JWKS URL".to_string())?;
        let mut resp = Fetch::Url(url)
            .send()
            .await
            .map_err(|e| format!("fetching GitHub's keys: {e}"))?;
        if resp.status_code() != 200 {
            return Err(format!(
                "GitHub's keys answered HTTP {}",
                resp.status_code()
            ));
        }
        let keys: Value = resp
            .json()
            .await
            .map_err(|_| "GitHub's keys aren't JSON".to_string())?;
        let key = access::find_jwk(&keys, kid);
        GITHUB_KEYS.with(|k| *k.borrow_mut() = Some((keys, now)));
        key.ok_or_else(|| "the token's signing key isn't GitHub's".to_string())
    }

    /// `POST /api/reports`: one finished run from `pane-report.yml`, proved
    /// by its GitHub Actions OIDC token, kept in pane's own database.
    async fn handle_report(env: &Env, mut req: Request, now: u64) -> Result<Response> {
        let auth = req.headers().get("Authorization").ok().flatten();
        let Some(token) = auth.as_deref().and_then(|a| a.strip_prefix("Bearer ")) else {
            return json_response(ApiResponse::error(
                401,
                "send the job's OIDC token as a Bearer token",
            ));
        };
        let parsed = match access::parse_jwt(token) {
            Ok(p) => p,
            Err(e) => return json_response(ApiResponse::error(401, &e.message)),
        };
        let claims = match reports::read_claims(token) {
            Ok(c) => c,
            Err(why) => return json_response(ApiResponse::error(401, &why)),
        };
        if let Err(why) = reports::check_claims(&claims, now) {
            return json_response(ApiResponse::error(403, &why));
        }
        let key = match github_key(&parsed.kid, now).await {
            Ok(k) => k,
            Err(why) => return json_response(ApiResponse::error(401, &why)),
        };
        if !webcrypto::verify_rs256(&key, parsed.signing_input.as_bytes(), &parsed.signature).await
        {
            return json_response(ApiResponse::error(401, "the token's signature is wrong"));
        }
        let health = match snapshot_health(env).await {
            Ok(h) => h,
            Err(answer) => return json_response(answer),
        };
        let text = req.text().await.unwrap_or_default();
        let report = match reports::check_body(&text, &lights::workflows(&health), now) {
            Ok(r) => r,
            Err(why) => return json_response(ApiResponse::error(400, &why)),
        };
        let db = match ProductDb::open(env) {
            Ok(db) => db,
            Err(e) => return json_response(ApiResponse::error(503, &e.to_string())),
        };
        let current = match db
            .first::<reports::LatestRow>(&Select::all(&reports::LATEST).filter(
                "workflow",
                Op::Eq,
                report.workflow.as_str(),
            ))
            .await
        {
            Ok(c) => c,
            Err(e) => return json_response(ApiResponse::error(503, &e.to_string())),
        };
        let at = i64::try_from(report.finished_at).unwrap_or_default();
        let received = i64::try_from(now).unwrap_or_default();
        let mut writes: Vec<Write> = vec![
            Insert::row(&reports::REPORTS)
                .value("workflow", report.workflow.as_str())
                .value("run_url", report.run_url.as_str())
                .value("conclusion", report.conclusion.as_str())
                .value("finished_at", at)
                .value("received_at", received)
                .value("detail", report.detail.clone())
                .or_update(&["conclusion", "finished_at", "received_at", "detail"])
                .into(),
            Delete::rows(&reports::REPORTS)
                .filter("workflow", Op::Eq, report.workflow.as_str())
                .filter("finished_at", Op::Lt, reports::keep_after(now))
                .into(),
        ];
        let newest = reports::is_newer(&report, current.as_ref());
        if newest {
            writes.push(
                Insert::row(&reports::LATEST)
                    .value("workflow", report.workflow.as_str())
                    .value("run_url", report.run_url.as_str())
                    .value("conclusion", report.conclusion.as_str())
                    .value("finished_at", at)
                    .value("received_at", received)
                    .value("detail", report.detail.clone())
                    .or_update(&[
                        "run_url",
                        "conclusion",
                        "finished_at",
                        "received_at",
                        "detail",
                    ])
                    .into(),
            );
        }
        if let Err(e) = db.write(&writes).await {
            return json_response(ApiResponse::error(503, &e.to_string()));
        }
        json_response(ApiResponse {
            status: 200,
            body: serde_json::json!({ "kept": true, "latest": newest }).to_string(),
        })
    }

    #[wasm_bindgen::prelude::wasm_bindgen]
    extern "C" {
        /// The privacy inbox Worker's default entrypoint, seen over RPC
        /// (`design_system/privacy_inbox/src/rpc.rs`).
        #[wasm_bindgen(extends = js_sys::Object)]
        type PrivacyInbox;

        #[wasm_bindgen(method, catch)]
        fn open_requests(this: &PrivacyInbox) -> std::result::Result<Promise, JsValue>;

        #[wasm_bindgen(method, catch)]
        fn close_request(
            this: &PrivacyInbox,
            id: String,
            how: String,
        ) -> std::result::Result<Promise, JsValue>;
    }

    /// `GET /api/privacy/requests` lists the open privacy@ requests and
    /// `POST /api/privacy/requests/<id>/close` (`{"how": "answered"}` or
    /// `"spam"`) closes one, for a signed-in person only, never a service
    /// token (design_system decision 0005). Both call the inbox over its
    /// `PRIVACY_INBOX` service binding.
    async fn handle_privacy(
        mut req: Request,
        env: &Env,
        target: privacy::Target<'_>,
        actor: &str,
    ) -> Result<Response> {
        if !privacy::is_person(actor) {
            return json_response(ApiResponse::error(
                403,
                "privacy requests are for people only",
            ));
        }
        let Ok(binding) = env.service("PRIVACY_INBOX") else {
            return json_response(ApiResponse::error(
                503,
                "the privacy inbox isn't bound to pane (PRIVACY_INBOX in wrangler.toml)",
            ));
        };
        let inbox: PrivacyInbox = binding.into_rpc();
        let call = match target {
            privacy::Target::List => {
                if req.method() != Method::Get {
                    return json_response(ApiResponse::error(405, "use GET"));
                }
                inbox.open_requests()
            }
            privacy::Target::Close(id) => {
                if req.method() != Method::Post {
                    return json_response(ApiResponse::error(405, "use POST"));
                }
                // A JSON body only, so a cross-site form can't post here.
                let json = sends_json(&req);
                let body = req.json::<privacy::CloseBody>().await;
                let (true, Ok(body)) = (json, body) else {
                    return json_response(ApiResponse::error(
                        400,
                        "send {\"how\": \"answered\"} or {\"how\": \"spam\"} as JSON",
                    ));
                };
                inbox.close_request(id.to_string(), body.how.name().to_string())
            }
        };
        let answer = match call {
            Ok(promise) => JsFuture::from(promise).await,
            Err(e) => Err(e),
        };
        match answer {
            Ok(text) => json_response(ApiResponse {
                status: 200,
                body: text.as_string().unwrap_or_default(),
            }),
            Err(e) => {
                worker::console_log!("privacy inbox call failed: {e:?}");
                json_response(ApiResponse::error(502, "the privacy inbox failed"))
            }
        }
    }

    #[wasm_bindgen::prelude::wasm_bindgen]
    extern "C" {
        /// A product's API Worker's default entrypoint, seen over RPC
        /// (`sparkhill/blue_eel_manage_worker/src/rpc.rs`).
        #[wasm_bindgen(extends = js_sys::Object)]
        type ProductApi;

        #[wasm_bindgen(method, catch)]
        fn attention(this: &ProductApi) -> std::result::Result<Promise, JsValue>;
    }

    /// `GET /api/v1/products`: how many things wait for each product's
    /// admin, asked now (standards decision 0055 item 8). A product that
    /// can't be asked is a row that says so, never an error for the rest.
    async fn handle_products(env: &Env, now: u64) -> Result<Response> {
        let time = lights::format_time(now);
        let today = time.split('T').next().unwrap_or_default();
        let mut rows = Vec::new();
        for product in &products::PRODUCTS {
            let answer = ask_attention(env, product).await;
            rows.push(products::row(product, answer.as_deref(), today));
        }
        json_response(ApiResponse {
            status: 200,
            body: serde_json::to_string(&rows)?,
        })
    }

    /// What `product` says waits for its admin. The log never holds the
    /// answer.
    async fn ask_attention(env: &Env, product: &Product) -> Option<String> {
        let Ok(binding) = env.service(product.binding) else {
            worker::console_log!("{} isn't bound to pane", product.binding);
            return None;
        };
        let api: ProductApi = binding.into_rpc();
        let answer = match api.attention() {
            Ok(promise) => JsFuture::from(promise).await,
            Err(e) => Err(e),
        };
        answer
            .inspect_err(|e| worker::console_log!("asking {} failed: {e:?}", product.name))
            .ok()?
            .as_string()
    }

    #[event(fetch)]
    async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
        let method = req.method().as_ref().to_string();
        let path = req.path();
        if redirect::is_public_bypass(&method, &path) {
            return serve_asset(&env, req, "no-store", false).await;
        }
        if path == reports::REPORTS_PATH {
            // Outside Access: the job's OIDC token is this route's check.
            if method != "POST" {
                return json_response(ApiResponse::error(405, "use POST"));
            }
            return handle_report(&env, req, now_secs()).await;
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
        let actor = match webcrypto::verify(&policy, assertion, now).await {
            Ok(actor) => actor,
            Err(err) => return handle_access_error(&req, &method, &path, &policy, &err),
        };
        if let Some(target) = privacy::target(&path) {
            return handle_privacy(req, &env, target, &actor).await;
        }
        if let Some(job) = job_runs::target(&path) {
            return handle_job_run(&env, &req, job, &actor).await;
        }
        if path == products::PRODUCTS_URL {
            if !matches!(method.as_str(), "GET" | "HEAD") {
                return json_response(ApiResponse::error(405, "use GET"));
            }
            return handle_products(&env, now).await;
        }
        if path.starts_with("/api/github/") {
            if method != "GET" {
                return json_response(ApiResponse::error(405, "use GET"));
            }
            if path == pane_model::queue::READY_URL {
                return handle_ready(&env).await;
            }
            let folders = path
                .strip_prefix("/api/github")
                .and_then(|p| p.strip_prefix(touched::FOLDERS_PATH));
            if let Some(list) = folders {
                return handle_folders(&env, list, now).await;
            }
            return handle_github_read(&env, &req, now).await;
        }
        if let Some(id) = api::checks_target(&path) {
            if !matches!(method.as_str(), "GET" | "HEAD") {
                return json_response(ApiResponse::error(405, "use GET"));
            }
            return handle_checks(&env, id, now).await;
        }
        if path == SCALE_URL {
            if !matches!(method.as_str(), "GET" | "HEAD") {
                return json_response(ApiResponse::error(405, "use GET"));
            }
            return handle_scale(&env).await;
        }
        if let Some(job) = api::job_target(&path) {
            if !matches!(method.as_str(), "GET" | "HEAD") {
                return json_response(ApiResponse::error(405, "use GET"));
            }
            let report = read_job_report(&env, job).await.map_err(|e| e.to_string());
            return json_response(api::job_answer(report));
        }
        if api::is_api(&path) {
            json_response(api::route(&method, &path))
        } else {
            serve_asset(&env, req, "private, no-store", true).await
        }
    }
}
