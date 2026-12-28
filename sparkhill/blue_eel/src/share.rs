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
//! Once a share is live, the learner's practice goes to it during the
//! guardian's learner sessions: [`tracing_json`] is what each finished
//! tracing sends, without the drawing when no live share carries drawings.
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

/// One finished tracing, as the Worker takes it during a learner session
/// (`learner_session::practice_action`). `recording` is the canvas's
/// recording JSON; only its guide lines and points are sent, and those
/// only with `drawings`, when a live share carries them
/// (`learner_session::Session::drawings`). `None` when there is nothing to
/// send (the recording doesn't parse or is empty).
#[must_use]
pub fn tracing_json(
    level: &str,
    expression: &str,
    passed: bool,
    technique: &str,
    lettering: &str,
    recording: &str,
    drawings: bool,
) -> Option<String> {
    let recording: serde_json::Value = serde_json::from_str(recording).ok()?;
    let boundary = recording.get("boundary")?;
    let path = recording.get("path")?.as_array()?;
    if path.is_empty() {
        return None;
    }
    let mut tracing = serde_json::json!({
        "level": level,
        "expression": expression,
        "passed": passed,
        "technique": technique,
        "lettering": lettering,
    });
    if !drawings {
        return Some(tracing.to_string());
    }
    let keep = |v: &serde_json::Value, fields: &[&str]| {
        let mut out = serde_json::Map::new();
        for field in fields {
            if let Some(value) = v.get(*field) {
                out.insert((*field).to_owned(), value.clone());
            }
        }
        serde_json::Value::Object(out)
    };
    let boundary = keep(
        boundary,
        &["capLine", "meanLine", "baseLine", "beardLine", "bottom"],
    );
    let path: Vec<_> = path
        .iter()
        .map(|p| keep(p, &["x", "y", "type", "t"]))
        .collect();
    tracing["recording"] = serde_json::json!({ "boundary": boundary, "path": path });
    Some(tracing.to_string())
}

/// What the panel says once the Worker took the request.
pub const ASKED: &str = "Asked. Nothing is shared yet: approve it under Sharing, then the expert confirms your signed consent form.";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grants::wire::Scope;

    const RECORDING: &str = r#"{"boundary":{"top":0,"capLine":10,"meanLine":40,"baseLine":70,"beardLine":100,"bottom":120},
        "path":[{"x":1,"y":2,"type":"start","t":0,"name":"Ada"},{"x":3,"y":4,"t":9}],"student":"Ada"}"#;

    #[test]
    fn a_tracing_sends_only_the_lines_and_the_points() {
        let json = tracing_json(
            "letter",
            "a",
            true,
            "Tracing",
            "v2 (ideal)",
            RECORDING,
            true,
        )
        .unwrap_or_default();
        assert!(!json.contains("Ada"), "{json}");
        assert!(!json.contains("top"));
        assert!(json.contains(r#""capLine":10"#) && json.contains(r#""type":"start""#));
        assert!(json.contains(r#""expression":"a""#) && json.contains(r#""passed":true"#));
        assert!(tracing_json("letter", "a", true, "T", "v2", "not json", true).is_none());
        let empty = r#"{"boundary":{},"path":[]}"#;
        assert!(tracing_json("letter", "a", true, "T", "v2", empty, true).is_none());
    }

    #[test]
    fn a_tracing_leaves_the_drawing_out_when_no_share_carries_drawings() {
        let sent = |recording| tracing_json("letter", "a", true, "Tracing", "v2", recording, false);
        let json = sent(RECORDING).unwrap_or_default();
        for drawn in ["recording", "path", "boundary", "capLine"] {
            assert!(!json.contains(drawn), "{json}");
        }
        assert!(json.contains(r#""expression":"a""#) && json.contains(r#""passed":true"#));
        // Done with nothing drawn sends nothing, as with a drawing.
        assert!(sent(r#"{"boundary":{},"path":[]}"#).is_none());
    }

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
