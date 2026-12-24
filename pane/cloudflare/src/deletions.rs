//! The Account deletions light: what the account service (auth_sdk
//! decision 0008) says about accounts that wait too long to be deleted,
//! erased or kept. Pane asks, because a shared service never calls the dev
//! plane (standards/docs/planes.md).

use auth_sdk_account::wire::{INTERNAL_HOST, STUCK_PATH, Stuck};
use pane_model::Health;
use pane_model::lights::Lookup;

/// The `service` of its row in `standards/repo-health.toml`.
pub const SERVICE: &str = "account-service";

/// What pane asks.
#[must_use]
pub fn url() -> String {
    format!("https://{INTERNAL_HOST}{STUCK_PATH}")
}

/// The light for the service's answer: its status and body, or why it
/// couldn't be asked. No answer is as bad as a bad one.
pub fn lookup(answer: Result<(u16, String), String>) -> Lookup {
    let stuck = answer.and_then(|(status, body)| match status {
        200 => serde_json::from_str::<Stuck>(&body).map_err(|e| e.to_string()),
        status => Err(format!("it answered {status}")),
    });
    match stuck {
        Err(why) => Lookup::NoAnswer(format!("the account service didn't say: {why}")),
        Ok(stuck) if stuck.accounts == 0 => Lookup::Answered {
            light: Health::Green,
            reason: "no account has waited more than a day".into(),
        },
        Ok(stuck) => Lookup::Answered {
            light: Health::Red,
            reason: describe(&stuck),
        },
    }
}

/// "3 accounts have waited more than a day, on blue_eel (2) and auth0 (1)".
fn describe(stuck: &Stuck) -> String {
    let who = match (stuck.accounts, stuck.or_more) {
        (1, false) => "1 account has".to_owned(),
        (n, false) => format!("{n} accounts have"),
        (n, true) => format!("{n} or more accounts have"),
    };
    let on: Vec<String> = stuck
        .waiting_on
        .iter()
        .map(|w| format!("{} ({})", w.name, w.accounts))
        .collect();
    format!("{who} waited more than a day, on {}", on.join(" and "))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn said(status: u16, body: &str) -> Lookup {
        lookup(Ok((status, body.to_owned())))
    }

    fn red(reason: &str) -> Lookup {
        Lookup::Answered {
            light: Health::Red,
            reason: reason.into(),
        }
    }

    #[test]
    fn stuck_accounts_turn_it_red_and_name_what_they_wait_on() {
        assert_eq!(
            said(200, r#"{"accounts":0,"or_more":false,"waiting_on":[]}"#),
            Lookup::Answered {
                light: Health::Green,
                reason: "no account has waited more than a day".into()
            }
        );
        assert_eq!(
            said(
                200,
                r#"{"accounts":1,"waiting_on":[{"name":"auth0","accounts":1}]}"#
            ),
            red("1 account has waited more than a day, on auth0 (1)")
        );
        assert_eq!(
            said(
                200,
                r#"{"accounts":40,"or_more":true,"waiting_on":[{"name":"auth0","accounts":2},{"name":"blue_eel","accounts":38}]}"#
            ),
            red("40 or more accounts have waited more than a day, on auth0 (2) and blue_eel (38)")
        );
    }

    #[test]
    fn no_answer_is_no_report() {
        for answer in [
            Err("no binding".to_owned()),
            Ok((503, "{}".to_owned())),
            Ok((200, "{}".to_owned())),
            Ok((200, "<html>".to_owned())),
        ] {
            assert!(matches!(lookup(answer), Lookup::NoAnswer(_)));
        }
    }

    #[test]
    fn the_health_file_and_the_binding_name_the_service() {
        let health = include_str!("../../../standards/repo-health.toml");
        assert!(health.contains(&format!("service = \"{SERVICE}\"")));
        let config = include_str!("../wrangler.toml");
        assert!(config.contains("binding = \"ACCOUNT\"\nservice = \"jhr-sv-p1-aa57ecnj\""));
    }
}
