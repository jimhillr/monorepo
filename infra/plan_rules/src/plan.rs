//! The parts of a plan every rule reads.

use serde_json::Value;

pub fn resource_changes(plan: &Value) -> impl Iterator<Item = &Value> {
    plan.get("resource_changes")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
}

pub fn str_field<'a>(value: &'a Value, key: &str) -> &'a str {
    value.get(key).and_then(Value::as_str).unwrap_or_default()
}

pub fn actions(change: &Value) -> Vec<&str> {
    change
        .pointer("/change/actions")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect()
}

pub fn is_unknown(value: Option<&Value>) -> bool {
    match value {
        Some(Value::Bool(b)) => *b,
        Some(Value::Array(items)) => items.iter().any(|v| is_unknown(Some(v))),
        Some(Value::Object(map)) => map.values().any(|v| is_unknown(Some(v))),
        _ => false,
    }
}

/// The top-level attributes whose value differs between `before` and
/// `after`, or that are unknown until apply.
pub fn changed_attributes(change: &Value) -> Vec<String> {
    let empty = serde_json::Map::new();
    let object = |pointer: &str| {
        change
            .pointer(pointer)
            .and_then(Value::as_object)
            .unwrap_or(&empty)
    };
    let (before, after, unknown) = (
        object("/change/before"),
        object("/change/after"),
        object("/change/after_unknown"),
    );
    let mut keys: Vec<&String> = before.keys().chain(after.keys()).collect();
    keys.sort();
    keys.dedup();
    keys.into_iter()
        .filter(|k| before.get(*k) != after.get(*k) || is_unknown(unknown.get(*k)))
        .cloned()
        .collect()
}
