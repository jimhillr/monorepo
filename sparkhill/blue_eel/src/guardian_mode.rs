//! Guardian mode (sparkhill decision 0006 item 13, standards decision
//! 0044): the guardian's pages inside Blue Eel itself, so learners and
//! guardians only ever use this one app. It is what a guardian sees after
//! signing in on the tablet and before a learner session starts
//! ([`crate::learner_session`]): today My learners (the notice, the adult
//! question, adding learners, inviting and joining as a second guardian),
//! each learner's Data page (phase 2, `components/learner_data.rs`), and
//! later grant approvals (phase 3).
//!
//! The API Worker decides everything: it checks the guardian's
//! token and ownership on every call, from Blue Eel's origin
//! (`LEARNER_ORIGINS`). The token stays in the app's memory, never in the
//! device's storage. Guardian mode is reached only through the guardian
//! sign-in, so it is off wherever [`crate::learner_session::ON`] is.

mod code;
pub mod invitation;
pub mod wire;

pub use code::{spaced, typed};
use wire::GuardianPage;

/// What the Worker answered, once it has.
pub type Loaded = Option<Result<GuardianPage, String>>;

/// What a `status` and `body` from [`wire::GUARDIAN_PATH`] mean: the page,
/// or a sentence for the guardian.
pub fn read(status: i64, body: &str) -> Result<GuardianPage, String> {
    read_as(status, body)
}

/// [`read`] for any answer the guardian route gives: a Data page or an
/// export as well as the guardian's page.
pub fn read_as<T: serde::de::DeserializeOwned>(status: i64, body: &str) -> Result<T, String> {
    #[derive(serde::Deserialize)]
    struct ErrorBody {
        error: String,
    }
    match status {
        200 => serde_json::from_str(body).map_err(|_| UNEXPECTED.to_owned()),
        401 => Err("Your sign-in has run out. Sign in again from Settings.".to_owned()),
        400 | 403 | 404 | 429 | 503 => Err(serde_json::from_str::<ErrorBody>(body)
            .map_or_else(|_| UNEXPECTED.to_owned(), |e| sentence(&e.error))),
        -1 => Err(
            "Blue Eel couldn't reach its server. Check the connection and try again.".to_owned(),
        ),
        _ => Err(UNEXPECTED.to_owned()),
    }
}

const UNEXPECTED: &str = "Blue Eel's server didn't answer as expected. Try again in a minute.";

/// The Worker's error as a sentence: a capital first and a full stop.
fn sentence(text: &str) -> String {
    let mut chars = text.chars();
    let mut out: String = chars
        .next()
        .map_or_else(String::new, |c| c.to_uppercase().collect());
    out.push_str(chars.as_str());
    if !out.ends_with('.') {
        out.push('.');
    }
    out
}

#[cfg(test)]
mod tests;
