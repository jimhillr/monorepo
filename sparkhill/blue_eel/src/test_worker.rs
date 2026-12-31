//! The API Worker as the pretend device (`test_device.rs`) hears it: calls
//! answered from the Worker's own wire files (`tests/*-wire.json`), so a
//! test sends and reads exactly what the Worker does.

use crate::grants::wire::GrantsPage;
use crate::guardian_mode::wire::{GUARDIAN_PATH, GuardianPage};
use crate::learner_session::call_path_js;
use crate::test_device::Screen;
use serde::Serialize;
use serde_json::{Value, json};

pub const TOKEN: &str = "t0ken";

const GUARDIANS: &str = include_str!("../../blue_eel_manage_worker/tests/guardians-wire.json");

/// The adult's own page, with Robin and no code just made.
pub fn guardian_page() -> GuardianPage {
    let mut page: GuardianPage = part(GUARDIANS, "page");
    page.code = None;
    page
}

/// The shares of an adult nobody shares a learner with.
pub fn no_grants() -> GrantsPage {
    GrantsPage {
        notice: 17,
        waiting: Vec::new(),
        given: Vec::new(),
        held: Vec::new(),
        code: None,
        opened: None,
        practice: None,
        signs_in_with: None,
    }
}

/// The part named `name` of the wire file `wire`.
pub fn part<T: serde::de::DeserializeOwned>(wire: &str, name: &str) -> T {
    let wire: Value = serde_json::from_str(wire).unwrap_or_else(|e| panic!("{name}: {e}"));
    serde_json::from_value(wire[name].clone()).unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// The script that reads `path`, or posts `action` to it.
pub fn call<A: Serialize>(path: &str, action: Option<&A>) -> String {
    let body = action.map(|a| serde_json::to_string(a).unwrap_or_else(|e| panic!("{e}")));
    call_path_js(path, TOKEN, body.as_deref())
}

/// `path`'s read answered with `page`.
pub fn reads(path: &str, page: &impl Serialize) -> (String, String) {
    (call::<()>(path, None), ok(page))
}

/// `action` posted to `path` answered with `page`.
pub fn posts(path: &str, action: &impl Serialize, page: &impl Serialize) -> (String, String) {
    (call(path, Some(action)), ok(page))
}

/// `action` posted to `path` refused, as the Worker words it.
pub fn refuses(path: &str, action: &impl Serialize, why: &str) -> (String, String) {
    let body = json!({ "error": why });
    (call(path, Some(action)), answer(400, &body))
}

/// A `200` with `body`.
pub fn ok(body: &impl Serialize) -> String {
    answer(200, body)
}

/// The Worker's answer with `status` and `body`.
pub fn answer(status: i64, body: &impl Serialize) -> String {
    let body = serde_json::to_string(body).unwrap_or_else(|e| panic!("{e}"));
    json!({ "status": status, "body": body }).to_string()
}

/// The guardian route answered with `page`.
pub fn guardian_reads(page: &GuardianPage) -> (String, String) {
    reads(GUARDIAN_PATH, page)
}

/// How many times `screen` ran `script`.
pub fn times(screen: &Screen, script: &str) -> usize {
    screen.scripts().iter().filter(|s| *s == script).count()
}

/// How many actions `screen` posted to `path`.
pub fn posted(screen: &Screen, path: &str) -> usize {
    let start = call::<()>(path, None);
    let url = start.split("\"GET\"").next().unwrap_or_default().to_owned();
    screen
        .scripts()
        .iter()
        .filter(|s| s.starts_with(&url) && s.contains("\"POST\""))
        .count()
}

/// The screen's HTML with its apostrophes as typed.
pub fn words(screen: &Screen) -> String {
    screen.html().replace("&#39;", "'")
}
