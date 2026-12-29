//! What Blue Eel keeps on the device, and every rule about it: each
//! learner's progress and place, the settings, a running learner session
//! and the rest of the `blueeel.*` keys (sparkhill decision 0009 item 4).
//!
//! The website and the native app both answer the calls about it here
//! ([`work_for`]), so there is one copy of each rule. They differ only in the
//! [`Store`] underneath, which knows no rules: the website's is the
//! browser's `localStorage` (`device.rs`), the app's is a file
//! (`native/kept_file.rs`). `kept/cases.json` holds the cases.

use crate::carry_over::{copied_key, guest_of};
use crate::forget::belongs;
use serde_json::{Map, Value, json};

/// Text kept under keys. A store that can't be read has nothing in it, and
/// one that can't be written stays as it is.
pub trait Store {
    /// The text under `key`, or "" when there is none.
    fn get(&self, key: &str) -> String;
    fn set(&mut self, key: &str, value: &str);
    fn remove(&mut self, key: &str);
    fn keys(&self) -> Vec<String>;
}

/// A store in memory: what the native app's file holds, and the tests'.
#[cfg(any(test, feature = "native"))]
pub type Keys = std::collections::BTreeMap<String, String>;

#[cfg(any(test, feature = "native"))]
impl Store for Keys {
    fn get(&self, key: &str) -> String {
        Keys::get(self, key).cloned().unwrap_or_default()
    }

    fn set(&mut self, key: &str, value: &str) {
        self.insert(key.to_owned(), value.to_owned());
    }

    fn remove(&mut self, key: &str) {
        Keys::remove(self, key);
    }

    fn keys(&self) -> Vec<String> {
        Keys::keys(self).cloned().collect()
    }
}

/// Works on what is kept, at the time given (seconds since the Unix epoch),
/// with a call's arguments, and returns its answer.
pub type Work = fn(&mut dyn Store, f64, &[Value]) -> Value;

/// What answers the call `name`, or `None` when it isn't about what is
/// kept: `device.js` answers the rest, `sessionStorage` included, which
/// lasts only as long as the tab or window.
#[must_use]
pub fn work_for(name: &str, args: &[Value]) -> Option<Work> {
    Some(match name {
        "store.get" | "store.write" | "store.take" if text(args, 0) != "local" => return None,
        "store.get" => |store, _, args| json!(store.get(text(args, 1))),
        "store.write" => |store, _, args| write(store, args.get(1)),
        "store.take" => |store, _, args| {
            let value = store.get(text(args, 1));
            store.remove(text(args, 1));
            json!(value)
        },
        "settings.load" => |store, now, args| settings_load(store, now, args),
        "settings.saveForSession" => |store, _, args| {
            change_object(store, text(args, 0), |running| {
                running.insert("sequence".to_owned(), json!(text(args, 1)));
                running.insert("technique".to_owned(), json!(text(args, 2)));
            })
        },
        "place.resetRound" => |store, _, args| {
            change_object(store, text(args, 0), |place| {
                place.insert("round".to_owned(), Value::Null);
                place.insert("finished".to_owned(), json!(false));
            })
        },
        "carry.names" => |store, _, _| guest_names(store),
        "carry.copy" => |store, _, args| copy(store, text(args, 0), text(args, 1)),
        "forget.learner" => |store, _, args| forget(store, text(args, 0), text(args, 1)),
        "setup.knownLearners" => |store, _, args| known_learners(store, text(args, 0)),
        _ => return None,
    })
}

/// What has to be done here before `device.js` answers the call `name`,
/// for the two that also use the address and `sessionStorage`. Its answer
/// is then [`add`]ed to theirs.
#[must_use]
pub fn before(name: &str) -> Option<Work> {
    Some(match name {
        "session.boot" => |store, _, args| {
            let stored = serde_json::from_str(&store.get(field(args, "store")));
            let debug = args.get(1) == Some(&Value::Bool(true));
            let dev = debug && store.get(field(args, "dev")) == "on";
            json!({ "stored": stored.unwrap_or(Value::Null), "dev": dev })
        },
        "session.signOut" => |store, _, args| {
            store.remove(field(args, "store"));
            Value::Null
        },
        _ => return None,
    })
}

/// `answer`, an object as JSON text, with `fields` added, if there are any.
#[must_use]
pub fn add(answer: Value, fields: Value) -> Value {
    let Value::Object(fields) = fields else {
        return answer;
    };
    let mut whole = answer.as_str().and_then(object).unwrap_or_default();
    whole.extend(fields);
    json!(Value::Object(whole).to_string())
}

/// The text argument at `at`, or "".
fn text(args: &[Value], at: usize) -> &str {
    args.get(at).and_then(Value::as_str).unwrap_or_default()
}

/// The text field `name` of the first argument, or "".
fn field<'a>(args: &'a [Value], name: &str) -> &'a str {
    let field = args.first().and_then(|keys| keys.get(name));
    field.and_then(Value::as_str).unwrap_or_default()
}

/// The JSON object `text` holds, if it does.
fn object(text: &str) -> Option<Map<String, Value>> {
    serde_json::from_str(text).ok()
}

/// Sets each `[key, value]`, or removes the key when its value is null.
fn write(store: &mut dyn Store, pairs: Option<&Value>) -> Value {
    for pair in pairs.and_then(Value::as_array).into_iter().flatten() {
        let Some(key) = pair.get(0).and_then(Value::as_str) else {
            continue;
        };
        match pair.get(1).and_then(Value::as_str) {
            Some(value) => store.set(key, value),
            None => store.remove(key),
        }
    }
    json!("ok")
}

/// Changes the object kept under `key`, if there is one.
fn change_object(
    store: &mut dyn Store,
    key: &str,
    change: impl FnOnce(&mut Map<String, Value>),
) -> Value {
    if let Some(mut kept) = object(&store.get(key)) {
        change(&mut kept);
        store.set(key, &Value::Object(kept).to_string());
    }
    json!("ok")
}

/// The saved settings (`settings.rs`), with a running session's own
/// sequence and technique over the device's.
fn settings_load(store: &dyn Store, now: f64, args: &[Value]) -> Value {
    let saved = |at| store.get(text(args, at));
    let mut settings = json!({
        "student": saved(0),
        "sequence": saved(1),
        "technique": saved(2),
        "session": null,
    });
    let running = object(&saved(3)).filter(|session| {
        let ends_at = session.get("ends_at").and_then(Value::as_f64);
        ends_at.is_some_and(|ends_at| ends_at > now)
    });
    if let Some(running) = running
        && let Some(learner) = running.get("learner").filter(|l| l.is_string())
    {
        settings["session"] = learner.clone();
        for own in ["sequence", "technique"] {
            if let Some(choice) = running.get(own).filter(|c| c.is_string()) {
                settings[own] = choice.clone();
            }
        }
    }
    json!(settings.to_string())
}

/// Every guest with practice on this device, in order, each once
/// (`carry_over.rs`).
fn guest_names(store: &dyn Store) -> Value {
    let mut names: Vec<String> = store.keys().iter().filter_map(|k| guest_of(k)).collect();
    names.sort();
    names.dedup();
    json!(json!(names).to_string())
}

/// Copies `from`'s practice to `to`, never over a key `to` has, and says
/// how many keys it copied (`carry_over.rs`).
fn copy(store: &mut dyn Store, from: &str, to: &str) -> Value {
    let keys = store.keys();
    let mut copied = 0;
    for key in &keys {
        let Some(next) = copied_key(key, from, to).filter(|next| !keys.contains(next)) else {
            continue;
        };
        let value = store.get(key);
        store.set(&next, &value);
        // A full disk keeps no copy, so it isn't counted as one.
        copied += usize::from(store.get(&next) == value);
    }
    json!(copied.to_string())
}

/// Removes every key of `learner`'s, and the name saved under `current`
/// when it is theirs, and says how many (`forget.rs`).
fn forget(store: &mut dyn Store, learner: &str, current: &str) -> Value {
    let mut theirs = store.keys();
    theirs.retain(|key| belongs(key, learner) || (key == current && store.get(key) == learner));
    for key in &theirs {
        store.remove(key);
    }
    json!(theirs.len().to_string())
}

/// The learners this device keeps anything for, the one saved under
/// `current` first (`setup.rs`).
fn known_learners(store: &dyn Store, current: &str) -> Value {
    let mut names = vec![store.get(current)];
    names.extend(store.keys().iter().filter_map(|key| learner_of(key)));
    json!(json!(names).to_string())
}

/// The learner whose progress, mode or place `key` keeps.
fn learner_of(key: &str) -> Option<String> {
    let who = if let Some(who) = key.strip_prefix("blueeel.place.") {
        who
    } else {
        let mut kinds = ["blueeel.progress.", "blueeel.mode."].iter();
        let rest = kinds.find_map(|kind| key.strip_prefix(kind))?;
        let (_, who) = rest.split_once('.').filter(|(what, _)| !what.is_empty())?;
        who.split('#').next()?
    };
    (!who.is_empty()).then(|| who.to_owned())
}

#[cfg(test)]
pub mod tests;
