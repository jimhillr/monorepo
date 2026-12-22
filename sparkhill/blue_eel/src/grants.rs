//! Guardian-approved grants in Blue Eel (sparkhill decision 0006 item 5,
//! rights phase 3): a guardian shares one learner with an expert or
//! educator, for the scopes they pick, until the grant ends. The API
//! Worker (`../blue_eel_manage_worker/src/grants.rs`) decides everything
//! and answers 503 while `LEARNER_SHARING` is off, so every page here
//! says "isn't open yet" until it is.
//!
//! The pages are in `components/grants.rs`: the guardian's Sharing view
//! and the requests waiting first on My learners, the follow and share
//! links accepted on `/join`, and the expert's follow link and held
//! grants on Learners shared with me.

pub mod consent_form;
pub mod wire;

use dioxus::document::eval;
use wire::{GRANTS_PATH, GrantsAction, GrantsPage, Kind, Scope};

use crate::guardian_mode;
use crate::learner_session::{Answer, call_path_js};

/// `GET` (no `action`) or `POST` one to [`GRANTS_PATH`] with `token`.
pub async fn send(token: &str, action: Option<&GrantsAction>) -> Result<GrantsPage, String> {
    let body = action.and_then(|a| serde_json::to_string(a).ok());
    let answer = Answer::parse(
        &eval(&call_path_js(GRANTS_PATH, token, body.as_deref()))
            .join::<String>()
            .await
            .unwrap_or_default(),
    );
    guardian_mode::read_as(answer.status, &answer.body)
}

/// Who receives a grant, in the page's words.
#[must_use]
pub const fn kind_word(kind: Kind) -> &'static str {
    match kind {
        Kind::Expert => "expert",
        Kind::Educator => "educator",
    }
}

/// What one scope shares, in plain words, as the learner notice says it.
#[must_use]
pub const fn scope_words(scope: Scope) -> &'static str {
    match scope {
        Scope::Progress => "progress: which letters and words, tries, passes and when",
        Scope::Drawings => "drawings: the newest 3 of each letter or word",
        Scope::Programs => "programs: setting which letters, words and modes they practice",
    }
}

/// A short name for one scope, for lists.
#[must_use]
pub const fn scope_name(scope: Scope) -> &'static str {
    match scope {
        Scope::Progress => "progress",
        Scope::Drawings => "drawings",
        Scope::Programs => "programs",
    }
}

/// The scopes in plain words, joined: `progress and drawings`.
#[must_use]
pub fn scope_list(scopes: &[Scope]) -> String {
    let names: Vec<&str> = scopes.iter().map(|s| scope_name(*s)).collect();
    match names.as_slice() {
        [] => "nothing".to_owned(),
        [one] => (*one).to_owned(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// The scopes a grant to `kind` may carry: programs only for educators.
#[must_use]
pub const fn scopes_for(kind: Kind) -> &'static [Scope] {
    match kind {
        Kind::Expert => &[Scope::Progress, Scope::Drawings],
        Kind::Educator => &[Scope::Progress, Scope::Drawings, Scope::Programs],
    }
}

#[cfg(test)]
mod tests;
