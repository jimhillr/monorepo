//! The site pass for live scores and the odds API (cost decision 0005): on
//! bear-down.jimhillr.com the page runs Cloudflare Turnstile's invisible
//! widget (action `api-pass`), trades its token for a 15-minute pass at the
//! live Worker's `POST /v1/pass`, keeps the pass in memory, and sends
//! it as `Authorization: Bearer` when it reads the scores or the odds
//! (`odds.rs`). No cookie. As the page goes away it leaves a fresh pass in
//! the tab's `sessionStorage` ([`live::PASS_KEY`]), and the next page load
//! takes it out, so a reload shows scores without a new pass. It is there
//! only between the two, so a duplicated tab gets a pass of its own rather
//! than sharing one pass's 6 calls a minute. Turnstile's script loads only when
//! the page first needs a new pass. The rules (who uses a pass, when to renew)
//! are in `live.rs`. The scores and the odds both want a pass the moment the
//! page opens, so they share one request for it ([`pass`]).

use std::cell::{Cell, RefCell};

use js_sys::{Function, Object, Promise, Reflect};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::{JsFuture, future_to_promise};

use crate::live::{self, Pass};
use crate::live_poll::Miss;
use crate::session_storage;

const SCRIPT: &str = "https://challenges.cloudflare.com/turnstile/v0/api.js?render=explicit";
/// Give up on Turnstile after this long: a phone on a weak signal can take
/// more than 15 seconds to load it and answer.
const TOKEN_TIMEOUT_MS: i32 = 30_000;
/// Give up on our own service after this long. Without a limit, one request
/// that never ends would stop every later ask until a reload.
const ANSWER_TIMEOUT_MS: i32 = 10_000;
/// Keeps the widget's holder out of sight but laid out. Chromium slows the
/// timers of a frame in a `display: none` element, and a check that waits on
/// them can hang with no token and no error.
const HOLDER_CLASS: &str = "pass-check";

thread_local! {
    static PASS: RefCell<Option<Pass>> = const { RefCell::new(None) };
    static LOADED: RefCell<bool> = const { RefCell::new(false) };
    /// The request for a pass now under way, if one is.
    static ASKING: RefCell<Option<Promise>> = const { RefCell::new(None) };
    /// Why the last request got no pass.
    static MISSED: RefCell<Option<Miss>> = const { RefCell::new(None) };
    /// The pass this page took over from the page load before it.
    static TAKEN_OVER: RefCell<Option<String>> = const { RefCell::new(None) };
    /// What a read of the scores waits for now, for [`waiting`].
    static WAITING: Cell<&'static str> = const { Cell::new("") };
    /// Whether [`leave`] runs when the page goes away.
    static LEAVING: Cell<bool> = const { Cell::new(false) };
}

/// Says what is being waited for from now on: "check script", "check",
/// "pass" or "scores", as the codes name them.
pub fn waits_for(what: &'static str) {
    WAITING.with(|w| w.set(what));
}

/// The code for a read that has had no answer yet, such as "waiting check".
pub fn waiting() -> String {
    WAITING
        .with(|w| format!("waiting {}", w.get()))
        .trim_end()
        .to_string()
}

fn js(e: JsValue) -> String {
    format!("{e:?}")
}

/// `at`, and what `e` says when that is a short code, such as Turnstile's
/// `300030` or our own `timeout`: "check 300030". Never a browser's own error
/// text, which the page would show as it is.
pub fn code(at: &str, e: &JsValue) -> String {
    let what = e
        .as_string()
        .filter(|s| (1..=16).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_alphanumeric()));
    what.map_or_else(|| at.to_string(), |what| format!("{at} {what}"))
}

impl From<String> for Miss {
    fn from(e: String) -> Self {
        Self::Other(e)
    }
}

impl From<&str> for Miss {
    fn from(e: &str) -> Self {
        Self::Other(e.to_string())
    }
}

/// Forgets `refused`, after the Worker refused it. A newer pass, asked for
/// since, stays.
pub fn forget(refused: &str) {
    // A page the browser's Back button brought back may have left it.
    if let Some(storage) = session_storage() {
        let _ = storage.remove_item(live::PASS_KEY);
    }
    PASS.with(|p| p.borrow_mut().take_if(|p| p.pass == refused));
}

/// Whether a new pass may help after `miss` on `pass`: when the Worker
/// refused it, and when it is asked too often with a pass from the page load
/// before, whose calls count too. A fan who reloads a few times in a minute
/// then gets a new pass, as every page load did before, and no wait. A pass
/// this page got itself is not replaced for that, so it happens once.
pub fn replaces(miss: &Miss, pass: &str) -> bool {
    match miss {
        Miss::Refused => true,
        Miss::SlowDown => TAKEN_OVER.with(|t| t.borrow().as_deref() == Some(pass)),
        Miss::Other(_) => false,
    }
}

/// The pass in memory, or the one the page load before left, if it is still
/// fresh.
fn kept() -> Option<String> {
    let now = js_sys::Date::now();
    if let Some(pass) = PASS.with(|p| p.borrow().clone()).filter(|p| p.fresh(now)) {
        return Some(pass.pass);
    }
    let pass = take_over(now)?;
    TAKEN_OVER.with(|t| *t.borrow_mut() = Some(pass.pass.clone()));
    PASS.with(|p| *p.borrow_mut() = Some(pass.clone()));
    Some(pass.pass)
}

/// Takes the pass the page load before left out of the tab's storage.
fn take_over(now_ms: f64) -> Option<Pass> {
    let storage = session_storage()?;
    let left = storage.get_item(live::PASS_KEY).ok().flatten()?;
    let _ = storage.remove_item(live::PASS_KEY);
    Pass::left(&left, now_ms)
}

/// Takes over the pass the page load before left, though this page doesn't
/// need one yet, so it stays out of storage while the page is open.
pub fn take() {
    leave_on_pagehide();
    let _ = kept();
}

/// Leaves a fresh pass for the next page load in this tab. Without storage
/// the next one gets a new pass.
fn leave() {
    let now = js_sys::Date::now();
    let pass = PASS.with(|p| p.borrow().clone()).filter(|p| p.fresh(now));
    if let (Some(pass), Some(storage)) = (pass, session_storage()) {
        let _ = storage.set_item(live::PASS_KEY, &pass.to_text());
    }
}

/// Runs [`leave`] whenever the page goes away, from the first pass on.
/// `pagehide` rather than `unload`, which would keep the page out of the
/// browser's Back cache.
fn leave_on_pagehide() {
    if LEAVING.with(|l| l.replace(true)) {
        return;
    }
    if let Some(window) = web_sys::window() {
        let leave = Closure::<dyn FnMut()>::new(leave).into_js_value();
        let _ = window.add_event_listener_with_callback("pagehide", leave.unchecked_ref());
    }
}

/// A fresh pass: the one in memory, the one the page load before left, or a
/// new one. Callers that ask while a
/// request is under way wait for that one, so opening the page runs
/// Turnstile once and spends one of the client's passes for the hour.
pub async fn pass() -> Result<String, Miss> {
    leave_on_pagehide();
    if let Some(pass) = kept() {
        return Ok(pass);
    }
    let asking = ASKING.with(|a| {
        a.borrow_mut()
            .get_or_insert_with(|| future_to_promise(ask()))
            .clone()
    });
    JsFuture::from(asking).await.map_err(js)?;
    kept().ok_or_else(|| {
        MISSED
            .with(|m| m.borrow().clone())
            .unwrap_or_else(|| "no site pass".into())
    })
}

/// Gets a new pass and keeps it, or keeps why there is none. It never
/// rejects, so a caller that stops waiting leaves no error behind.
async fn ask() -> Result<JsValue, JsValue> {
    let new = async { mint(&token().await?).await }.await;
    let (pass, missed) = match new {
        Ok(p) => (Some(p), None),
        Err(e) => (None, Some(e)),
    };
    PASS.with(|p| *p.borrow_mut() = pass);
    MISSED.with(|m| *m.borrow_mut() = missed);
    ASKING.with(|a| a.borrow_mut().take());
    Ok(JsValue::UNDEFINED)
}

/// Trades a Turnstile token for a pass.
async fn mint(token: &str) -> Result<Pass, Miss> {
    waits_for("pass");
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
        answered(window.fetch_with_str_and_init(live::PASS_URL, &init))
            .await
            .map_err(|e| code("pass", &e))?
            .dyn_into()
            .map_err(js)?;
    let text = answered(response.text().map_err(js)?)
        .await
        .map_err(|e| code("pass", &e))?
        .as_string()
        .unwrap_or_default();
    if response.status() == 429 {
        return Err(Miss::SlowDown);
    }
    if !response.ok() {
        return Err(format!("pass {}", response.status()).into());
    }
    Ok(Pass::parse(&text)?)
}

/// Loads Turnstile's script once.
async fn load() -> Result<(), String> {
    if LOADED.with(|l| *l.borrow()) {
        return Ok(());
    }
    waits_for("check script");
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
    within(done, TOKEN_TIMEOUT_MS)
        .await
        .map_err(|e| code("check script", &e))?;
    LOADED.with(|l| *l.borrow_mut() = true);
    Ok(())
}

/// Runs the invisible widget once and answers its token.
async fn token() -> Result<String, String> {
    load().await?;
    waits_for("check");
    let window = web_sys::window().ok_or("no browser window")?;
    let turnstile = Reflect::get(&window, &"turnstile".into()).map_err(js)?;
    if turnstile.is_undefined() {
        return Err("check script".to_string());
    }
    let document = window.document().ok_or("no document")?;
    let holder = document.create_element("div").map_err(js)?;
    holder.set_class_name(HOLDER_CLASS);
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
        // Called instead of the error callback on a browser Turnstile can't
        // run in, which was silence before.
        let unsupported = Closure::once_into_js(move || {
            let _ = reject.call1(&JsValue::NULL, &"unsupported".into());
        });
        let _ = Reflect::set(&options, &"unsupported-callback".into(), &unsupported);
        widget = render
            .call2(&turnstile, &holder, &options)
            .unwrap_or(JsValue::UNDEFINED);
    });
    let token = within(got, TOKEN_TIMEOUT_MS)
        .await
        .map_err(|e| code("check", &e));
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
        .ok_or_else(|| "check empty".to_string())
}

/// Waits for our own service's answer, or fails after [`ANSWER_TIMEOUT_MS`].
pub async fn answered(p: Promise) -> Result<JsValue, JsValue> {
    within(p, ANSWER_TIMEOUT_MS).await
}

/// Waits for a promise, or fails with `timeout` after `ms`.
async fn within(p: Promise, ms: i32) -> Result<JsValue, JsValue> {
    let timeout = Promise::new(&mut |_, reject| {
        let fail = Closure::once_into_js(move || {
            let _ = reject.call1(&JsValue::NULL, &"timeout".into());
        });
        if let Some(window) = web_sys::window() {
            let _ = window
                .set_timeout_with_callback_and_timeout_and_arguments_0(fail.unchecked_ref(), ms);
        }
    });
    JsFuture::from(Promise::race(&js_sys::Array::of2(&p, &timeout))).await
}
