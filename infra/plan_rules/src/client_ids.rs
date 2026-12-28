//! The client ID of each app that signs people in, which a page needs and
//! only Auth0 can make up. It is public (every browser that signs in sends
//! it), so the `auth0` stack has it as an output named
//! `<project>`[`OUTPUT_SUFFIX`] and `infra guard` prints one [`PREFIX`] line
//! for each. Secret management's `GET /runs/<id>/plan` hands those lines to
//! agents (`chores creds runs --run <id> --plan`), so nobody copies one from
//! Auth0's dashboard.

use serde_json::Value;

/// The start of every client ID line in a plan job's log.
pub const PREFIX: &str = "plan-client-id: ";
/// What the name of such an output ends with.
pub const OUTPUT_SUFFIX: &str = "_client_id";
/// Auth0's client IDs are this many letters and digits. Its client secrets
/// are twice as long, so one can't pass for an ID.
const LENGTH: usize = 32;

/// One line per client ID the plan knows. An output that is marked
/// sensitive, isn't known until apply or doesn't read as an ID has none.
#[must_use]
pub fn lines(plan: &Value) -> Vec<String> {
    plan.get("output_changes")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
        .filter(|(_, change)| change.get("after_sensitive") != Some(&Value::Bool(true)))
        .filter_map(|(name, change)| {
            let app = name.strip_suffix(OUTPUT_SUFFIX)?;
            let id = change.get("after")?.as_str()?;
            is_client_id(id)
                .then(|| format!("{PREFIX}{}", serde_json::json!({ "app": app, "id": id })))
        })
        .collect()
}

fn is_client_id(text: &str) -> bool {
    text.len() == LENGTH && text.bytes().all(|b| b.is_ascii_alphanumeric())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const ID: &str = "abcdefghijklmnopqrstuvwxyz012345";

    #[test]
    fn prints_each_known_client_id() {
        let plan = json!({ "output_changes": {
            "bear_down_client_id": { "actions": ["create"], "after": ID, "after_sensitive": false },
            "sign_in_origin": { "actions": ["no-op"], "after": "x.edge.example" }
        }});
        // secret management's test reads the same file.
        let printed = include_str!("../../../secrets/service/tests/fixtures/plan-client-ids.txt");
        assert_eq!(lines(&plan), printed.lines().collect::<Vec<_>>());
    }

    #[test]
    fn prints_nothing_that_is_not_a_public_client_id() {
        let secret = "s".repeat(64);
        for change in [
            json!({ "after": ID, "after_sensitive": true }),
            json!({ "after": secret, "after_sensitive": false }),
            json!({ "after": "not-an-id-but-exactly-32-letters", "after_sensitive": false }),
            json!({ "after_unknown": true }),
        ] {
            let plan = json!({ "output_changes": { "x_client_id": change } });
            assert_eq!(lines(&plan), [] as [String; 0], "{plan}");
        }
        assert_eq!(lines(&json!({})), [] as [String; 0]);
    }
}
