//! What a plan changes, in names only: each resource's address, what
//! happens to it and which of its attributes change, never a value.
//! `infra guard` prints one [`PREFIX`] line per resource, and secret
//! management's `GET /runs/<id>/plan` hands just those lines to agents
//! (`chores creds runs --run <id> --plan`), so Jim can be told what an
//! approval is for (secrets/service/src/plan_lines.rs reads them).

use crate::hidden;
use crate::plan::{actions, is_unknown, resource_changes, str_field};
use serde_json::Value;
use std::collections::BTreeSet;

/// The start of every summary line in a plan job's log.
pub const PREFIX: &str = "plan-summary: ";

/// One resource the plan changes.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Planned {
    pub address: String,
    pub actions: Vec<String>,
    /// Attribute names, never their values. One inside a block is written
    /// `block.attribute`.
    pub attributes: Vec<String>,
    /// The plan's credential can't read these attributes, and the last apply
    /// already set them so; in a drift check, they are ones it can't read or
    /// the vendor writes itself (`hidden.rs`).
    pub unread: bool,
}

/// Every managed resource the plan changes.
pub fn planned(plan: &Value) -> Vec<Planned> {
    resource_changes(plan)
        .filter(|change| str_field(change, "mode") != "data")
        .filter(|change| !matches!(actions(change)[..], [] | ["no-op"] | ["read"]))
        .map(|change| named(change, hidden::unread(plan, change)))
        .collect()
}

/// Every resource whose live settings a refresh-only plan found different
/// from the state.
fn drifted(plan: &Value) -> Vec<Planned> {
    hidden::resource_drift(plan)
        .map(|drift| named(drift, hidden::unread_drift(drift)))
        .collect()
}

fn named(change: &Value, unread: bool) -> Planned {
    Planned {
        address: str_field(change, "address").to_string(),
        actions: actions(change).iter().map(|a| (*a).to_string()).collect(),
        attributes: changed_names(change),
        unread,
    }
}

/// The names of the attributes a change touches. A block (a list holding one
/// object on both sides) is named down to the attribute; a map's keys can be
/// anyone's text, so a map is named whole.
fn changed_names(change: &Value) -> Vec<String> {
    let side = |name: &str| {
        change
            .pointer(&format!("/change/{name}"))
            .unwrap_or(&Value::Null)
    };
    let mut names = Vec::new();
    walk(
        "",
        side("before"),
        side("after"),
        side("after_unknown"),
        &mut names,
    );
    names
}

fn walk(path: &str, before: &Value, after: &Value, unknown: &Value, names: &mut Vec<String>) {
    let keys: BTreeSet<&String> = [before, after]
        .into_iter()
        .filter_map(Value::as_object)
        .flat_map(serde_json::Map::keys)
        .collect();
    for key in keys {
        let (b, a, u) = (before.get(key), after.get(key), unknown.get(key));
        if b == a && !is_unknown(u) {
            continue;
        }
        let name = format!("{path}{key}");
        let start = names.len();
        if let (Some([b]), Some([a])) = (block(b), block(a)) {
            let u = u.and_then(|u| u.get(0)).unwrap_or(&Value::Null);
            walk(&format!("{name}."), b, a, u, names);
        }
        if names.len() == start {
            names.push(name);
        }
    }
}

fn block(value: Option<&Value>) -> Option<&[Value]> {
    value?
        .as_array()
        .filter(|items| items.iter().all(Value::is_object))
        .map(Vec::as_slice)
}

/// The lines for a plan job's log: one per resource, then the count, so a
/// reader can tell "no changes" from "no summary".
pub fn lines(plan: &Value) -> anyhow::Result<Vec<String>> {
    printed(&planned(plan))
}

/// The same lines for a refresh-only plan: what drifted.
pub fn drift_lines(plan: &Value) -> anyhow::Result<Vec<String>> {
    printed(&drifted(plan))
}

fn printed(planned: &[Planned]) -> anyhow::Result<Vec<String>> {
    let mut lines = Vec::new();
    for change in planned {
        lines.push(format!("{PREFIX}{}", serde_json::to_string(change)?));
    }
    lines.push(format!("{PREFIX}{{\"resources\":{}}}", planned.len()));
    Ok(lines)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn names_what_changes_and_never_a_value() -> anyhow::Result<()> {
        let plan = json!({ "resource_changes": [
            {
                "address": "auth0_guardian.jimhillr", "mode": "managed", "type": "auth0_guardian",
                "change": {
                    "actions": ["update"],
                    "before": { "policy": "never", "secret": "old-value", "block": [{ "inner": "a", "same": 1 }] },
                    "after": { "policy": "never", "secret": "new-value", "block": [{ "inner": "b", "same": 1 }] }
                }
            },
            {
                "address": "auth0_client.same", "mode": "managed", "type": "auth0_client",
                "change": { "actions": ["no-op"], "before": {}, "after": {} }
            },
            {
                "address": "data.auth0_connection.x", "mode": "data", "type": "auth0_connection",
                "change": { "actions": ["read"], "before": null, "after": {} }
            }
        ]});
        // secret management's test reads the same file.
        let printed = include_str!("../../../secrets/service/tests/fixtures/plan-summary.txt");
        assert_eq!(lines(&plan)?, printed.lines().collect::<Vec<_>>());
        Ok(())
    }

    #[test]
    fn names_what_drifted_and_never_a_value() -> anyhow::Result<()> {
        let plan = json!({ "resource_drift": [{
            "address": "github_repository_ruleset.ci", "mode": "managed",
            "type": "github_repository_ruleset",
            "change": {
                "actions": ["update"],
                "before": { "enforcement": "active", "etag": "a", "name": "CI" },
                "after": { "enforcement": "disabled", "etag": "b", "name": "CI" }
            }
        }]});
        assert_eq!(
            drift_lines(&plan)?,
            [
                r#"plan-summary: {"address":"github_repository_ruleset.ci","actions":["update"],"attributes":["enforcement","etag"],"unread":false}"#,
                r#"plan-summary: {"resources":1}"#,
            ]
        );
        Ok(())
    }

    #[test]
    fn an_empty_plan_says_so() -> anyhow::Result<()> {
        assert_eq!(lines(&json!({}))?, [r#"plan-summary: {"resources":0}"#]);
        Ok(())
    }
}
