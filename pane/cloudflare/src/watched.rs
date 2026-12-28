//! The light of a live product that says for itself whether all is well: a
//! row of `standards/repo-health.toml` whose `service` is the product's
//! public `/infoz` address. That answer's `status` is `live` or `degraded`,
//! and never says why, because anyone can read it (standards/docs/security.md,
//! rule 12). Pane asks each time it works out the lights, because a product
//! never calls the dev plane (standards/docs/planes.md). What is wrong and
//! what to do about it are on the product's own admin page, never here
//! (standards/docs/planes.md, rule 5); the row's `red` says where that is.

use pane_model::Health;
use pane_model::lights::Lookup;
use pane_model::repo_health::RepoHealth;
use serde::Deserialize;

/// How long a product has to answer, in seconds, so one that is down can't
/// hold up the other lights.
pub const ANSWER_WITHIN: u64 = 5;

#[derive(Deserialize)]
struct Info {
    status: Status,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Status {
    Live,
    Degraded,
}

/// The addresses to ask: every `service` that is one.
pub fn addresses(health: &RepoHealth) -> Vec<String> {
    health
        .domain
        .iter()
        .flat_map(|d| &d.row)
        .filter_map(|row| row.service.clone())
        .filter(|service| service.starts_with("https://"))
        .collect()
}

/// The light for a product's answer: its status and body, or why it
/// couldn't be asked. No answer is as bad as a bad one.
pub fn lookup(answer: Result<(u16, String), String>) -> Lookup {
    let info = answer.and_then(|(status, body)| match status {
        200 => serde_json::from_str::<Info>(&body).map_err(|e| e.to_string()),
        status => Err(format!("it answered {status}")),
    });
    match info {
        Err(why) => Lookup::NoAnswer(format!("the live service didn't say: {why}")),
        Ok(info) => {
            let (light, reason) = match info.status {
                Status::Live => (Health::Green, "the live service says it is live"),
                Status::Degraded => (
                    Health::Red,
                    "the live service says it is degraded; its admin page says what is wrong",
                ),
            };
            Lookup::Answered {
                light,
                reason: reason.into(),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn said(status: u16, body: &str) -> Lookup {
        lookup(Ok((status, body.to_owned())))
    }

    #[test]
    fn live_is_green_and_degraded_is_red() {
        let light = |body| match said(200, body) {
            Lookup::Answered { light, .. } => Some(light),
            _ => None,
        };
        let live = r#"{"project":"bear_down/live","status":"live"}"#;
        assert_eq!(light(live), Some(Health::Green));
        assert_eq!(light(r#"{"status":"degraded"}"#), Some(Health::Red));
    }

    #[test]
    fn no_answer_is_no_report() {
        for answer in [
            Err("no answer in 5 seconds".to_owned()),
            Ok((503, r#"{"status":"live"}"#.to_owned())),
            Ok((200, r#"{"status":"fine"}"#.to_owned())),
            Ok((200, "{}".to_owned())),
            Ok((200, "<html>".to_owned())),
        ] {
            assert!(matches!(lookup(answer), Lookup::NoAnswer(_)));
        }
    }

    #[test]
    fn only_addresses_are_asked() {
        let health = r#"
            [[domain]]
            name = "Data"
            summary = "s"
            [[domain.row]]
            area = "A product"
            runs = "r"
            checks = "c"
            red = "r"
            service = "https://api.product.example/infoz"
            [[domain.row]]
            area = "Ours"
            runs = "r"
            checks = "c"
            red = "r"
            service = "account-deletions"
        "#;
        let health: RepoHealth = toml::from_str(health).unwrap();
        assert_eq!(addresses(&health), ["https://api.product.example/infoz"]);
    }
}
