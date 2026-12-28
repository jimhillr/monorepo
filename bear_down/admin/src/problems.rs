//! What is wrong with the live service right now, each with its fix, from its
//! `/api/problems` (`../live/src/watch.rs`), which answers only the admin.

use serde::Deserialize;

use crate::account::Token;

/// On the site's own host (`PATH` in `../live/src/watch.rs`).
#[cfg(any(target_arch = "wasm32", test))]
const PROBLEMS: &str = "/api/problems";

/// One thing that is wrong, in the live service's words.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Problem {
    pub key: String,
    pub what: String,
    pub fix: String,
}

/// What the live service says: `None` when it didn't answer as expected.
pub type Live = Option<Vec<Problem>>;

/// The `problems` in the answer.
#[must_use]
pub fn parse(body: &str) -> Live {
    #[derive(Deserialize)]
    struct Answer {
        problems: Vec<Problem>,
    }
    serde_json::from_str::<Answer>(body)
        .ok()
        .map(|a| a.problems)
}

#[cfg(target_arch = "wasm32")]
pub async fn read(token: &Token) -> Live {
    let answer = reqwest::Client::new()
        .get(crate::session::here(PROBLEMS))
        .bearer_auth(&token.0)
        .send()
        .await
        .ok()?;
    if !answer.status().is_success() {
        return None;
    }
    parse(&answer.text().await.ok()?)
}

/// Native builds (tests) have no browser to ask with.
#[cfg(not(target_arch = "wasm32"))]
pub async fn read(_token: &Token) -> Live {
    parse("")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_answer_with_no_list_is_not_all_well() {
        assert_eq!(parse(r#"{"problems":[]}"#), Some(vec![]));
        for body in ["", "{}", r#"{"problems":[{"what":"x"}]}"#] {
            assert_eq!(parse(body), None, "{body}");
        }
    }

    #[test]
    fn the_worker_answers_there() {
        let watch = include_str!("../../live/src/watch.rs");
        assert!(watch.contains(&format!("PATH: &str = \"{PROBLEMS}\"")));
    }
}
