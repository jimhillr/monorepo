//! What a share calls the expert or educator, and their email (standards
//! decision 0056): the name and email are on an open request only, whatever
//! closes it, a guardian's label stays, and an email is looked up.

use super::*;
use crate::grants::give::{EMAILS_AN_HOUR, NO_LOOKUP, TOO_MANY_EMAILS};
use crate::grants::rules::{NOT_AN_EXPERT, TRY_AGAIN, WRONG_EMAILS};
use crate::retention;

const RIVERA: &str = "Ms. Rivera";

/// Everyone `post` signs in, with the email the account service has.
fn accounts() -> Accounts {
    Accounts::with(&[
        (EXPERT, "ana@new.example"),
        (TEA, "tea@example.com"),
        (PAT, "pat@example.com"),
    ])
}

/// `sub` posts `action` while the account service is `lookup`.
fn post_as(db: &Sqlite, lookup: &Accounts, sub: &str, action: &GrantsAction) -> (u16, String) {
    post_after(db, lookup, sub, action, 0)
}

/// [`post_as`], `later` seconds on: the history keeps one row for the same
/// thing in the same second.
fn post_after(
    db: &Sqlite,
    lookup: &Accounts,
    sub: &str,
    action: &GrantsAction,
    later: u64,
) -> (u16, String) {
    let body = serde_json::to_string(action).unwrap();
    let answer = run(handle(
        &with_expert(),
        db,
        lookup,
        &consent(),
        Request {
            sub,
            email: Some("tea@example.com"),
            method: "POST",
            body: &body,
            now: NOW + later,
            random: &[7; 32],
        },
    ));
    (answer.status, answer.body)
}

fn done(answer: (u16, String)) -> GrantsPage {
    assert_eq!(answer.0, 200, "{}", answer.1);
    page(&answer.1)
}

/// Tea, an educator, makes a follow link as Ms. Rivera; its code.
fn asked(db: &Sqlite) -> String {
    let follow = GrantsAction::FollowLink {
        kind: Kind::Educator,
        scopes: vec![Scope::Progress],
        name: format!(" {RIVERA} "),
    };
    done(post_as(db, &accounts(), TEA, &follow))
        .code
        .unwrap()
        .code
}

/// Pat, Robin's guardian, and Tea; then Tea asks.
fn asked_pat(db: &Sqlite) -> (String, String) {
    let _ = access(db);
    let robin = learner(db, PAT, "Robin", 3);
    confirm(db, TEA, "educator");
    (robin, asked(db))
}

fn approve(robin: &str, code: &str, label: &str) -> GrantsAction {
    GrantsAction::AcceptFollow {
        code: code.into(),
        learner: robin.into(),
        label: label.into(),
        notice: notice(),
    }
}

/// Robin shared with Tea, who gave the name Ms. Rivera; the grant's ID.
fn live(db: &Sqlite, label: &str) -> String {
    let (robin, code) = asked_pat(db);
    let waits = done(post_as(
        db,
        &accounts(),
        PAT,
        &approve(&robin, &code, label),
    ));
    let grant = waits.given[0].id.clone();
    done(post_as(db, &accounts(), TEA, &confirm_form(&grant)));
    grant
}

fn requests(db: &Sqlite) -> String {
    db.dump("blue_eel_grant_requests")
}

#[test]
fn a_guardians_label_starts_from_the_name_and_can_be_changed() {
    let db = Sqlite::new();
    let grant = live(&db, "");
    let given = |db: &Sqlite| get(&access(&Sqlite::new()), db, PAT, NOW).given.remove(0);
    assert_eq!(given(&db).label.as_deref(), Some(RIVERA));
    // The email went with the request.
    assert_eq!(given(&db).email, "");
    assert!(!db.dump("blue_eel_access_grants").contains('@'));

    let set = |label: &str| GrantsAction::SetLabel {
        grant: grant.clone(),
        label: label.into(),
    };
    let after = done(post_as(&db, &accounts(), PAT, &set("Robin's teacher")));
    assert_eq!(after.given[0].label.as_deref(), Some("Robin's teacher"));
    // It can't be an email, and only a guardian says it.
    let (status, body) = post_as(&db, &accounts(), PAT, &set("tea@example.com"));
    assert_eq!(status, 400, "{body}");
    for sub in [TEA, SAM] {
        assert_eq!(post_as(&db, &accounts(), sub, &set("Me")).0, 404, "{sub}");
    }
    // Emptied, nothing names her, and an email about it says what she is.
    let after = done(post_as(&db, &accounts(), PAT, &set(" ")));
    assert_eq!(after.given[0].label, None);
    done(post_as(
        &db,
        &accounts(),
        TEA,
        &GrantsAction::Revoke { grant },
    ));
    let told = db.dump("blue_eel_mail_outbox");
    assert!(
        told.contains("an educator") && !told.contains('@'),
        "{told}"
    );
    assert!(
        told.contains("an educator") && !told.contains('@'),
        "{told}"
    );
}

#[test]
fn a_label_the_guardian_types_wins_over_the_name() {
    let db = Sqlite::new();
    live(&db, "Robin's teacher");
    let kept = db.dump("blue_eel_access_grants");
    assert!(kept.contains("Robin's teacher") && !kept.contains(RIVERA));
    // The email about it names the label.
    let told = db.dump("blue_eel_mail_outbox");
    assert!(
        told.contains("Robin's teacher") && !told.contains('@'),
        "{told}"
    );
}

/// PID-103: the row with the name and email is gone however it closes.
#[test]
fn a_closed_request_leaves_no_name_or_email() {
    // Approved, then confirmed: the wait goes too.
    let db = Sqlite::new();
    let (robin, code) = asked_pat(&db);
    assert!(requests(&db).contains(RIVERA) && requests(&db).contains("tea@example.com"));
    let waits = done(post_as(&db, &accounts(), PAT, &approve(&robin, &code, "")));
    assert_eq!(db.count("blue_eel_grant_requests"), 1, "the wait alone");
    let wait = waits.given[0].id.clone();
    done(post_as(&db, &accounts(), TEA, &confirm_form(&wait)));
    assert_eq!(db.count("blue_eel_grant_requests"), 0);

    // Declined by the guardian, or withdrawn by who asked, while it waits.
    for sub in [PAT, TEA] {
        let db = Sqlite::new();
        let (robin, code) = asked_pat(&db);
        let waits = done(post_as(&db, &accounts(), PAT, &approve(&robin, &code, "")));
        let stop = GrantsAction::Revoke {
            grant: waits.given[0].id.clone(),
        };
        done(post_as(&db, &accounts(), sub, &stop));
        assert_eq!(db.count("blue_eel_grant_requests"), 0, "{sub}");
        assert_eq!(db.count("blue_eel_access_grants"), 0, "{sub}");
        assert!(!db.dump("blue_eel_learner_history").contains(RIVERA));
    }

    // Out of time.
    let db = Sqlite::new();
    asked_pat(&db);
    run(retention::sweep(&db, &db, NOW + REQUEST_SECONDS - 1));
    assert_eq!(db.count("blue_eel_grant_requests"), 1);
    run(retention::sweep(&db, &db, NOW + REQUEST_SECONDS));
    assert_eq!(db.count("blue_eel_grant_requests"), 0);
}

#[test]
fn a_guardian_looks_up_a_current_email_and_nothing_keeps_it() {
    let db = Sqlite::new();
    let grant = live(&db, "");
    let show = GrantsAction::ShowEmail {
        grant: grant.clone(),
    };
    let accounts = Accounts::with(&[(TEA, "tea@new.example")]);
    let shown = done(post_as(&db, &accounts, PAT, &show)).signs_in_with;
    assert_eq!(
        shown,
        Some(wire::SignsInWith {
            grant,
            email: Some("tea@new.example".into())
        })
    );
    for table in ["blue_eel_access_grants", "blue_eel_learner_history"] {
        assert!(!db.dump(table).contains("tea@new.example"), "{table}");
    }
    assert!(db.events().contains(&event::EMAIL_SHOWN.to_owned()));
    // The educator and a stranger can't, and nobody is looked up for them.
    let nobody = Accounts::with(&[]);
    for sub in [TEA, SAM] {
        assert_eq!(post_as(&db, &nobody, sub, &show).0, 404, "{sub}");
    }
    assert!(nobody.asked.borrow().is_empty());
    let none = done(post_after(&db, &nobody, PAT, &show, 1)).signs_in_with;
    assert_eq!(none.unwrap().email, None);
    // Down: it says so, never the kept one.
    let (status, body) = post_as(&db, &Accounts::default(), PAT, &show);
    assert_eq!(status, 503);
    assert!(body.contains(NO_LOOKUP) && !body.contains("tea@"), "{body}");
    for n in 2..EMAILS_AN_HOUR as u64 {
        done(post_after(&db, &nobody, PAT, &show, n));
    }
    let (status, body) = post_after(&db, &nobody, PAT, &show, 60);
    assert_eq!(status, 429);
    assert!(body.contains(TOO_MANY_EMAILS), "{body}");
}

#[test]
fn an_expert_is_found_by_the_email_they_have_now() {
    let db = Sqlite::new();
    let _ = access(&db);
    let robin = learner(&db, PAT, "Robin", 3);
    let to = |email: &str| match share(&robin) {
        GrantsAction::Share {
            learner,
            scopes,
            notice,
            ..
        } => GrantsAction::Share {
            learner,
            email: email.into(),
            label: "Ana".into(),
            scopes,
            notice,
        },
        other => other,
    };
    // The old address, an account that is no expert's and no account at all
    // get one answer.
    for email in [ANA, "tea@example.com", "who@example.com"] {
        let (status, body) = post_as(&db, &accounts(), PAT, &to(email));
        assert_eq!(status, 404, "{email}");
        assert!(body.contains(NOT_AN_EXPERT), "{body}");
    }
    assert!(!db.dump("blue_eel_learner_history").contains('@'));
    let page = done(post_as(&db, &accounts(), PAT, &to(" Ana@New.example ")));
    assert_eq!(page.given[0].label.as_deref(), Some("Ana"));
    // While the account service can't say, she isn't found and it is no
    // wrong try.
    let (status, body) = post_as(&db, &Accounts::default(), PAT, &to("ana@new.example"));
    assert_eq!(status, 503);
    assert!(body.contains(TRY_AGAIN), "{body}");

    for _ in 3..WRONG_EMAILS {
        assert_eq!(post_as(&db, &accounts(), PAT, &to(ANA)).0, 404);
    }
    let asked = accounts();
    assert_eq!(post_as(&db, &asked, PAT, &to(ANA)).0, 429);
    assert!(asked.asked.borrow().is_empty());
}

/// Zero downtime (ZDD-001): a request from before labels has no name. Its
/// email stays on it, and never reaches the share or a notice.
#[test]
fn rows_from_before_labels_still_work() {
    let db = Sqlite::new();
    let _ = access(&db);
    let robin = learner(&db, PAT, "Robin", 3);
    confirm(&db, TEA, "educator");
    let wait = grant_id(&robin, TEA);
    db.batch(&format!(
        "INSERT INTO blue_eel_grant_requests (request_id, via, learner_id, grantee_sub, email, kind, scopes, asked_by, made_at, expires_at)
           VALUES ('{wait}', 'consent', '{robin}', '{TEA}', 'tea@example.com', 'educator', 'progress', '{PAT}', {NOW}, {});",
        NOW + DAY
    ));
    done(post_as(&db, &accounts(), TEA, &confirm_form(&wait)));
    let told = db.dump("blue_eel_mail_outbox");
    assert!(
        told.contains("an educator") && !told.contains('@'),
        "{told}"
    );
    let given = get(&access(&Sqlite::new()), &db, PAT, NOW).given;
    assert_eq!(
        (given[0].label.as_deref(), given[0].email.as_str()),
        (None, "")
    );
}
