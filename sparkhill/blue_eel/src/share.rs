//! Asking to share one learner's practice with a Blue Eel expert, from the
//! Share panel in Practice settings (`components/share_panel.rs`).
//!
//! Sharing is a grant a guardian approves (sparkhill decision 0006 items
//! 4 and 5, rights phase 3). Decision 0005's device-keyed sharing, where
//! the tablet held a random key and sent each tracing with it, is retired:
//! nothing about a learner is keyed to a device. During a guardian's
//! learner session, with guardian features back on, the panel sends
//! [`GrantsAction::Ask`] to the API Worker with the guardian's own token
//! and the learner's ID, never their nickname. That is only a request:
//! the guardian approves it later under Sharing, after reading what it
//! shares, and the expert then confirms the consent form the guardian
//! signed. Nothing is shared before both.
//!
//! The calls go to [`API_ORIGIN`] only, which the Content Security
//! Policy names in `connect-src` (`../blue_eel_cloudflare/_headers`).

use crate::grants::scopes_for;
use crate::grants::wire::{GrantsAction, Kind};

/// Where Blue Eel's API Worker answers: its own host, `api.<site>` (SUB-002,
/// cost decision 0005).
pub const API_ORIGIN: &str = "https://api.blue-eel.jimhillr.com";

/// The request the panel sends for the session's learner `learner` (their
/// ID) and the expert who signs in with `email`: progress and drawings,
/// the most an expert's grant carries. The guardian still sees both
/// before approving.
#[must_use]
pub fn ask(learner: &str, email: &str) -> GrantsAction {
    GrantsAction::Ask {
        learner: learner.to_owned(),
        email: email.trim().to_owned(),
        scopes: scopes_for(Kind::Expert).to_vec(),
    }
}

/// What the panel says once the Worker took the request.
pub const ASKED: &str = "Asked. Nothing is shared yet: approve it under Sharing, then the expert confirms your signed consent form.";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grants::wire::Scope;

    #[test]
    fn an_ask_names_the_learner_by_id_and_asks_for_progress_and_drawings() {
        let action = ask("l1", "  ana@example.com ");
        assert_eq!(
            action,
            GrantsAction::Ask {
                learner: "l1".into(),
                email: "ana@example.com".into(),
                scopes: vec![Scope::Progress, Scope::Drawings],
            }
        );
        let json = serde_json::to_string(&action).unwrap();
        assert!(json.contains(r#""action":"ask""#), "{json}");
    }
}
