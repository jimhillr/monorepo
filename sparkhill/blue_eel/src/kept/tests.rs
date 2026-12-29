//! The rules about what Blue Eel keeps, on a store in memory. The native
//! app's file runs the same cases (`native/kept_file/tests.rs`), and the
//! browser tests in `e2e/` use the website's.

use super::*;
use serde::Deserialize;
use std::collections::BTreeMap;

/// One call, what is kept before it, its answer and what is kept after.
/// A value may be written as the JSON it holds, and `after` as "before".
#[derive(Deserialize)]
pub struct Case {
    pub about: String,
    before: BTreeMap<String, Value>,
    call: Vec<Value>,
    answer: Value,
    after: Value,
}

/// The cases the file and the website's `device.js` x.
pub fn cases() -> Vec<Case> {
    serde_json::from_str(include_str!("cases.json")).expect("cases.json")
}

impl Case {
    pub fn before(&self) -> Keys {
        let kept = |value: &Value| value.as_str().map_or(value.to_string(), str::to_owned);
        let pairs = self.before.iter();
        pairs
            .map(|(key, value)| (key.clone(), kept(value)))
            .collect()
    }

    pub fn name(&self) -> &str {
        self.call[0].as_str().expect("a call's name")
    }

    pub fn args(&self) -> &[Value] {
        &self.call[1..]
    }

    /// Whether the call answered and kept what it should have.
    pub fn check(&self, answer: &Value, after: &Keys) -> Result<(), String> {
        let expected = if self.after == "before" {
            json!(self.before)
        } else {
            self.after.clone()
        };
        let after = json!(after);
        for (what, found, expected) in [
            ("answered", meaning(answer), meaning(&self.answer)),
            ("kept", meaning(&after), meaning(&expected)),
        ] {
            if found != expected {
                return Err(format!("{}: {what} {found}, not {expected}", self.about));
            }
        }
        Ok(())
    }
}

/// `value` with the JSON its strings hold read, so neither spacing nor the
/// order of an object's fields matters.
fn meaning(value: &Value) -> Value {
    match value {
        Value::String(text) => match serde_json::from_str::<Value>(text) {
            Ok(inner) => meaning(&inner),
            Err(_) => value.clone(),
        },
        Value::Array(items) => items.iter().map(meaning).collect(),
        Value::Object(fields) => {
            let fields = fields
                .iter()
                .map(|(name, field)| (name.clone(), meaning(field)));
            Value::Object(fields.collect())
        }
        _ => value.clone(),
    }
}

/// A moment before every running session in the cases ends, and after every
/// one whose time is up.
const NOW: f64 = 1_800_000_000.0;

#[test]
fn every_case_holds() {
    for case in cases() {
        let mut store = case.before();
        let work = work_for(case.name(), case.args());
        let work = work.unwrap_or_else(|| panic!("{}: not answered", case.about));
        let answer = work(&mut store, NOW, case.args());
        case.check(&answer, &store)
            .unwrap_or_else(|e| panic!("{e}"));
    }
}

/// `device.js` only reads and writes `localStorage`: a rule added there
/// would be the website's alone.
#[test]
fn device_js_has_no_rules_about_what_is_kept() {
    let device = include_str!("../device.js");
    let code = device.lines().filter(|line| {
        let line = line.trim_start();
        !line.starts_with("//") && !line.starts_with('*') && !line.starts_with("/**")
    });
    let uses: Vec<&str> = code.filter(|line| line.contains("localStorage")).collect();
    assert_eq!(
        uses,
        ["  return area === 'session' ? sessionStorage : localStorage;"]
    );
    assert!(!device.contains("'blueeel."), "a key is named in device.js");
}

#[test]
fn what_lasts_only_as_long_as_the_tab_is_left_to_device_js() {
    for name in ["store.get", "store.write", "store.take"] {
        assert!(work_for(name, &[json!("session"), json!("k")]).is_none());
    }
    assert!(work_for("clock.now", &[]).is_none());
}

#[test]
fn a_running_session_is_found_at_the_start_and_gone_after_signing_out() {
    let keys = json!({ "store": "s", "dev": "d", "pending": "p", "signedIn": "i" });
    let mut store = Keys::new();
    let run = |store: &mut Keys, name: &str, second: Value| {
        before(name).expect(name)(store, NOW, &[keys.clone(), second])
    };
    let boot = |store: &mut Keys, debug: bool| run(store, "session.boot", json!(debug));
    let nothing = json!({ "stored": null, "dev": false });
    assert_eq!(boot(&mut store, true), nothing.clone());
    store.set("s", r#"{"learner":"l1"}"#);
    store.set("d", "on");
    let stored = json!({ "learner": "l1" });
    let found = |dev| json!({ "stored": stored, "dev": dev });
    assert_eq!(boot(&mut store, true), found(true));
    assert_eq!(boot(&mut store, false), found(false));
    let sign_out = run(&mut store, "session.signOut", json!(""));
    assert_eq!(add(json!("ok"), sign_out), "ok");
    assert_eq!(Store::keys(&store), ["d"]);
    store.set("s", "not JSON");
    assert_eq!(boot(&mut store, false), nothing);
    assert!(before("page.title").is_none());

    let whole = add(json!(r#"{"token":"t"}"#), json!({ "dev": true }));
    assert_eq!(meaning(&whole), json!({ "token": "t", "dev": true }));
}
