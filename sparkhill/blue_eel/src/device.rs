//! Blue Eel's calls into its own JavaScript, with no `eval`.
//!
//! Dioxus's `document::eval` runs a string of JavaScript with
//! `new Function()`, which needs `'unsafe-eval'` in the Content Security
//! Policy (SPK-T15 in `../docs/threat.toml`). Blue Eel instead keeps all
//! its JavaScript in module files, `device.js`, `canvas.js` and `bevy.js`
//! beside this one, which wasm-bindgen bundles and the page loads from
//! Blue Eel's own origin, so `script-src 'self'` covers them.
//!
//! The app still calls `eval` (so the pretend device in `test_device.rs`
//! answers it in tests), but what it passes is a *call*: JSON naming one
//! or more of those files' functions and their arguments, built here, never
//! code. In the browser `WebDevice` runs each call in order and answers
//! with what the last returned, and in the native app's window
//! `NativeDevice` (`device/native.rs`) does the same; anything else is
//! refused, never run.

use serde::Serialize;
use serde_json::Value;

/// A call of `name` (one of `device.js`', `canvas.js`' or `bevy.js`'
/// calls) with `args`: a tuple for several arguments, one value for one,
/// `()` for none.
#[must_use]
pub fn call(name: &str, args: impl Serialize) -> String {
    let mut step = vec![Value::from(name)];
    match serde_json::to_value(args).unwrap_or(Value::Null) {
        Value::Null => {}
        Value::Array(many) => step.extend(many),
        one => step.push(one),
    }
    Value::Array(vec![Value::Array(step)]).to_string()
}

/// The calls of each of `calls`, one after the other; the answer is the
/// last one's.
#[must_use]
pub fn then(calls: &[String]) -> String {
    Value::Array(calls.iter().flat_map(|c| steps(c)).collect()).to_string()
}

/// The call that returns what `localStorage` keeps under `key`, or "".
#[must_use]
pub fn local_get(key: &str) -> String {
    call("store.get", ("local", key))
}

/// The call that sets each `(key, value)` in `localStorage`, or removes
/// the key when its value is `None`. Blocked storage is skipped quietly.
#[must_use]
pub fn local_write(pairs: &[(&str, Option<&str>)]) -> String {
    call("store.write", ("local", pairs))
}

/// The call that keeps `value` under `key` in `localStorage`.
#[must_use]
pub fn local_set(key: &str, value: &str) -> String {
    local_write(&[(key, Some(value))])
}

/// The call that removes `key` from `localStorage`.
#[must_use]
pub fn local_remove(key: &str) -> String {
    local_write(&[(key, None)])
}

/// The call that keeps `value` under `key` in `sessionStorage`.
#[must_use]
pub fn tab_set(key: &str, value: &str) -> String {
    call("store.write", ("session", [(key, Some(value))]))
}

/// The call that returns what `sessionStorage` keeps under `key`, or "".
#[must_use]
pub fn tab_get(key: &str) -> String {
    call("store.get", ("session", key))
}

/// The call that removes `key` from `sessionStorage`.
#[must_use]
pub fn tab_remove(key: &str) -> String {
    call("store.write", ("session", [(key, None::<&str>)]))
}

/// The call that returns what `sessionStorage` keeps under `key`, once:
/// it is removed. "" when there is none.
#[must_use]
pub fn tab_take(key: &str) -> String {
    call("store.take", ("session", key))
}

/// The steps of a call made by [`call`] or [`then`]; none for anything
/// else.
fn steps(call: &str) -> Vec<Value> {
    match serde_json::from_str::<Value>(call) {
        Ok(Value::Array(steps)) if steps.iter().all(is_step) => steps,
        _ => Vec::new(),
    }
}

/// Whether `step` is `[name, args...]`.
fn is_step(step: &Value) -> bool {
    step.as_array()
        .and_then(|s| s.first())
        .is_some_and(Value::is_string)
}

/// The file that answers the call `name`.
#[cfg(any(target_arch = "wasm32", feature = "native", test))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum File {
    Device,
    Canvas,
    Bevy,
}

#[cfg(any(target_arch = "wasm32", feature = "native", test))]
fn file_for(name: &str) -> File {
    if name.starts_with("canvas.") {
        File::Canvas
    } else if name.starts_with("bevy.") {
        File::Bevy
    } else {
        File::Device
    }
}

#[cfg(target_arch = "wasm32")]
pub use web::WebDevice;

#[cfg(feature = "native")]
mod native;
#[cfg(feature = "native")]
pub use native::NativeDevice;

#[cfg(target_arch = "wasm32")]
mod web {
    use super::{File, Value, file_for, steps};
    use dioxus::document::{
        Document, Eval, EvalError, Evaluator, LinkProps, MetaProps, ScriptProps, StyleProps,
    };
    use dioxus::signals::Owner;
    use dioxus::web::WebDocument;
    use std::cell::RefCell;
    use std::rc::Rc;
    use std::task::{Context, Poll, Waker};
    use wasm_bindgen::prelude::*;
    use wasm_bindgen_futures::JsFuture;

    #[wasm_bindgen(module = "/src/device.js")]
    extern "C" {
        #[wasm_bindgen(catch, js_name = run)]
        fn run_device(name: &str, args: &JsValue) -> Result<JsValue, JsValue>;
    }

    #[wasm_bindgen(module = "/src/canvas.js")]
    extern "C" {
        #[wasm_bindgen(catch, js_name = run)]
        fn run_canvas(name: &str, args: &JsValue) -> Result<JsValue, JsValue>;
    }

    #[wasm_bindgen(module = "/src/bevy.js")]
    extern "C" {
        #[wasm_bindgen(catch, js_name = run)]
        fn run_bevy(name: &str, args: &JsValue) -> Result<JsValue, JsValue>;
    }

    /// The browser's document, with `eval` running Blue Eel's calls
    /// (`device.rs`) instead of code. Everything else is Dioxus's.
    pub struct WebDevice;

    impl Document for WebDevice {
        fn eval(&self, js: String) -> Eval {
            let owner = Owner::default();
            let shared = Rc::new(RefCell::new(Shared::default()));
            let eval =
                Eval::new(owner.insert(Box::new(Running(shared.clone())) as Box<dyn Evaluator>));
            shared.borrow_mut().owner = Some(owner);
            wasm_bindgen_futures::spawn_local(async move {
                let result = run(&js).await;
                let mut s = shared.borrow_mut();
                s.result = Some(result);
                if let Some(waker) = s.waker.take() {
                    waker.wake();
                } else {
                    // Nobody is waiting for the answer: let it go.
                    let owner = s.owner.take();
                    drop(s);
                    drop(owner);
                }
            });
            eval
        }

        fn set_title(&self, title: String) {
            dioxus::dioxus_core::queue_effect(move || {
                WebDevice.eval(super::call("page.title", title));
            });
        }

        fn create_meta(&self, props: MetaProps) {
            WebDocument.create_meta(props);
        }

        fn create_script(&self, props: ScriptProps) {
            WebDocument.create_script(props);
        }

        fn create_style(&self, props: StyleProps) {
            WebDocument.create_style(props);
        }

        fn create_link(&self, props: LinkProps) {
            WebDocument.create_link(props);
        }
    }

    /// One call's answer, and who waits for it.
    #[derive(Default)]
    struct Shared {
        result: Option<Result<Value, EvalError>>,
        waker: Option<Waker>,
        /// Keeps the [`Running`] alive until its answer is read.
        owner: Option<Owner>,
    }

    struct Running(Rc<RefCell<Shared>>);

    impl Evaluator for Running {
        fn send(&self, _: Value) -> Result<(), EvalError> {
            Err(EvalError::Unsupported)
        }

        fn poll_recv(&mut self, _: &mut Context<'_>) -> Poll<Result<Value, EvalError>> {
            Poll::Ready(Err(EvalError::Unsupported))
        }

        fn poll_join(&mut self, cx: &mut Context<'_>) -> Poll<Result<Value, EvalError>> {
            let mut s = self.0.borrow_mut();
            match s.result.take() {
                Some(result) => {
                    // Let go of this evaluator once this poll has returned.
                    if let Some(owner) = s.owner.take() {
                        wasm_bindgen_futures::spawn_local(async move { drop(owner) });
                    }
                    Poll::Ready(result)
                }
                None => {
                    s.waker = Some(cx.waker().clone());
                    Poll::Pending
                }
            }
        }
    }

    /// Runs each step of `call` in order, awaiting each, and answers with
    /// the last one's value as JSON (`null` when it returned nothing).
    async fn run(call: &str) -> Result<Value, EvalError> {
        let steps = steps(call);
        if steps.is_empty() {
            // Not a call: JavaScript from a string, which Blue Eel never runs.
            console_error(&format!(
                "Blue Eel runs no JavaScript from a string: {call:.80}"
            ));
            return Err(EvalError::InvalidJs("not a Blue Eel call".to_owned()));
        }
        let mut last = Value::Null;
        for step in steps {
            let Value::Array(mut parts) = step else {
                continue;
            };
            let name = match parts.remove(0) {
                Value::String(name) => name,
                _ => continue,
            };
            let args = js_sys::JSON::parse(&Value::Array(parts).to_string())
                .map_err(|e| EvalError::Communication(format!("{e:?}")))?;
            let answer = match file_for(&name) {
                File::Device => run_device(&name, &args),
                File::Canvas => run_canvas(&name, &args),
                File::Bevy => run_bevy(&name, &args),
            }
            .map_err(|e| EvalError::Communication(format!("{name}: {e:?}")))?;
            let answer = JsFuture::from(js_sys::Promise::resolve(&answer))
                .await
                .map_err(|e| EvalError::Communication(format!("{name}: {e:?}")))?;
            last = if answer.is_undefined() || answer.is_null() {
                Value::Null
            } else {
                let text: String = js_sys::JSON::stringify(&answer)
                    .map_err(|e| EvalError::Communication(format!("{e:?}")))?
                    .into();
                serde_json::from_str(&text).map_err(|e| EvalError::Communication(e.to_string()))?
            };
        }
        Ok(last)
    }

    /// Writes `message` to the browser console, for developers.
    fn console_error(message: &str) {
        let _ = js_sys::Reflect::get(&js_sys::global(), &JsValue::from_str("console"))
            .ok()
            .and_then(|console| {
                let error = js_sys::Reflect::get(&console, &JsValue::from_str("error")).ok()?;
                let error: js_sys::Function = error.dyn_into().ok()?;
                error.call1(&console, &JsValue::from_str(message)).ok()
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_call_is_json_naming_a_function_never_code() {
        assert_eq!(
            call("store.get", ("local", "k")),
            r#"[["store.get","local","k"]]"#
        );
        assert_eq!(call("clock.now", ()), r#"[["clock.now"]]"#);
        assert_eq!(
            call("page.title", "a \"b\""),
            r#"[["page.title","a \"b\""]]"#
        );
    }

    #[test]
    fn calls_run_one_after_the_other() {
        let both = then(&[call("canvas.clear", ()), call("canvas.init", "eel-canvas")]);
        assert_eq!(both, r#"[["canvas.clear"],["canvas.init","eel-canvas"]]"#);
        assert_eq!(steps(&both).len(), 2);
    }

    #[test]
    fn javascript_from_a_string_is_no_call() {
        for code in [
            "return 1;",
            "window.eelCanvas.clear();",
            "[1]",
            "[[1]]",
            "{}",
        ] {
            assert!(steps(code).is_empty(), "{code}");
        }
    }

    #[test]
    fn each_call_goes_to_its_file() {
        assert_eq!(file_for("canvas.clear"), File::Canvas);
        assert_eq!(file_for("bevy.use"), File::Bevy);
        assert_eq!(file_for("store.get"), File::Device);
    }

    /// Every Rust source in `src/`, with this one or without.
    fn rust_sources(with_this: bool) -> Vec<String> {
        fn walk(dir: &std::path::Path, out: &mut Vec<String>, with_this: bool) {
            for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    walk(&path, out, with_this);
                } else if path.extension().is_some_and(|e| e == "rs")
                    && (with_this || !path.ends_with("src/device.rs"))
                {
                    out.push(std::fs::read_to_string(&path).unwrap_or_default());
                }
            }
        }
        let mut out = Vec::new();
        walk(
            &std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
            &mut out,
            with_this,
        );
        assert!(out.len() > 50, "found only {} sources", out.len());
        out
    }

    /// Every call the Rust names is one its file answers.
    #[test]
    fn every_call_named_is_answered() {
        let files = [
            (File::Device, include_str!("device.js")),
            (File::Canvas, include_str!("canvas.js")),
            (File::Bevy, include_str!("bevy.js")),
        ];
        let mut named = std::collections::BTreeSet::new();
        for source in rust_sources(true) {
            let mut rest = source.as_str();
            while let Some(at) = rest.find("call(\"") {
                rest = &rest[at + 6..];
                if let Some(end) = rest.find('"') {
                    named.insert(rest[..end].to_owned());
                }
            }
            // Calls written out whole, as constants.
            let mut rest = source.as_str();
            while let Some(at) = rest.find("\"[[\"") {
                rest = &rest[at + 4..];
                if let Some(end) = rest.find('"') {
                    named.insert(rest[..end].to_owned());
                }
            }
        }
        assert!(named.len() > 20, "{named:?}");
        for name in named {
            let (_, js) = files
                .iter()
                .find(|(f, _)| *f == file_for(&name))
                .unwrap_or_else(|| panic!("no file for {name}"));
            let answered = js.contains(&format!("'{name}'("))
                || js.contains(&format!("async '{name}'("))
                || (name == "bevy.use" && js.contains("name !== 'bevy.use'"));
            assert!(answered, "{name} is called but no file answers it");
        }
    }

    /// No code is passed to `eval` any more: every script is a call.
    #[test]
    fn nothing_evals_a_string_of_javascript() {
        for source in rust_sources(false) {
            for bad in ["eval(\"", "eval(&format!", "eval(r\"", "eval(r#\""] {
                assert!(
                    !source.contains(bad),
                    "a source still passes code to eval: {bad}"
                );
            }
        }
    }
}
