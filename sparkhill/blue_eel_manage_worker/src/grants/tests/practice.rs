//! A shared learner's practice, sent during the guardian's learner session
//! and kept for the live grants that carry it (`super::super::practice`).

use base64::Engine as _;

use super::*;
use crate::progress::{Practice, Tracing};
use crate::sessions::wire::{Kept, LiveSession};

/// A finished tracing of `expression`, as Blue Eel sends it.
fn tracing(expression: &str, passed: bool) -> Tracing {
    #[derive(serde::Deserialize)]
    struct Wire {
        tracing: Tracing,
    }
    let mut tracing =
        serde_json::from_str::<Wire>(include_str!("../../../tests/progress-wire.json"))
            .unwrap()
            .tracing;
    tracing.expression = expression.into();
    tracing.passed = passed;
    tracing
}

/// A finished tracing of `expression` with its drawing left out.
fn undrawn(expression: &str) -> Tracing {
    Tracing {
        recording: None,
        ..tracing(expression, true)
    }
}

fn session_post(db: &Sqlite, sub: &str, body: &str, now: u64, sharing: bool) -> (u16, String) {
    let answer = run(sessions::handle(
        db,
        sessions::Request {
            sub,
            verified: true,
            sharing,
            teaching: false,
            method: "POST",
            body,
            now,
        },
    ));
    (answer.status, answer.body)
}

/// `sub` starts an hour's session with `learner` at `now`: whether Blue
/// Eel is to send practice.
fn start(db: &Sqlite, sub: &str, learner: &str, now: u64) -> bool {
    started(db, sub, learner, now).shares
}

fn started(db: &Sqlite, sub: &str, learner: &str, now: u64) -> LiveSession {
    let body = format!(r#"{{"action":"start","learner":"{learner}","minutes":60}}"#);
    let (status, body) = session_post(db, sub, &body, now, true);
    assert_eq!(status, 200, "{body}");
    serde_json::from_str(&body).unwrap()
}

fn send_with(
    db: &Sqlite,
    sub: &str,
    learner: &str,
    tracing: &Tracing,
    now: u64,
    sharing: bool,
) -> (u16, String) {
    let body = serde_json::json!({ "action": "practice", "learner": learner, "tracing": tracing });
    session_post(db, sub, &body.to_string(), now, sharing)
}

/// Whether `sub`'s running session with `learner` asks Blue Eel to send
/// practice at `now`.
fn shares(db: &Sqlite, learner: &str, now: u64) -> bool {
    checked(db, learner, now).shares
}

fn checked(db: &Sqlite, learner: &str, now: u64) -> LiveSession {
    let body = format!(r#"{{"action":"check","learner":"{learner}"}}"#);
    let (status, body) = session_post(db, PAT, &body, now, true);
    assert_eq!(status, 200, "{body}");
    serde_json::from_str(&body).unwrap()
}

/// Sends a tracing; how many grants kept it.
fn send(db: &Sqlite, learner: &str, tracing: &Tracing, now: u64) -> usize {
    let (status, body) = send_with(db, PAT, learner, tracing, now, true);
    assert_eq!(status, 200, "{body}");
    serde_json::from_str::<Kept>(&body).unwrap().kept
}

/// What Ana sees when she opens `grant` at `now`.
fn opened(access: &Access<MemoryStore>, db: &Sqlite, grant: &str, now: u64) -> Practice {
    let (status, body) = post_at(access, db, EXPERT, &open(grant), now);
    assert_eq!(status, 200, "{body}");
    page(&body).practice.unwrap()
}

#[test]
fn practice_is_kept_only_once_a_grant_is_live_and_the_grantee_sees_it_on_open() {
    let db = Sqlite::new();
    let access = access(&db);
    let robin = learner(&db, PAT, "Robin", 3);
    // No grant yet: Blue Eel isn't asked to send, and nothing is kept.
    assert!(!start(&db, PAT, &robin, NOW));
    assert_eq!(send(&db, &robin, &tracing("a", true), NOW), 0);
    let (status, body) = post(&access, &db, PAT, &share(&robin));
    assert_eq!(status, 200, "{body}");
    let grant = page(&body).given[0].id.clone();
    // Approved but waiting for its form: still nothing.
    assert!(!shares(&db, &robin, NOW));
    assert_eq!(send(&db, &robin, &tracing("a", true), NOW), 0);
    assert_eq!(post(&access, &db, EXPERT, &confirm_form(&grant)).0, 200);
    assert_eq!(db.count("blue_eel_grant_letters"), 0);
    // Live: kept from now on.
    assert!(shares(&db, &robin, NOW + 1));
    for (i, passed) in [true, false, true, true, false].into_iter().enumerate() {
        let now = NOW + 10 + i as u64;
        assert_eq!(send(&db, &robin, &tracing("a", passed), now), 1);
    }
    assert_eq!(send(&db, &robin, &tracing("cat", true), NOW + 20), 1);
    let practice = opened(&access, &db, &grant, NOW + 30);
    assert_eq!(practice.letters.len(), 2);
    assert_eq!(practice.letters[0].expression, "cat", "newest first");
    let a = &practice.letters[1];
    assert_eq!((a.tries, a.passes, a.last_at), (5, 3, NOW + 14));
    // The newest 3 drawings of each.
    let drawn: Vec<(&str, u64)> = practice
        .drawings
        .iter()
        .map(|d| (d.expression.as_str(), d.at))
        .collect();
    assert_eq!(
        drawn,
        vec![
            ("cat", NOW + 20),
            ("a", NOW + 14),
            ("a", NOW + 13),
            ("a", NOW + 12)
        ]
    );
    // The learner's name is in none of it.
    assert!(!db.dump("blue_eel_grant_letters").contains("Robin"));
    assert!(!db.dump("blue_eel_grant_drawings").contains("Robin"));
}

#[test]
fn a_grant_keeps_only_what_it_carries() {
    let db = Sqlite::new();
    let access = access(&db);
    let robin = learner(&db, PAT, "Robin", 3);
    let progress_only = GrantsAction::Share {
        label: String::new(),
        learner: robin.clone(),
        email: ANA.into(),
        scopes: vec![Scope::Progress],
        notice: notice(),
    };
    let (_, body) = post(&access, &db, PAT, &progress_only);
    let grant = page(&body).given[0].id.clone();
    assert_eq!(post(&access, &db, EXPERT, &confirm_form(&grant)).0, 200);
    // Start and Check both ask for the tracing without its drawing.
    let start = started(&db, PAT, &robin, NOW);
    assert_eq!((start.shares, start.drawings), (true, false));
    let check = checked(&db, &robin, NOW + 1);
    assert_eq!((check.shares, check.drawings), (true, false));
    assert_eq!(send(&db, &robin, &undrawn("b"), NOW + 1), 1);
    // A page from before then still sends it whole.
    assert_eq!(send(&db, &robin, &tracing("b", true), NOW + 2), 1);
    assert_eq!(db.count("blue_eel_grant_letters"), 1);
    assert_eq!(db.count("blue_eel_grant_drawings"), 0, "no drawing kept");
    let practice = opened(&access, &db, &grant, NOW + 3);
    assert_eq!(practice.letters.len(), 1);
    assert_eq!(practice.letters[0].tries, 2);
    assert_eq!(practice.drawings, Vec::new());
}

#[test]
fn a_grant_with_drawings_asks_for_them_until_it_is_stopped() {
    let db = Sqlite::new();
    let access = access(&db);
    let (robin, grant) = shared(&access, &db);
    assert!(started(&db, PAT, &robin, NOW).drawings);
    assert!(checked(&db, &robin, NOW + 1).drawings);
    // Sent without its drawing, a tracing still counts.
    assert_eq!(send(&db, &robin, &undrawn("a"), NOW + 1), 1);
    assert_eq!(db.count("blue_eel_grant_letters"), 1);
    assert_eq!(db.count("blue_eel_grant_drawings"), 0);
    // A grant of drawings alone has nothing to keep of it.
    db.batch("UPDATE blue_eel_access_grants SET scopes = 'drawings';");
    assert_eq!(send(&db, &robin, &undrawn("b"), NOW + 2), 0);
    assert_eq!(db.count("blue_eel_grant_letters"), 1);
    let revoke = GrantsAction::Revoke { grant };
    assert_eq!(post_at(&access, &db, PAT, &revoke, NOW + 3).0, 200);
    let check = checked(&db, &robin, NOW + 4);
    assert_eq!((check.shares, check.drawings), (false, false));
}

#[test]
fn practice_needs_the_guardians_running_session_and_sharing_on() {
    let db = Sqlite::new();
    let access = access(&db);
    let (robin, _) = shared(&access, &db);
    // No session: refused, as every learner call is.
    let (status, _) = send_with(&db, PAT, &robin, &tracing("a", true), NOW, true);
    assert_eq!(status, 403);
    // Someone who isn't a guardian.
    let (status, _) = send_with(&db, SAM, &robin, &tracing("a", true), NOW, true);
    assert_eq!(status, 403);
    // A guardian, but not Robin's: as if Robin didn't exist.
    learner(&db, SAM, "Kit", 4);
    let (status, _) = send_with(&db, SAM, &robin, &tracing("a", true), NOW, true);
    assert_eq!(status, 404);
    assert!(start(&db, PAT, &robin, NOW));
    // A tracing Blue Eel doesn't make.
    let (status, _) = send_with(&db, PAT, &robin, &tracing("my name", true), NOW, true);
    assert_eq!(status, 400);
    // LEARNER_SHARING off: nothing kept, and Blue Eel isn't asked to send.
    let (status, body) = send_with(&db, PAT, &robin, &tracing("a", true), NOW, false);
    assert_eq!(status, 200, "{body}");
    assert_eq!(serde_json::from_str::<Kept>(&body).unwrap().kept, 0);
    assert_eq!(db.count("blue_eel_grant_letters"), 0);
    let check = format!(r#"{{"action":"check","learner":"{robin}"}}"#);
    let (_, body) = session_post(&db, PAT, &check, NOW, false);
    assert!(!serde_json::from_str::<LiveSession>(&body).unwrap().shares);
    let (_, body) = session_post(&db, PAT, &check, NOW, true);
    assert!(serde_json::from_str::<LiveSession>(&body).unwrap().shares);
}

#[test]
fn a_grant_approved_under_an_older_notice_keeps_nothing_until_renewed() {
    let db = Sqlite::new();
    let access = access(&db);
    let (robin, grant) = shared(&access, &db);
    db.batch("UPDATE blue_eel_access_grants SET notice = 6;");
    assert!(!start(&db, PAT, &robin, NOW));
    assert_eq!(send(&db, &robin, &tracing("a", true), NOW + 1), 0);
    assert_eq!(db.count("blue_eel_grant_letters"), 0);
    let renew = GrantsAction::Renew {
        grant: grant.clone(),
        notice: notice(),
    };
    assert_eq!(post_at(&access, &db, PAT, &renew, NOW + 2).0, 200);
    assert_eq!(send(&db, &robin, &tracing("a", true), NOW + 3), 1);
}

#[test]
fn a_grant_going_live_again_starts_empty() {
    let db = Sqlite::new();
    let access = access(&db);
    let (robin, grant) = shared(&access, &db);
    assert!(start(&db, PAT, &robin, NOW));
    assert_eq!(send(&db, &robin, &tracing("a", true), NOW + 1), 1);
    // 91 days on the grant has ended; its rows wait for deletion and
    // nobody sees them.
    let later = NOW + 91 * DAY;
    assert_eq!(post_at(&access, &db, EXPERT, &open(&grant), later).0, 404);
    assert!(!start(&db, PAT, &robin, later));
    assert_eq!(send(&db, &robin, &tracing("b", true), later + 1), 0);
    // Shared again with Ana: the same grant ID, and none of the old practice.
    let (status, body) = post_at(&access, &db, PAT, &share(&robin), later + 2);
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        post_at(&access, &db, EXPERT, &confirm_form(&grant), later + 3).0,
        200
    );
    assert_eq!(db.count("blue_eel_grant_letters"), 0);
    assert_eq!(db.count("blue_eel_grant_drawings"), 0);
    assert_eq!(opened(&access, &db, &grant, later + 4), Practice::default());
}

/// A fresh database and access list, with Robin shared with Ana and one
/// tracing kept.
fn practiced() -> (Sqlite, Access<MemoryStore>, String, String) {
    let db = Sqlite::new();
    let access = access(&db);
    let (robin, grant) = shared(&access, &db);
    assert!(start(&db, PAT, &robin, NOW));
    assert_eq!(send(&db, &robin, &tracing("a", true), NOW + 1), 1);
    (db, access, robin, grant)
}

fn nothing_kept(db: &Sqlite) {
    assert_eq!(db.count("blue_eel_grant_letters"), 0);
    assert_eq!(db.count("blue_eel_grant_drawings"), 0);
}

#[test]
fn practice_goes_with_its_grant() {
    // Stopped by the guardian.
    let (db, access, _, grant) = practiced();
    let revoke = GrantsAction::Revoke { grant };
    assert_eq!(post_at(&access, &db, PAT, &revoke, NOW + 2).0, 200);
    nothing_kept(&db);

    // The learner deleted.
    let (db, _, robin, _) = practiced();
    let delete = format!(r#"{{"action":"delete_learner","learner":"{robin}"}}"#);
    assert_eq!(guardian_post(&db, PAT, &delete, 1).0, 200);
    nothing_kept(&db);

    // The admin removing the expert.
    let (db, _, _, _) = practiced();
    let remove = format!(r#"{{"action":"remove","sub":"{EXPERT}"}}"#);
    run(crate::asks::after_admin(Some(&db), &remove, NOW + 2));
    nothing_kept(&db);

    // The expert deleting their account.
    let (db, _, _, _) = practiced();
    confirm(&db, EXPERT, "educator");
    assert_eq!(
        guardian_post(&db, EXPERT, r#"{"action":"delete_account"}"#, 6).0,
        200
    );
    nothing_kept(&db);
}

#[test]
fn the_guardian_sees_and_exports_what_each_grant_kept() {
    let db = Sqlite::new();
    let access = access(&db);
    let (robin, grant) = shared(&access, &db);
    assert!(start(&db, PAT, &robin, NOW));
    send(&db, &robin, &tracing("a", true), NOW + 1);
    let data = data(&db, PAT, &robin);
    assert_eq!(data.practice.len(), 1);
    assert_eq!(data.practice[0].grant, grant);
    assert_eq!(data.practice[0].letters[0].tries, 1);
    assert_eq!(data.practice[0].drawings.len(), 1);
    // The export holds the drawing as an SVG file too.
    let body = format!(r#"{{"action":"export","learner":"{robin}"}}"#);
    let (status, body) = guardian_post(&db, PAT, &body, 1);
    assert_eq!(status, 200, "{body}");
    let file: crate::guardians::wire::ExportFile = serde_json::from_str(&body).unwrap();

    let zip = base64::engine::general_purpose::STANDARD
        .decode(file.zip_base64)
        .unwrap();
    let zip = String::from_utf8_lossy(&zip);
    let name = format!("learners/robin-drawings/{}-a-1.svg", &grant[..8]);
    assert!(zip.contains(&name), "{name}");
    assert!(zip.contains("<polyline points="));
}

/// `restore/replay-deletes.sql` takes back practice a restore brought back.
#[test]
fn a_restore_replays_the_deletes_of_practice() {
    let db = Sqlite::new();
    let access = access(&db);
    let (robin, grant) = shared(&access, &db);
    assert!(start(&db, PAT, &robin, NOW));
    send(&db, &robin, &tracing("a", true), NOW + 1);
    assert_eq!(db.count("blue_eel_grant_letters"), 1);
    let revoke = GrantsAction::Revoke {
        grant: grant.clone(),
    };
    assert_eq!(post_at(&access, &db, PAT, &revoke, NOW + 2).0, 200);
    // The restore brings the practice back.
    db.batch(&format!(
        "INSERT INTO blue_eel_grant_letters VALUES ('{grant}', '{robin}', '{EXPERT}', '{PAT}', 'a', 'letter', 1, 1, {});
         INSERT INTO blue_eel_grant_drawings VALUES ('d1', '{grant}', '{robin}', '{EXPERT}', '{PAT}', 'a', {}, 1, 'Tracing', 'v2', '{{}}');",
        NOW + 1,
        NOW + 1
    ));
    db.batch(include_str!("../../../restore/replay-deletes.sql"));
    assert_eq!(db.count("blue_eel_grant_letters"), 0);
    assert_eq!(db.count("blue_eel_grant_drawings"), 0);
}
