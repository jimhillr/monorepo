//! Blue Eel's calls in the native app's window (sparkhill decision 0009).
//!
//! The web build's `WebDevice` calls `device.js` and `canvas.js` through
//! wasm-bindgen; here the Rust is outside the web view, so each call is
//! handed to `../native/run.js`, which the window's page loads beside those
//! same two files, except the calls the app answers in Rust
//! (`../native/answers.rs`). As on the web, only a call is ever handed over:
//! anything else is refused, never run.

use super::later::later;
use super::{File, file_for, steps};
use crate::kept::add;
use crate::native::answers::answer;
use crate::native::kept_file::Kept;
use dioxus::document::{Document, Eval, LinkProps, MetaProps, ScriptProps, StyleProps};
use serde_json::{Value, json};
use std::rc::Rc;

/// What the window runs instead of something that isn't a call.
const REFUSE: &str = "throw new Error('Blue Eel runs no JavaScript from a string');";

/// The window's document, with `eval` running Blue Eel's calls instead of
/// code. Everything else is Dioxus's.
pub struct NativeDevice(pub Rc<dyn Document>);

impl Document for NativeDevice {
    fn eval(&self, js: String) -> Eval {
        let steps = steps(&js);
        if steps.is_empty() {
            return self.0.eval(REFUSE.to_owned());
        }
        let window = self.0.clone();
        later(async move {
            let mut last = Value::Null;
            for step in steps {
                last = match answer_here(&step) {
                    Some(answer) => answer.await,
                    None => {
                        let fields = before(&step).unwrap_or_default();
                        let answer = window.eval(script(&json!([step]).to_string())).await?;
                        add(answer, fields)
                    }
                };
            }
            Ok(last)
        })
    }

    fn set_title(&self, title: String) {
        self.0.set_title(title);
    }

    fn create_meta(&self, props: MetaProps) {
        self.0.create_meta(props);
    }

    fn create_script(&self, props: ScriptProps) {
        self.0.create_script(props);
    }

    fn create_style(&self, props: StyleProps) {
        self.0.create_style(props);
    }

    fn create_link(&self, props: LinkProps) {
        self.0.create_link(props);
    }
}

/// The app's own answer to `step`, or nothing for one of the window's.
fn answer_here(step: &Value) -> Option<crate::native::answers::Answer> {
    let (name, args) = step.as_array()?.split_first()?;
    answer(name.as_str()?, args)
}

/// What the app's file adds to the window's answer to `step`, if anything.
fn before(step: &Value) -> Option<Value> {
    let (name, args) = step.as_array()?.split_first()?;
    Kept::on_this_device().before(name.as_str()?, args)
}

/// The script that hands `call` to the window's `blueEelRun`: each step as
/// its file, its name and its arguments, all as JSON.
fn script(call: &str) -> String {
    let steps = steps(call);
    if steps.is_empty() {
        return REFUSE.to_owned();
    }
    let handed: Vec<Value> = steps.into_iter().filter_map(hand_over).collect();
    format!(
        "return await window.blueEelRun(dioxus, {});",
        Value::Array(handed)
    )
}

/// `[name, args...]` as `[file, name, [args...]]`, or nothing for a
/// call of the Bevy screen, which the native app doesn't have.
fn hand_over(step: Value) -> Option<Value> {
    let Value::Array(mut parts) = step else {
        return None;
    };
    let args = parts.split_off(1);
    let name = parts.pop()?;
    let file = match file_for(name.as_str()?) {
        File::Device => "device",
        File::Canvas => "canvas",
        File::Bevy => return None,
    };
    Some(json!([file, name, args]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::device::{call, then};

    #[test]
    fn a_call_is_handed_to_its_file_as_json() {
        let both = then(&[
            call("store.get", ("local", "a\"b")),
            call("canvas.clear", ()),
        ]);
        assert_eq!(
            script(&both),
            r#"return await window.blueEelRun(dioxus, [["device","store.get",["local","a\"b"]],["canvas","canvas.clear",[]]]);"#
        );
    }

    #[test]
    fn javascript_from_a_string_never_reaches_the_window() {
        for code in ["return 1;", "window.eelCanvas.clear();", "[[1]]", ""] {
            assert_eq!(script(code), REFUSE, "{code}");
        }
    }

    #[test]
    fn the_bevy_screen_is_left_out() {
        assert_eq!(
            script(&crate::bevy_js::use_js("bevy")),
            "return await window.blueEelRun(dioxus, []);"
        );
    }
}
