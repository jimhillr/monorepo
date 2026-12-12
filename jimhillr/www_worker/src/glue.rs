//! The Workers runtime half: assets, KV, the Access cookie and the
//! response.

use std::cell::RefCell;

use auth_sdk_edge_flags::access::{self, AccessPolicy};
use auth_sdk_edge_flags::flags::{self, Cache};
use auth_sdk_edge_flags::kv::KvFlags;
use auth_sdk_edge_flags::webcrypto;
use worker::{Context, Date, Env, Headers, Request, Response, Result, Url, event};

use crate::edge::{self, FLAGS};

thread_local! {
    /// The flag states this isolate read last, reused for a minute.
    static CACHE: &'static RefCell<Cache> = Box::leak(Box::new(RefCell::new(Cache::default())));
}

fn var(env: &Env, name: &str) -> Option<String> {
    env.var(name).ok().map(|v| v.to_string())
}

/// Whether the visitor's Access cookie is valid for the `/preview`
/// application. Anything missing or wrong means no.
async fn previewer(req: &Request, env: &Env) -> bool {
    let Ok(policy) = AccessPolicy::from_vars(
        var(env, "ACCESS_TEAM").as_deref(),
        var(env, "ACCESS_AUD").as_deref(),
        var(env, "ACCESS_ALLOWED_EMAILS").as_deref(),
    ) else {
        return false;
    };
    let cookie = req.headers().get("Cookie").ok().flatten();
    let token = access::cookie_token(cookie.as_deref());
    if token.is_none() {
        return false;
    }
    let now = Date::now().as_millis() / 1000;
    webcrypto::verify(&policy, token, now).await.is_ok()
}

fn home(req: &Request) -> Result<Response> {
    let mut url: Url = req.url()?;
    url.set_path("/");
    url.set_query(None);
    // A redirect's headers are immutable, so build the response whole.
    let headers = Headers::new();
    headers.set("Location", url.as_str())?;
    headers.set("Cache-Control", "no-store")?;
    Ok(Response::empty()?.with_status(302).with_headers(headers))
}

#[event(fetch)]
async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    if edge::is_preview_path(&req.path()) {
        // Access let them in; the cookie now covers the whole host.
        return home(&req);
    }
    let cookie_req = req.clone()?;
    let mut asset = env.assets("ASSETS")?.fetch_request(req).await?;
    let content_type = asset.headers().get("Content-Type").ok().flatten();
    if asset.status_code() != 200 || !edge::is_html(content_type.as_deref()) {
        return Ok(asset);
    }
    let cache = CACHE.with(|c| *c);
    let store = env.kv("FLAGS").ok().map(KvFlags);
    let now_ms = Date::now().as_millis();
    let states = flags::load(store.as_ref(), FLAGS, cache, now_ms).await;
    let previewer = states.any_preview() && previewer(&cookie_req, &env).await;
    let html = asset.text().await?;
    let Ok(body) = edge::page(&html, &states, previewer) else {
        return Response::error("Service unavailable", 503);
    };
    let headers = Headers::new();
    for (name, value) in asset.headers().entries() {
        if !name.eq_ignore_ascii_case("content-length") {
            headers.set(&name, &value)?;
        }
    }
    headers.set("Cache-Control", edge::cache_control(&states))?;
    headers.set("Vary", "Cookie")?;
    Ok(Response::ok(body)?.with_headers(headers))
}
