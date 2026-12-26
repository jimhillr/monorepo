use auth_sdk_authz::flags::MemoryFlagStore;

use super::*;
use crate::access::tests::{NOW, run, with_expert};

fn flags() -> FlagService<MemoryFlagStore> {
    service(MemoryFlagStore::new()).unwrap()
}

/// The admin's `POST /api/flags` with `body`.
fn post(flags: &FlagService<MemoryFlagStore>, body: &str) -> ApiResponse {
    run(admin(
        &with_expert(),
        Some(flags),
        "auth0|owner",
        "POST",
        body,
        NOW,
    ))
}

#[test]
fn the_flags_parse_and_sharing_is_off_by_default() {
    let flags = flags();
    let resolved = run(flags.resolve(Some("auth0|expert"), NOW));
    assert_eq!(resolved.choice(LEARNER_SHARING), Some("off"));
    assert_eq!(flags.personas().personas().len(), 4);
}

#[test]
fn the_committed_migration_is_the_one_auth_sdk_writes() {
    assert_eq!(
        include_str!("../../migrations/0015_blue_eel_flags.sql"),
        migration().unwrap(),
        "regenerate migrations/0015_blue_eel_flags.sql from flags::migration()"
    );
}

#[test]
fn the_switch_opens_sharing_for_everyone() {
    assert!(run(sharing_on(
        true,
        None::<&FlagService<MemoryFlagStore>>,
        "auth0|anyone",
        NOW
    )));
    assert!(!run(sharing_on(
        false,
        None::<&FlagService<MemoryFlagStore>>,
        "auth0|anyone",
        NOW
    )));
    assert!(!run(sharing_on(false, Some(&flags()), "auth0|anyone", NOW)));
}

#[test]
fn the_admin_turns_sharing_on_for_one_expert_only() {
    let flags = flags();
    let set = post(
        &flags,
        r#"{"action":"set_for","sub":"auth0|expert","flag":"learner_sharing","choice":"on","why":"trying sharing","ends_at":null}"#,
    );
    assert_eq!(set.status, 200, "{}", set.body);
    assert!(run(sharing_on(false, Some(&flags), "auth0|expert", NOW)));
    assert!(!run(sharing_on(false, Some(&flags), "auth0|guardian", NOW)));
    assert!(!run(sharing_on(false, Some(&flags), "auth0|owner", NOW)));
}

#[test]
fn on_for_everyone_opens_it_for_anyone_signed_in() {
    let flags = flags();
    let set = post(
        &flags,
        r#"{"action":"set_state","flag":"learner_sharing","state":"on","why":"sharing for all"}"#,
    );
    assert_eq!(set.status, 200, "{}", set.body);
    assert!(run(sharing_on(false, Some(&flags), "auth0|guardian", NOW)));
}

#[test]
fn a_store_that_fails_keeps_sharing_off() {
    let flags = flags();
    post(
        &flags,
        r#"{"action":"set_state","flag":"learner_sharing","state":"on","why":"sharing for all"}"#,
    );
    flags.store().fail(true);
    // A minute later, past the cached states.
    assert!(!run(sharing_on(
        false,
        Some(&flags),
        "auth0|guardian",
        NOW + 120
    )));
}

#[test]
fn nobody_but_the_admin_sees_or_changes_flags() {
    let flags = flags();
    let access = with_expert();
    for sub in ["auth0|expert", "auth0|guardian"] {
        for method in ["GET", "POST"] {
            let body = r#"{"action":"set_state","flag":"learner_sharing","state":"on","why":"me"}"#;
            let reply = run(admin(&access, Some(&flags), sub, method, body, NOW));
            assert_eq!(reply.status, 403, "{sub} {method}");
        }
    }
    assert!(!run(sharing_on(false, Some(&flags), "auth0|expert", NOW)));
    let page = run(admin(&access, Some(&flags), "auth0|owner", "GET", "", NOW));
    assert_eq!(page.status, 200);
    assert!(page.body.contains("learner_sharing"), "{}", page.body);
}

#[test]
fn a_guardian_cant_be_picked_by_a_typed_id() {
    let reply = post(
        &flags(),
        r#"{"action":"set_for","sub":"auth0|guardian","flag":"learner_sharing","choice":"on","why":"typed","ends_at":null}"#,
    );
    assert_eq!(reply.status, 400, "{}", reply.body);
}

#[test]
fn no_store_is_a_503_for_the_admin() {
    let reply = run(admin(
        &with_expert(),
        None::<&FlagService<MemoryFlagStore>>,
        "auth0|owner",
        "GET",
        "",
        NOW,
    ));
    assert_eq!(reply.status, 503);
}

#[test]
fn v1_flags_gives_the_caller_theirs_and_strangers_the_defaults() {
    let flags = flags();
    post(
        &flags,
        r#"{"action":"set_for","sub":"auth0|expert","flag":"learner_sharing","choice":"on","why":"trying sharing","ends_at":null}"#,
    );
    let expert = run(for_caller(Some(&flags), Some("auth0|expert"), NOW));
    assert_eq!(expert.status, 200);
    assert_eq!(
        expert.body,
        r#"{"flags":{"learner_sharing":"on","runway_bar":"off","school_accounts":"off","seasonal_touches":"off"},"persona":null}"#
    );
    let defaults = r#"{"flags":{"learner_sharing":"off","runway_bar":"off","school_accounts":"off","seasonal_touches":"off"},"persona":null}"#;
    assert_eq!(run(for_caller(Some(&flags), None, NOW)).body, defaults);
    assert_eq!(
        run(for_caller(
            None::<&FlagService<MemoryFlagStore>>,
            Some("auth0|expert"),
            NOW
        ))
        .body,
        defaults
    );
}

#[test]
fn the_runway_bar_is_previewed_by_chosen_people_and_never_on_for_everyone() {
    let flags = flags();
    let all = post(
        &flags,
        r#"{"action":"set_state","flag":"runway_bar","state":"on","why":"all"}"#,
    );
    assert_eq!(all.status, 400, "{}", all.body);
    assert!(
        all.body.contains("until sponsorship is live"),
        "{}",
        all.body
    );
    let me = post(
        &flags,
        r#"{"action":"set_for","sub":"auth0|owner","flag":"runway_bar","choice":"on","why":"preview","ends_at":null}"#,
    );
    assert_eq!(me.status, 200, "{}", me.body);
    let sees = |sub: &str| {
        let user = auth_sdk_token_check::User {
            sub: sub.to_owned(),
            email: None,
        };
        let acting = run(crate::persona::acting(Some(&flags), user, NOW));
        let answer = crate::persona::route::me(
            ApiResponse {
                status: 200,
                body: "{}".to_owned(),
            },
            &acting,
            false,
        );
        answer.body.contains(r#""runway_bar":true"#)
    };
    assert!(sees("auth0|owner"));
    assert!(!sees("auth0|expert"));
}

#[test]
fn the_seasonal_touch_can_be_on_for_one_person_or_for_everyone() {
    let flags = flags();
    let sees = |sub: &str| {
        let user = auth_sdk_token_check::User {
            sub: sub.to_owned(),
            email: None,
        };
        let acting = run(crate::persona::acting(Some(&flags), user, NOW));
        let answer = ApiResponse {
            status: 200,
            body: "{}".to_owned(),
        };
        crate::persona::route::me(answer, &acting, false)
            .body
            .contains(r#""seasonal_touches":true"#)
    };
    assert!(!sees("auth0|owner"));
    let me = post(
        &flags,
        r#"{"action":"set_for","sub":"auth0|owner","flag":"seasonal_touches","choice":"on","why":"preview","ends_at":null}"#,
    );
    assert_eq!(me.status, 200, "{}", me.body);
    assert!(sees("auth0|owner") && !sees("auth0|expert"));
    let all = post(
        &flags,
        r#"{"action":"set_state","flag":"seasonal_touches","state":"on","why":"all"}"#,
    );
    assert_eq!(all.status, 200, "{}", all.body);
    assert!(sees("auth0|expert"));
}
