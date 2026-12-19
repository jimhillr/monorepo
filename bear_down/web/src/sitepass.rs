//! The site pass for live scores and the odds API (cost decision 0005): on
//! bear-down.jimhillr.com the page runs Cloudflare Turnstile's invisible
//! widget (action `api-pass`), trades its token for a 15-minute pass at the
//! live Worker's `POST /v1/pass`, keeps the pass in memory only, and sends
//! it as `Authorization: Bearer` when it reads the scores or the odds
//! (`odds.rs`). No cookie and no storage. Turnstile's script loads only when
//! the page first reads either. The rules (who uses a pass, when to renew)
//! are in `live.rs`.

use std::cell::RefCell;

use js_sys::{Function, Object, Promise, Reflect};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;

use crate::live::{self, Pass};

const SCRIPT: &str = "https://challenges.cloudflare.com/turnstile/v0/api.js?render=explicit";
/// Give up on Turnstile after this long and read without a pass.
const TOKEN_TIMEOUT_MS: i32 = 15_000;

thread_local! {
    static PASS: RefCell<Option<Pass>> = const { RefCell::new(None) };
    static LOADED: RefCell<bool> = const { RefCell::new(false) };
}

fn js(e: JsValue) -> String {
    format!("{e:?}")
}

/// Forgets the pass, after the Worker refused it.
pub fn forget() {
    PASS.with(|p| p.borrow_mut().take());
}

/// A fresh pass: the one in memory, or a new one.
pub async fn pass() -> Result<String, String> {
    let now = js_sys::Date::now();
    if let Some(p) = PASS.with(|p| p.borrow().clone()).filter(|p| p.fresh(now)) {
        return Ok(p.pass);
    }
    let token = token().await?;
    let fresh = mint(&token).await?;
    let out = fresh.pass.clone();
    PASS.with(|p| *p.borrow_mut() = Some(fresh));
    Ok(out)
}

/// Trades a Turnstile token for a pass.
async fn mint(token: &str) -> Result<Pass, String> {
    let window = web_sys::window().ok_or("no browser window")?;
    let init = web_sys::RequestInit::new();
    init.set_method("POST");
    init.set_mode(web_sys::RequestMode::Cors);
    init.set_credentials(web_sys::RequestCredentials::Omit);
    init.set_cache(web_sys::RequestCache::NoStore);
    let headers = Object::new();
    Reflect::set(&headers, &"Content-Type".into(), &"application/json".into()).map_err(js)?;
    init.set_headers(&headers);
    let body = serde_json::json!({ "token": token }).to_string();
    init.set_body(&JsValue::from_str(&body));
    let response: web_sys::Response =
        JsFuture::from(window.fetch_with_str_and_init(live::PASS_URL, &init))
            .await
            .map_err(js)?
            .dyn_into()
            .map_err(js)?;
    let text = JsFuture::from(response.text().map_err(js)?)
        .await
        .map_err(js)?
        .as_string()
        .unwrap_or_default();
    if !response.ok() {
        return Err(format!("no site pass: {}", response.status()));
    }
    Pass::parse(&text)
}

/// Loads Turnstile's script once.
async fn load() -> Result<(), String> {
    if LOADED.with(|l| *l.borrow()) {
        return Ok(());
    }
    let document = web_sys::window()
        .and_then(|w| w.document())
        .ok_or("no document")?;
    let script = document.create_element("script").map_err(js)?;
    script.set_attribute("src", SCRIPT).map_err(js)?;
    script.set_attribute("async", "").map_err(js)?;
    let done = Promise::new(&mut |resolve, reject| {
        let _ = Reflect::set(&script, &"onload".into(), &resolve);
        let _ = Reflect::set(&script, &"onerror".into(), &reject);
    });
    document
        .head()
        .ok_or("no head")?
        .append_child(&script)
        .map_err(js)?;
    with_timeout(done).await?;
    LOADED.with(|l| *l.borrow_mut() = true);
    Ok(())
}

/// Runs the invisible widget once and answers its token.
async fn token() -> Result<String, String> {
    load().await?;
    let window = web_sys::window().ok_or("no browser window")?;
    let turnstile = Reflect::get(&window, &"turnstile".into()).map_err(js)?;
    if turnstile.is_undefined() {
        return Err("Turnstile didn't load".to_string());
    }
    let document = window.document().ok_or("no document")?;
    let holder = document.create_element("div").map_err(js)?;
    holder.set_attribute("hidden", "").map_err(js)?;
    document
        .body()
        .ok_or("no body")?
        .append_child(&holder)
        .map_err(js)?;
    let render: Function = Reflect::get(&turnstile, &"render".into())
        .map_err(js)?
        .dyn_into()
        .map_err(js)?;
    let mut widget = JsValue::UNDEFINED;
    let got = Promise::new(&mut |resolve, reject| {
        let options = Object::new();
        let _ = Reflect::set(&options, &"sitekey".into(), &live::TURNSTILE_SITEKEY.into());
        let _ = Reflect::set(&options, &"action".into(), &"api-pass".into());
        let _ = Reflect::set(&options, &"callback".into(), &resolve);
        let _ = Reflect::set(&options, &"error-callback".into(), &reject);
        let _ = Reflect::set(&options, &"expired-callback".into(), &reject);
        let _ = Reflect::set(&options, &"timeout-callback".into(), &reject);
        widget = render
            .call2(&turnstile, &holder, &options)
            .unwrap_or(JsValue::UNDEFINED);
    });
    let token = with_timeout(got).await;
    // One widget per token: take it away, then its holder.
    if let Ok(remove) =
        Reflect::get(&turnstile, &"remove".into()).and_then(|f| f.dyn_into::<Function>())
    {
        let _ = remove.call1(&turnstile, &widget);
    }
    holder.remove();
    token?
        .as_string()
        .filter(|t| !t.is_empty())
        .ok_or_else(|| "Turnstile gave no token".to_string())
}

/// Waits for a promise, or fails after [`TOKEN_TIMEOUT_MS`].
async fn with_timeout(p: Promise) -> Result<JsValue, String> {
    let timeout = Promise::new(&mut |_, reject| {
        let fail = Closure::once_into_js(move || {
            let _ = reject.call1(&JsValue::NULL, &"timed out".into());
        });
        if let Some(window) = web_sys::window() {
            let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
                fail.unchecked_ref(),
                TOKEN_TIMEOUT_MS,
            );
        }
    });
    JsFuture::from(Promise::race(&js_sys::Array::of2(&p, &timeout)))
        .await
        .map_err(js)
}
