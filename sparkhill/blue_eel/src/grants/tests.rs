//! Blue Eel's copy of the grants wire against the Worker's file, and the
//! words the pages build from it.

use super::wire::{GrantsAction, GrantsPage, Kind, Scope};
use super::{scope_list, scopes_for};

/// The Worker's file of the JSON both sides use.
const WIRE: &str = include_str!("../../../blue_eel_manage_worker/tests/grants-wire.json");

#[derive(serde::Deserialize)]
struct Wire {
    actions: Vec<GrantsAction>,
    page: GrantsPage,
}

#[test]
fn the_wire_file_reads_as_blue_eels_types_both_ways() {
    let wire: Wire =
        serde_json::from_str(WIRE).unwrap_or_else(|e| panic!("tests/grants-wire.json: {e}"));
    assert_eq!(wire.actions.len(), 12, "every action the Worker takes");
    for action in &wire.actions {
        let json = serde_json::to_string(action).unwrap_or_default();
        assert_eq!(
            serde_json::from_str::<GrantsAction>(&json).ok().as_ref(),
            Some(action)
        );
    }
    let page = serde_json::to_string(&wire.page).unwrap_or_default();
    assert_eq!(
        serde_json::from_str::<GrantsPage>(&page).ok(),
        Some(wire.page)
    );
}

#[test]
fn an_unknown_field_is_refused() {
    let typo = r#"{"action":"revoke","grant":"g1","name":"Robin Smith"}"#;
    assert!(serde_json::from_str::<GrantsAction>(typo).is_err());
}

#[test]
fn scopes_read_as_plain_words_and_programs_are_for_educators_only() {
    assert_eq!(scope_list(&[]), "nothing");
    assert_eq!(scope_list(&[Scope::Progress]), "progress");
    assert_eq!(
        scope_list(&[Scope::Progress, Scope::Drawings]),
        "progress and drawings"
    );
    assert_eq!(
        scope_list(&[Scope::Progress, Scope::Drawings, Scope::Programs]),
        "progress, drawings and programs"
    );
    assert!(!scopes_for(Kind::Expert).contains(&Scope::Programs));
    assert!(scopes_for(Kind::Educator).contains(&Scope::Programs));
}
