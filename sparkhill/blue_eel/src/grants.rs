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
//!
//! A page names an expert or educator by the label a guardian gave them,
//! which starts from the name they typed; their email is looked up when a
//! guardian asks (standards decision 0056).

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

/// What a page calls someone: their `label`, or without one the `email` on
/// their open request. `None` for a share that is live, which holds no email.
fn named<'a>(label: Option<&'a str>, email: &'a str) -> Option<&'a str> {
    label
        .filter(|l| !l.is_empty())
        .or(Some(email).filter(|e| !e.is_empty()))
}

/// `kind` ([`kind_word`]'s) with its article: `an expert`.
fn a_kind(kind: &str) -> &'static str {
    if kind == kind_word(Kind::Educator) {
        "an educator"
    } else {
        "an expert"
    }
}

/// What a page calls the expert or educator of a share: their `label`, the
/// `email` on an open request, or what they are.
#[must_use]
pub fn called<'a>(label: Option<&'a str>, email: &'a str, kind: &str) -> &'a str {
    named(label, email).unwrap_or(a_kind(kind))
}

/// [`called`] with what they are: "Ana, an expert", or only "an expert".
#[must_use]
pub fn called_as(label: Option<&str>, email: &str, kind: &str) -> String {
    let kind = a_kind(kind);
    named(label, email).map_or_else(|| kind.to_owned(), |who| format!("{who}, {kind}"))
}

/// What one scope shares, in plain words, as the learner notice says it.
#[must_use]
pub const fn scope_words(scope: Scope) -> &'static str {
    match scope {
        Scope::Progress => "progress: which letters and words, tries, passes and when",
        Scope::Drawings => "drawings: the newest 3 of each letter or word",
        Scope::Programs => "programs: setting which letters, words and modes they practice",
        Scope::Sessions => "sessions: starting their timed practice on the educator's own tablet",
    }
}

/// A short name for one scope, for lists.
#[must_use]
pub const fn scope_name(scope: Scope) -> &'static str {
    match scope {
        Scope::Progress => "progress",
        Scope::Drawings => "drawings",
        Scope::Programs => "programs",
        Scope::Sessions => "practice sessions",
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

/// The scopes a grant to `kind` may carry: programs and sessions only for
/// educators.
#[must_use]
pub const fn scopes_for(kind: Kind) -> &'static [Scope] {
    match kind {
        Kind::Expert => &[Scope::Progress, Scope::Drawings],
        Kind::Educator => &[
            Scope::Progress,
            Scope::Drawings,
            Scope::Programs,
            Scope::Sessions,
        ],
    }
}

/// What an educator's invitation asks a family for: how the learner does, a
/// program of their own for them, and starting their practice. No drawings.
pub const TEACHING: &[Scope] = &[Scope::Progress, Scope::Programs, Scope::Sessions];

/// Whether the page's refusal `words` say sharing isn't open for this
/// adult yet (`SHARING_OFF` in `../blue_eel_manage_worker/src/grants.rs`).
#[must_use]
pub fn closed(words: &str) -> bool {
    words == "Sharing a learner isn't open yet."
}

/// Whether the adult with `token` may start the practice of the learner
/// with ID `learner`, as an educator they are shared with.
pub async fn teaches(token: &str, learner: &str) -> bool {
    let answer = Answer::parse(
        &eval(&call_path_js(GRANTS_PATH, token, None))
            .join::<String>()
            .await
            .unwrap_or_default(),
    );
    answer.status == 200 && has_student(&answer.body, learner)
}

/// Whether the page in `body` holds the learner with ID `learner` for
/// sessions. It reads only what it needs: this runs in the main file when a
/// session is unlocked, and reading the whole [`GrantsPage`] would add that
/// to every learner's download (SPRK-013).
#[must_use]
pub fn has_student(body: &str, learner: &str) -> bool {
    let page = serde_json::from_str::<serde_json::Value>(body).unwrap_or_default();
    page["held"].as_array().is_some_and(|held| {
        held.iter().any(|h| {
            h["learner"] == learner
                && h["waiting_for_form"] != true
                && h["scopes"]
                    .as_array()
                    .is_some_and(|scopes| scopes.iter().any(|s| s == "sessions"))
        })
    })
}

#[cfg(test)]
mod tests;
