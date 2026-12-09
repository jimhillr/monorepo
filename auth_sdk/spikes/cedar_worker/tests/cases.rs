//! The cases decision 0003 asks Cedar to express.
#![allow(clippy::expect_used)]

use auth_sdk_cedar_spike::{Engine, SAMPLE_ENTITIES};

fn allowed(principal: &str, action: &str, resource: &str) -> bool {
    let engine = Engine::new().expect("policies parse and validate");
    let entities = engine.entities(SAMPLE_ENTITIES).expect("sample entities");
    engine
        .check(
            &entities,
            &format!("User::\"{principal}\""),
            &format!("Action::\"{action}\""),
            resource,
        )
        .allowed
}

#[test]
fn sealed_admin_does_everything_including_appoint() {
    assert!(allowed("auth0|jim", "appoint", "App::\"cookbook\""));
    assert!(allowed("auth0|jim", "manage", "App::\"cookbook\""));
    assert!(allowed("auth0|jim", "edit", "Recipe::\"pie\""));
}

#[test]
fn curator_manages_but_never_appoints() {
    assert!(allowed("auth0|ana", "manage", "App::\"cookbook\""));
    assert!(allowed("auth0|ana", "edit", "Recipe::\"chili\""));
    assert!(!allowed("auth0|ana", "appoint", "App::\"cookbook\""));
}

#[test]
fn owning_team_edits_its_cookbook_and_recipes_only() {
    assert!(allowed("auth0|bo", "edit", "Cookbook::\"family\""));
    assert!(allowed("auth0|bo", "edit", "Recipe::\"chili\""));
    assert!(!allowed("auth0|bo", "edit", "Recipe::\"pie\""));
    assert!(!allowed("auth0|bo", "manage", "App::\"cookbook\""));
}

#[test]
fn nobody_and_unknown_are_denied() {
    assert!(!allowed("auth0|cy", "view", "Recipe::\"chili\""));
    assert!(!allowed("auth0|stranger", "view", "Recipe::\"chili\""));
    // Malformed input fails closed.
    assert!(!allowed("auth0|jim", "appoint", "not an entity"));
}

#[test]
fn reasons_name_the_deciding_policies() {
    let engine = Engine::new().expect("engine");
    let entities = engine.entities(SAMPLE_ENTITIES).expect("entities");
    let answer = engine.check(
        &entities,
        "User::\"auth0|ana\"",
        "Action::\"appoint\"",
        "App::\"cookbook\"",
    );
    assert_eq!(answer.reasons, vec!["only-admin-appoints".to_owned()]);
}

#[test]
fn entities_outside_the_schema_are_refused() {
    let engine = Engine::new().expect("engine");
    // A user can't be put in a Cookbook: the schema only allows Level and Team.
    let bad = r#"[{"uid": {"type": "User", "id": "x"}, "attrs": {}, "parents": [{"type": "Cookbook", "id": "family"}]}]"#;
    assert!(engine.entities(bad).is_err());
}
