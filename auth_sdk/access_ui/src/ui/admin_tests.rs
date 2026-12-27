//! The page of an app whose admins are in the app (decision 0006): who can
//! be made an admin, the last one's row, and what every admin is told.

use dioxus::prelude::*;

use super::client::read;
use super::tests::{DEC_12_2026, render, sample, text};
use super::{AdminChangesNotice, AdminChangesNoticeProps, done_text};
use crate::wire::{
    ADMIN_RELATION, AccessPage, Action, HistoryLine, LevelView, NO_LONGER_ADMIN, PersonView,
};

fn admin(sub: &str, label: &str) -> PersonView {
    PersonView {
        sub: sub.into(),
        label: Some(label.into()),
        email: None,
        relation: ADMIN_RELATION.into(),
        appointed_at: DEC_12_2026,
    }
}

/// One admin, Ann with a level and Bob asking.
fn in_app() -> AccessPage {
    let mut page = sample();
    page.admins_in_app = true;
    page.levels.insert(
        0,
        LevelView {
            relation: ADMIN_RELATION.into(),
            name: "Admin".into(),
            description: "Everything.".into(),
        },
    );
    page.people.insert(0, admin("auth0|jim", "Jim"));
    page
}

#[test]
fn auth_010_make_admin_is_a_button_and_never_in_the_list_of_levels() {
    let html = render(in_app(), None);
    for who in ["Ann, therapist", "bob@example.com"] {
        let label = format!(r#"aria-label="Make {who} an admin""#);
        assert!(html.contains(&label), "{html}");
    }
    assert!(!html.contains(r#"value="admin""#), "{html}");
    assert!(!html.contains("Set in the repo"), "{html}");
    assert!(
        text(&html).contains("Everything."),
        "the level is described"
    );
    // An app that hasn't moved offers none of it.
    assert!(!render(sample(), None).contains("Make admin"));
}

#[test]
fn auth_010_the_only_admin_has_no_way_out_and_a_hint_to_add_another() {
    let mut page = in_app();
    page.people.truncate(1);
    page.requests.clear();
    let html = render(page.clone(), None);
    assert!(html.contains("The only admin, and there always has to be one"));
    assert!(html.contains("There is only one admin. Make someone else"));
    assert!(html.contains("Nobody else has access yet."));
    assert!(!html.contains(">Remove</button>"), "{html}");
    assert!(!html.contains("<select"), "{html}");

    page.people.push(admin("auth0|ann", "Ann, therapist"));
    let html = render(page, None);
    assert!(!html.contains("only admin"), "{html}");
    assert!(!html.contains("only one admin"), "{html}");
    assert_eq!(html.matches(">Remove</button>").count(), 2);
    assert_eq!(html.matches(r#"value="admin""#).count(), 2);
    assert!(!html.contains("Make admin"), "they are admins already");
}

#[test]
fn auth_010_every_admin_sees_the_notice_of_a_change() {
    let notice = |changes| {
        let mut dom =
            VirtualDom::new_with_props(AdminChangesNotice, AdminChangesNoticeProps { changes });
        dom.rebuild_in_place();
        dioxus_ssr::render(&dom)
    };
    assert!(!notice(vec![]).contains("admins changed"));
    let line = HistoryLine {
        id: 2,
        at: DEC_12_2026,
        text: "Jim gave Ann the Admin level.".into(),
    };
    let html = notice(vec![line.clone()]);
    assert!(html.contains(r#"role="status""#), "{html}");
    let told = "Dec 12, 2026: Jim gave Ann the Admin level.";
    assert!(html.contains(told), "{html}");

    let mut page = in_app();
    page.admin_changes = vec![line];
    assert!(render(page, None).contains(told));
}

#[test]
fn auth_011_an_admin_nobody_named_shows_as_their_level_and_can_be_named() {
    let mut page = in_app();
    page.people.truncate(1);
    page.people[0].label = None;
    let html = render(page.clone(), None);
    assert!(text(&html).contains("Admin (access since Dec 12, 2026)"));
    assert!(html.contains(">Name them</button>"), "{html}");
    page.labels = false;
    assert!(!render(page, None).contains("Name them"));
}

#[test]
fn auth_010_making_an_admin_says_who() {
    let sub = "auth0|bob".to_owned();
    let make = |label: &str| Action::MakeAdmin {
        sub: sub.clone(),
        label: label.to_owned(),
    };
    let done = done_text(&in_app(), &make("Bob, teacher"));
    assert!(done.starts_with("Bob, teacher is now an admin."));
    let unnamed = done_text(&in_app(), &make(""));
    assert!(unnamed.starts_with("The person who asked is now an admin."));
    let stepped_down = AccessPage {
        no_longer_admin: true,
        ..AccessPage::default()
    };
    assert_eq!(
        read(200, &serde_json::to_string(&stepped_down).unwrap()),
        Err(NO_LONGER_ADMIN.to_owned())
    );
}
