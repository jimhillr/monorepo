//! Settings the plan's read credential can't see.
//!
//! GitHub leaves a repository's merge settings and a ruleset's bypass list
//! out of its answer to a token that can't write them, and Auth0 leaves a
//! connection's options out of its answer to a token without
//! `read:connections_options`. The providers record "left out" as off or
//! empty. Plans read with credentials that every pull request can use, so
//! those stay narrow on purpose (a social connection's options hold its
//! client secret). So every plan showed these settings turning back on,
//! asked Jim for an approval and applied nothing new (Infra Apply runs
//! 50895261095 to 51477979147).
//!
//! Nothing is ignored in the stacks. A changed resource counts as
//! **unread** only when every attribute it changes is one of [`UNREAD`],
//! reads as left out, and was already set to exactly what the code asks by
//! the last apply, which reads with the credential that sees them. A
//! change in our code, or to any setting the plan can read, is a change as
//! before. A hand edit of a ruleset is caught by `tofu.sh`, which compares
//! GitHub's edit time with the last apply. A hand edit of a merge setting
//! or a connection option isn't seen
//! (infra/issues/see-hand-edits-the-read-credentials-cant.md).
//!
//! The weekly drift check reads with the same credentials, but its plan is
//! refresh-only: OpenTofu lists what differs between the state and the live
//! settings under `resource_drift` and compares nothing with the code. There
//! a difference counts as unread only when every attribute in it is one of
//! [`UNREAD`] that now reads as left out, or one the vendor writes itself
//! ([`VENDOR_WRITES`], [`SETTLES`]).

use crate::guard::{actions, changed_attributes, resource_changes, str_field};
use serde_json::Value;

/// Attributes a vendor shows only to a stronger credential.
struct Unread {
    kind: &'static str,
    /// Left out all together, so one readable value among them means the
    /// credential did see them.
    attributes: &'static [&'static str],
    /// The vendor fills in settings we don't set, so only what the code sets
    /// is compared with the last apply. A setting the code stops naming isn't
    /// noticed then: set it to the vendor's default instead of removing it.
    vendor_fills: bool,
}

const UNREAD: &[Unread] = &[
    Unread {
        kind: "github_repository",
        attributes: &[
            "allow_auto_merge",
            "allow_merge_commit",
            "allow_rebase_merge",
            "allow_squash_merge",
            "allow_update_branch",
            "delete_branch_on_merge",
            "merge_commit_message",
            "merge_commit_title",
            "squash_merge_commit_message",
            "squash_merge_commit_title",
        ],
        vendor_fills: false,
    },
    Unread {
        kind: "github_repository_ruleset",
        attributes: &["bypass_actors"],
        vendor_fills: false,
    },
    Unread {
        kind: "auth0_connection",
        attributes: &["options"],
        vendor_fills: true,
    },
];

/// Attributes no one can set: the vendor's version tag of its own answer
/// (GitHub's differs for each credential), when it last changed the object,
/// and what it works out from the files. A ruleset edit also changes its
/// `etag`; `tofu.sh` catches that by the edit time.
const VENDOR_WRITES: &[(&str, &str)] = &[
    ("cloudflare_email_routing_settings", "modified"),
    ("github_repository", "etag"),
    ("github_repository", "primary_language"),
    ("github_repository_ruleset", "etag"),
];

/// Setup progress the vendor reports, still pending when an apply ends.
/// Reaching `active` is the apply finishing; any other value is drift.
const SETTLES: &[(&str, &str)] = &[("cloudflare_r2_custom_domain", "status")];

fn vendor_writes(kind: &str, drift: &Value, name: &str) -> bool {
    VENDOR_WRITES.contains(&(kind, name))
        || (SETTLES.contains(&(kind, name))
            && drift
                .pointer(&format!("/change/after/{name}"))
                .and_then(Value::as_object)
                .is_some_and(|parts| !parts.is_empty() && parts.values().all(|v| v == "active")))
}

/// Each resource whose live settings differ from the state.
pub fn resource_drift(plan: &Value) -> impl Iterator<Item = &Value> {
    plan.get("resource_drift")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
}

/// Whether a difference a refresh found is only settings the read credential
/// can't see and attributes the vendor writes itself.
pub fn unread_drift(drift: &Value) -> bool {
    let kind = str_field(drift, "type");
    let settings: Vec<String> = changed_attributes(drift)
        .into_iter()
        .filter(|name| !vendor_writes(kind, drift, name))
        .collect();
    if actions(drift) != ["update"] {
        return false;
    }
    if settings.is_empty() {
        return true;
    }
    UNREAD
        .iter()
        .find(|hidden| hidden.kind == kind)
        .is_some_and(|hidden| {
            settings
                .iter()
                .all(|name| hidden.attributes.contains(&name.as_str()))
                && all_left_out(hidden, drift, "after")
        })
}

/// Whether a refresh-only plan found differences and every one of them is
/// [`unread_drift`].
pub fn only_unread_drift(plan: &Value) -> bool {
    let mut drifts = resource_drift(plan).peekable();
    drifts.peek().is_some() && !outputs_change(plan) && drifts.all(unread_drift)
}

/// Whether every setting in `hidden` reads as left out on one side of a
/// change.
fn all_left_out(hidden: &Unread, change: &Value, side: &str) -> bool {
    hidden
        .attributes
        .iter()
        .all(|name| left_out(change.pointer(&format!("/change/{side}/{name}"))))
}

/// Whether everything `change` would do is set again what the last apply
/// already set and the read credential can't see.
pub fn unread(plan: &Value, change: &Value) -> bool {
    let Some(hidden) = UNREAD
        .iter()
        .find(|hidden| hidden.kind == str_field(change, "type"))
    else {
        return false;
    };
    let changed = changed_attributes(change);
    if actions(change) != ["update"] || changed.is_empty() {
        return false;
    }
    if !all_left_out(hidden, change, "before") {
        return false;
    }
    // What the last apply left in the state, before this plan's refresh.
    let Some(applied) = resource_drift(plan)
        .find(|drift| str_field(drift, "address") == str_field(change, "address"))
        .and_then(|drift| drift.pointer("/change/before"))
    else {
        return false;
    };
    // Every hidden setting, not only the ones that show a change: one the
    // code turns off reads as off already, so the plan can't show it.
    changed
        .iter()
        .all(|name| hidden.attributes.contains(&name.as_str()))
        && hidden.attributes.iter().all(|name| {
            let asked = change.pointer(&format!("/change/after/{name}"));
            let applied = applied.get(name);
            if hidden.vendor_fills {
                written(plan, change, name).is_some_and(|code| {
                    asked_is_applied(
                        code,
                        asked.unwrap_or(&Value::Null),
                        applied.unwrap_or(&Value::Null),
                    )
                })
            } else {
                asked == applied
            }
        })
}

/// How the code sets a resource's attribute: the plan's configuration.
fn written<'a>(plan: &'a Value, change: &Value, name: &str) -> Option<&'a Value> {
    plan.pointer("/configuration/root_module/resources")?
        .as_array()?
        .iter()
        .find(|resource| str_field(resource, "address") == str_field(change, "address"))?
        .get("expressions")?
        .get(name)
}

/// Whether the last apply left everything `code` sets at the value it asks
/// for. A setting the code doesn't name is the vendor's.
fn asked_is_applied(code: &Value, asked: &Value, applied: &Value) -> bool {
    match (code, asked, applied) {
        // Blocks.
        (Value::Array(code), Value::Array(asked), Value::Array(applied)) => {
            code.len() == asked.len()
                && asked.len() == applied.len()
                && code
                    .iter()
                    .zip(asked.iter().zip(applied))
                    .all(|(code, (asked, applied))| asked_is_applied(code, asked, applied))
        }
        (Value::Object(code), Value::Object(asked), Value::Object(applied))
            if !code.contains_key("constant_value") && !code.contains_key("references") =>
        {
            code.iter().all(|(key, code)| {
                asked_is_applied(
                    code,
                    asked.get(key).unwrap_or(&Value::Null),
                    applied.get(key).unwrap_or(&Value::Null),
                )
            })
        }
        _ => asked == applied,
    }
}

/// Whether the plan has changes and every one of them is [`unread`].
pub fn only_unread(plan: &Value) -> bool {
    let mut changes = resource_changes(plan)
        .filter(|change| !matches!(actions(change)[..], [] | ["no-op"] | ["read"]))
        .peekable();
    changes.peek().is_some() && !outputs_change(plan) && changes.all(|change| unread(plan, change))
}

fn outputs_change(plan: &Value) -> bool {
    plan.get("output_changes")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
        .any(|(_, output)| {
            output
                .get("actions")
                .is_some_and(|a| *a != serde_json::json!(["no-op"]))
        })
}

/// How the provider records a setting GitHub left out.
fn left_out(value: Option<&Value>) -> bool {
    match value {
        None | Some(Value::Null | Value::Bool(false)) => true,
        Some(Value::String(text)) => text.is_empty(),
        Some(Value::Number(number)) => number.as_f64() == Some(0.0),
        Some(Value::Array(items)) => items.iter().all(|item| left_out(Some(item))),
        Some(Value::Object(fields)) => fields.values().all(|field| left_out(Some(field))),
        Some(Value::Bool(true)) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// A plan as OpenTofu writes it after an apply whose settings the read
    /// token can't see.
    fn plan() -> Value {
        let gate = json!([{ "actor_id": 1, "actor_type": "Integration", "bypass_mode": "always" }]);
        json!({
            "resource_changes": [
                {
                    "address": "github_repository.jimhillr", "mode": "managed",
                    "type": "github_repository",
                    "change": {
                        "actions": ["update"],
                        "before": { "name": "x", "allow_squash_merge": false, "allow_merge_commit": false, "squash_merge_commit_title": "" },
                        "after": { "name": "x", "allow_squash_merge": true, "allow_merge_commit": false, "squash_merge_commit_title": "PR_TITLE" }
                    }
                },
                {
                    "address": "github_repository_ruleset.main", "mode": "managed",
                    "type": "github_repository_ruleset",
                    "change": {
                        "actions": ["update"],
                        "before": { "name": "Main", "bypass_actors": [] },
                        "after": { "name": "Main", "bypass_actors": gate }
                    }
                },
                {
                    "address": "github_repository_ruleset.main_history", "mode": "managed",
                    "type": "github_repository_ruleset",
                    "change": { "actions": ["no-op"], "before": {}, "after": {} }
                }
            ],
            "resource_drift": [
                {
                    "address": "github_repository.jimhillr",
                    "change": { "before": { "allow_squash_merge": true, "allow_merge_commit": false, "squash_merge_commit_title": "PR_TITLE" } }
                },
                {
                    "address": "github_repository_ruleset.main",
                    "change": { "before": { "bypass_actors": gate } }
                }
            ]
        })
    }

    #[test]
    fn settings_the_last_apply_set_are_unread() {
        let plan = plan();
        assert!(only_unread(&plan));
        assert!(unread(&plan, &plan["resource_changes"][0]));
        assert!(unread(&plan, &plan["resource_changes"][1]));
    }

    #[test]
    fn a_change_in_our_code_still_counts() {
        let mut merge = plan();
        merge["resource_changes"][0]["change"]["after"]["squash_merge_commit_title"] =
            json!("COMMIT_OR_PR_TITLE");
        assert!(!only_unread(&merge));
        // Turned off in the code: it reads as off already, so only the last
        // apply tells.
        let mut off = plan();
        off["resource_changes"][0]["change"]["after"]["allow_squash_merge"] = json!(false);
        assert!(!only_unread(&off));
        let mut door = plan();
        door["resource_changes"][1]["change"]["after"]["bypass_actors"][0]["actor_id"] = json!(2);
        assert!(!only_unread(&door));
    }

    #[test]
    fn a_change_to_a_setting_the_plan_reads_still_counts() {
        let mut plan = plan();
        plan["resource_changes"][1]["change"]["before"]["enforcement"] = json!("disabled");
        plan["resource_changes"][1]["change"]["after"]["enforcement"] = json!("active");
        assert!(!only_unread(&plan));
    }

    #[test]
    fn a_token_that_sees_the_settings_makes_every_difference_count() {
        // One merge setting reads as on, so GitHub did show them: the
        // others really are off.
        let mut repo = plan();
        repo["resource_changes"][0]["change"]["before"]["delete_branch_on_merge"] = json!(true);
        assert!(!only_unread(&repo));
        // A bypass someone added by hand, seen.
        let mut door = plan();
        door["resource_changes"][1]["change"]["before"]["bypass_actors"] =
            json!([{ "actor_id": 9 }]);
        assert!(!only_unread(&door));
    }

    /// OpenTofu's own refresh-only plan of a repository and a ruleset whose
    /// state holds every setting, read with a token that isn't shown them.
    fn drift() -> Value {
        serde_json::from_str(include_str!(
            "../tests/fixtures/plans/drift-github-real.json"
        ))
        .unwrap_or_default()
    }

    #[test]
    fn a_refresh_that_only_loses_unread_settings_is_not_drift() {
        assert_eq!(resource_drift(&drift()).count(), 2);
        assert!(only_unread_drift(&drift()));
        // Only what GitHub writes itself.
        let mut vendor = drift();
        vendor["resource_drift"] = json!([{
            "address": "github_repository.jimhillr", "type": "github_repository",
            "change": {
                "actions": ["update"],
                "before": { "etag": "a", "primary_language": "Rust" },
                "after": { "etag": "b", "primary_language": "HTML" }
            }
        }]);
        assert!(only_unread_drift(&vendor));
    }

    #[test]
    fn a_domain_that_finished_setting_up_is_not_drift() {
        let mut plan = json!({ "resource_drift": [{
            "address": "cloudflare_r2_custom_domain.x", "type": "cloudflare_r2_custom_domain",
            "change": {
                "actions": ["update"],
                "before": { "enabled": true, "status": { "ownership": "pending", "ssl": "initializing" } },
                "after": { "enabled": true, "status": { "ownership": "active", "ssl": "active" } }
            }
        }]});
        assert!(only_unread_drift(&plan));
        for status in [
            json!({ "ownership": "active", "ssl": "error" }),
            json!({ "ownership": "deactivated", "ssl": "active" }),
            json!({}),
            Value::Null,
        ] {
            plan["resource_drift"][0]["change"]["after"]["status"] = status;
            assert!(!only_unread_drift(&plan));
        }
        plan["resource_drift"][0]["change"]["after"] =
            json!({ "enabled": false, "status": { "ownership": "active", "ssl": "active" } });
        assert!(!only_unread_drift(&plan));
    }

    #[test]
    fn a_hand_edit_the_refresh_can_read_is_drift() {
        for (at, name, value) in [
            (0, "has_issues", json!(true)),
            (0, "visibility", json!("private")),
            // One merge setting that reads as on: GitHub did show them.
            (0, "allow_merge_commit", json!(true)),
            (1, "enforcement", json!("disabled")),
            (1, "bypass_actors", json!([{ "actor_id": 9 }])),
        ] {
            let mut plan = drift();
            plan["resource_drift"][at]["change"]["after"][name] = value;
            assert!(!only_unread_drift(&plan), "{name}");
        }
    }

    #[test]
    fn a_resource_that_is_gone_or_of_another_type_is_drift() {
        let mut gone = drift();
        gone["resource_drift"][1]["change"]["actions"] = json!(["delete"]);
        gone["resource_drift"][1]["change"]["after"] = Value::Null;
        assert!(!only_unread_drift(&gone));
        let mut other = drift();
        other["resource_drift"][1]["type"] = json!("auth0_client");
        assert!(!only_unread_drift(&other));
        let mut output = drift();
        output["output_changes"] = json!({ "x": { "actions": ["update"] } });
        assert!(!only_unread_drift(&output));
        assert!(!only_unread_drift(&json!({})), "nothing listed, can't tell");
    }

    #[test]
    fn connection_options_auth0_leaves_out_are_not_drift() {
        let mut plan = connection();
        let live = plan["resource_changes"][0]["change"]["before"].clone();
        plan["resource_drift"][0]["type"] = json!("auth0_connection");
        plan["resource_drift"][0]["change"]["actions"] = json!(["update"]);
        plan["resource_drift"][0]["change"]["before"]["name"] = json!("db");
        plan["resource_drift"][0]["change"]["after"] = live;
        assert!(only_unread_drift(&plan));
        plan["resource_drift"][0]["change"]["after"]["name"] = json!("renamed");
        assert!(!only_unread_drift(&plan));
    }

    /// The database connection's plan, with options Auth0 filled in itself.
    fn connection() -> Value {
        json!({
            "resource_changes": [{
                "address": "auth0_connection.username_password", "mode": "managed",
                "type": "auth0_connection",
                "change": {
                    "actions": ["update"],
                    "before": { "name": "db", "options": [{ "brute_force_protection": false, "import_mode": false, "mfa": [], "scripts": {}, "strategy_version": 0 }] },
                    "after": { "name": "db", "options": [{ "brute_force_protection": true, "import_mode": false, "mfa": [{ "active": true, "extra": null }], "scripts": {}, "strategy_version": 2 }] }
                }
            }],
            "configuration": { "root_module": { "resources": [{
                "address": "auth0_connection.username_password",
                "expressions": {
                    "name": { "constant_value": "db" },
                    "options": [{
                        "brute_force_protection": { "constant_value": true },
                        "import_mode": { "constant_value": false },
                        "mfa": [{ "active": { "constant_value": true } }],
                        "strategy_version": { "constant_value": 2 }
                    }]
                }
            }] } },
            "resource_drift": [{
                "address": "auth0_connection.username_password",
                "change": { "before": { "options": [{ "brute_force_protection": true, "import_mode": false, "mfa": [{ "active": true, "extra": "auth0's" }], "scripts": { "filled": "in" }, "strategy_version": 2 }] } }
            }]
        })
    }

    #[test]
    fn connection_options_the_last_apply_set_are_unread() {
        assert!(only_unread(&connection()));
    }

    #[test]
    fn a_connection_option_changed_in_our_code_still_counts() {
        for (option, value) in [
            ("brute_force_protection", json!(false)),
            ("import_mode", json!(true)),
            ("strategy_version", json!(3)),
            ("mfa", json!([{ "active": false }])),
            ("mfa", json!([{ "active": true }, { "active": true }])),
        ] {
            let mut plan = connection();
            plan["resource_changes"][0]["change"]["after"]["options"][0][option] = value;
            assert!(!only_unread(&plan), "{option}");
        }
        // An option the code sets for the first time.
        let mut new = connection();
        new["resource_changes"][0]["change"]["after"]["options"][0]["signup"] = json!(true);
        new["configuration"]["root_module"]["resources"][0]["expressions"]["options"][0]["signup"] =
            json!({ "constant_value": true });
        assert!(!only_unread(&new));
        // Auth0 did show the options, so a difference is real.
        let mut seen = connection();
        seen["resource_changes"][0]["change"]["before"]["options"][0]["strategy_version"] =
            json!(2);
        assert!(!only_unread(&seen));
    }

    #[test]
    fn nothing_known_about_the_last_apply_counts_as_a_change() {
        let mut plan = plan();
        plan["resource_drift"] = json!([]);
        assert!(!only_unread(&plan));
    }

    #[test]
    fn creates_deletes_other_types_and_outputs_count() {
        for actions in [
            json!(["create"]),
            json!(["delete"]),
            json!(["delete", "create"]),
        ] {
            let mut plan = plan();
            plan["resource_changes"][1]["change"]["actions"] = actions;
            assert!(!only_unread(&plan));
        }
        let mut other = plan();
        other["resource_changes"][2]["type"] = json!("auth0_client");
        other["resource_changes"][2]["change"]["actions"] = json!(["update"]);
        assert!(!only_unread(&other));
        let mut output = plan();
        output["output_changes"] = json!({ "x": { "actions": ["update"] } });
        assert!(!only_unread(&output));
        assert!(!only_unread(&json!({})), "an empty plan has no changes");
    }
}
