//! `jimhillr-pane`: pane's Cloudflare Worker. Workers static assets serve the
//! Dioxus build (`../web/dist/public`) for free, and `run_worker_first` in
//! `wrangler.toml` sends only `/api/*` here. Every `/api/*` request must pass
//! fail-closed Cloudflare Access JWT verification (`Cf-Access-Jwt-Assertion`)
//! against the team's JWKS before reaching [`api::route`].

pub mod access;
pub mod api;

#[cfg(target_arch = "wasm32")]
mod worker_glue {
    use crate::access::{self, AccessError, AccessPolicy};
    use crate::api::{self, ApiResponse};
    use worker::js_sys::{self, Array, Function, JSON, Object, Promise, Reflect, Uint8Array};
    use worker::wasm_bindgen::{JsCast, JsValue};
    use worker::wasm_bindgen_futures::JsFuture;
    use worker::{
        Context, Date, Env, Fetch, Headers, Method, Request, RequestInit, Response, Result, event,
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

    async fn fetch_jwks(url: &str) -> std::result::Result<serde_json::Value, AccessError> {
        let run = async {
            let h = Headers::new();
            h.set("Accept", "application/json")?;
            let mut init = RequestInit::new();
            init.with_method(Method::Get).with_headers(h);
            let req = Request::new_with_init(url, &init)?;
            let mut resp = Fetch::Request(req).send().await?;
            if !(200..300).contains(&resp.status_code()) {
                return Ok::<_, worker::Error>(None);
            }
            let v: serde_json::Value = resp.json().await.unwrap_or_default();
            Ok(Some(v))
        };
        run.await
            .map_err(|e| AccessError::bad_gateway(format!("fetching Access certs: {e}")))?
            .ok_or_else(|| {
                AccessError::bad_gateway("Cloudflare Access certs endpoint refused request")
            })
    }

    async fn verify_rs256_jwk(
        jwk: &serde_json::Value,
        signing_input: &str,
        signature: &[u8],
    ) -> std::result::Result<bool, AccessError> {
        let run = async {
            let crypto = Reflect::get(&js_sys::global(), &"crypto".into())?;
            let subtle = Reflect::get(&crypto, &"subtle".into())?;
            let algo = Object::new();
            Reflect::set(&algo, &"name".into(), &"RSASSA-PKCS1-v1_5".into())?;
            Reflect::set(&algo, &"hash".into(), &"SHA-256".into())?;
            let usages = Array::of1(&"verify".into());
            let jwk_js = JSON::parse(&jwk.to_string())?;
            let import: Function = Reflect::get(&subtle, &"importKey".into())?.dyn_into()?;
            let import_args = Array::of5(&"jwk".into(), &jwk_js, &algo, &JsValue::FALSE, &usages);
            let key = JsFuture::from(Promise::from(import.apply(&subtle, &import_args)?)).await?;
            let verify: Function = Reflect::get(&subtle, &"verify".into())?.dyn_into()?;
            let verify_args = Array::of4(
                &"RSASSA-PKCS1-v1_5".into(),
                &key,
                &Uint8Array::from(signature).into(),
                &Uint8Array::from(signing_input.as_bytes()).into(),
            );
            let ok = JsFuture::from(Promise::from(verify.apply(&subtle, &verify_args)?)).await?;
            Ok::<_, JsValue>(ok.as_bool().unwrap_or(false))
        };
        run.await
            .map_err(|_| AccessError::unauthorized("WebCrypto RS256 verification failed"))
    }

    async fn verify_access(
        req: &Request,
        env: &Env,
        now: u64,
    ) -> std::result::Result<String, AccessError> {
        let policy = read_access_policy(env)?;
        let assertion = req.headers().get(access::ASSERTION_HEADER).ok().flatten();
        let (parsed, actor) = access::precheck_request(Ok(&policy), assertion.as_deref(), now)?;
        let jwks = fetch_jwks(&access::certs_url(&policy.team)).await?;
        let jwk = access::find_jwk(&jwks, &parsed.kid)
            .ok_or_else(|| AccessError::unauthorized("Access JWT signing key not found"))?;
        let valid = verify_rs256_jwk(&jwk, &parsed.signing_input, &parsed.signature).await?;
        if !valid {
            return Err(AccessError::unauthorized("invalid Access JWT signature"));
        }
        Ok(actor)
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
