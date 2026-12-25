//! The light of a live product that says for itself what is wrong: a row of
//! `standards/repo-health.toml` whose `service` is the product's public
//! `/infoz` address. That answer has a `problems` list, empty when all is
//! well. Pane asks each time it works out the lights, because a product
//! never calls the dev plane (standards/docs/planes.md). The rules for what
//! is a problem, its words and what to do about it live in the product, never
//! here (standards/docs/planes.md, rule 5).

use pane_model::Health;
use pane_model::lights::Lookup;
use pane_model::repo_health::RepoHealth;
use serde::Deserialize;

/// How long a product has to answer, in seconds, so one that is down can't
/// hold up the other lights.
pub const ANSWER_WITHIN: u64 = 5;

#[derive(Deserialize)]
struct Info {
    problems: Vec<Problem>,
}

#[derive(Deserialize)]
struct Problem {
    what: String,
    /// What to do about it.
    #[serde(default)]
    fix: String,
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
        Ok(info) if info.problems.is_empty() => Lookup::Answered {
            light: Health::Green,
            reason: "the live service reports no problems".into(),
        },
        Ok(info) => {
            let said: Vec<String> = info
                .problems
                .into_iter()
                .flat_map(|p| [p.what, p.fix])
                .filter(|words| !words.is_empty())
                .collect();
            Lookup::Answered {
                light: Health::Red,
                reason: said.join(" "),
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
    fn a_problem_turns_it_red_in_the_products_own_words() {
        assert_eq!(
            said(200, r#"{"project":"bear_down/live","problems":[]}"#),
            Lookup::Answered {
                light: Health::Green,
                reason: "the live service reports no problems".into()
            }
        );
        assert_eq!(
            said(
                200,
                r#"{"problems":[{"key":"a","what":"One.","fix":"Do this."},{"key":"b","what":"Two."}]}"#
            ),
            Lookup::Answered {
                light: Health::Red,
                reason: "One. Do this. Two.".into()
            }
        );
    }

    #[test]
    fn no_answer_is_no_report() {
        for answer in [
            Err("no answer in 5 seconds".to_owned()),
            Ok((503, r#"{"problems":[]}"#.to_owned())),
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
