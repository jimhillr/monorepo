//! What is wrong with the live service right now, from its public
//! `/infoz` (`problems`, `../live/src/watch.rs`), each with its fix.

use serde::Deserialize;

/// The live Worker's `/infoz` on the site's own host (`INFO_ON_THE_SITE` in
/// `../live/src/routes.rs`).
#[cfg(any(target_arch = "wasm32", test))]
const INFOZ: &str = "/api/infoz";

/// One thing that is wrong, in the live service's words.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Problem {
    pub key: String,
    pub what: String,
    pub fix: String,
}

/// What the live service says: `None` when it didn't answer as expected.
pub type Live = Option<Vec<Problem>>;

/// The `problems` in an `/infoz` body.
#[must_use]
pub fn parse(body: &str) -> Live {
    #[derive(Deserialize)]
    struct Infoz {
        problems: Vec<Problem>,
    }
    serde_json::from_str::<Infoz>(body).ok().map(|i| i.problems)
}

#[cfg(target_arch = "wasm32")]
pub async fn read() -> Live {
    let answer = reqwest::get(crate::session::here(INFOZ)).await.ok()?;
    if !answer.status().is_success() {
        return None;
    }
    parse(&answer.text().await.ok()?)
}

/// Native builds (tests) have no browser to ask with.
#[cfg(not(target_arch = "wasm32"))]
pub async fn read() -> Live {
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
        let routes = include_str!("../../live/src/routes.rs");
        assert!(routes.contains(&format!("INFO_ON_THE_SITE: &str = \"{INFOZ}\"")));
    }
}
