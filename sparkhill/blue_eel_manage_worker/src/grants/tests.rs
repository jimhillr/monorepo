//! Grants on `SQLite` (the engine D1 runs), through the same `product_db`
//! statements the Worker sends, with the expert list on the memory store.

use auth_sdk_authz::access::{Access, MemoryStore};

use super::rules::THEY_AGREE_FIRST;
use super::wire::{GrantsAction, GrantsPage, Held, Kind, REQUEST_SECONDS, Scope, Waiting};
use super::*;
use crate::access::tests::{NOW, run, with_expert};
use crate::feedback::tests::{Counted, Sqlite};
use crate::guardians::consent::{Consent, Notice};
use crate::guardians::wire::{DataPage, GuardianPage, Invitation, InvitationKind};
use crate::guardians::{self, join};
use crate::lookup::tests::Accounts;
use crate::sessions;

const PAT: &str = "auth0|pat";
const SAM: &str = "auth0|sam";
const EXPERT: &str = "auth0|expert";
const ANA: &str = "ana@example.com";
const TEA: &str = "auth0|tea";
const ADMIN: &str = "auth0|owner";
const DAY: u64 = 86_400;

/// `consent.toml` as committed: a signed form opens sharing (level 2)
/// while the lawyer review is pending (Jim, 2026-12-21).
fn consent() -> Consent {
    Consent::committed().unwrap()
}

/// A signed form as an expert uploads it: a small PDF, in base64.
fn form() -> String {
    use base64::Engine as _;
    base64::engine::general_purpose::STANDARD.encode(b"%PDF-1.7 signed by Pat on 2026-12-12")
}

fn confirm_form(grant: &str) -> GrantsAction {
    GrantsAction::ConfirmConsent {
        grant: grant.into(),
        form: form(),
    }
}

fn notice() -> u32 {
    Notice::committed().unwrap().version
}

/// Blue Eel's access with Ana appointed and past the agreement.
fn access(db: &Sqlite) -> Access<MemoryStore> {
    let access = with_expert();
    db.batch(&format!(
        "INSERT INTO blue_eel_expert_asks (sub, agreed_at, agreement) VALUES ('{EXPERT}', {NOW}, {});",
        crate::agreements::tests::expert()
    ));
    access
}

fn guardian_post(db: &Sqlite, sub: &str, body: &str, seed: u8) -> (u16, String) {
    let random = [seed; 32];
    let answer = run(guardians::handle(
        db,
        db,
        &consent(),
        guardians::Request {
            sub,
            verified: true,
            method: "POST",
            body,
            now: NOW,
            country: Some("US"),
            random: &random,
        },
    ));
    (answer.status, answer.body)
}

fn confirm(db: &Sqlite, sub: &str, role: &str) {
    let body = format!(
        r#"{{"action":"confirm_adult","role":"{role}","birth_year":1980,"notice":{}}}"#,
        notice()
    );
    assert_eq!(guardian_post(db, sub, &body, 1).0, 200);
}

/// `sub` as a guardian with a learner named `name`, at consent level 0
/// until a signed form is confirmed.
fn learner(db: &Sqlite, sub: &str, name: &str, seed: u8) -> String {
    if !db.dump("blue_eel_adults").contains(sub) {
        confirm(db, sub, "guardian");
    }
    let body = format!(r#"{{"action":"add_learner","nickname":"{name}","avatar":"otter"}}"#);
    let (status, body) = guardian_post(db, sub, &body, seed);
    assert_eq!(status, 200, "{body}");
    let page: GuardianPage = serde_json::from_str(&body).unwrap();
    page.learners
        .iter()
        .find(|l| l.nickname == name)
        .unwrap()
        .id
        .clone()
}

fn post_at(
    access: &Access<MemoryStore>,
    db: &Sqlite,
    sub: &str,
    action: &GrantsAction,
    now: u64,
) -> (u16, String) {
    let body = serde_json::to_string(action).unwrap();
    let random = [7; 32];
    let answer = run(handle(
        access,
        db,
        &Accounts::default(),
        &consent(),
        Request {
            sub,
            email: Some(if sub == EXPERT {
                ANA
            } else {
                "someone@example.com"
            }),
            method: "POST",
            body: &body,
            now,
            random: &random,
        },
    ));
    (answer.status, answer.body)
}

fn post(
    access: &Access<MemoryStore>,
    db: &Sqlite,
    sub: &str,
    action: &GrantsAction,
) -> (u16, String) {
    post_at(access, db, sub, action, NOW)
}

fn page(body: &str) -> GrantsPage {
    serde_json::from_str(body).unwrap()
}

fn get(access: &Access<MemoryStore>, db: &Sqlite, sub: &str, now: u64) -> GrantsPage {
    let random = [7; 32];
    let answer = run(handle(
        access,
        db,
        &Accounts::default(),
        &consent(),
        Request {
            sub,
            email: Some(ANA),
            method: "GET",
            body: "",
            now,
            random: &random,
        },
    ));
    assert_eq!(answer.status, 200, "{}", answer.body);
    page(&answer.body)
}

fn share(learner: &str) -> GrantsAction {
    GrantsAction::Share {
        learner: learner.into(),
        email: ANA.into(),
        label: String::new(),
        scopes: vec![Scope::Drawings, Scope::Progress],
        notice: notice(),
    }
}

fn open(grant: &str) -> GrantsAction {
    GrantsAction::Open {
        grant: grant.into(),
    }
}

fn data(db: &Sqlite, sub: &str, learner: &str) -> DataPage {
    let body = format!(r#"{{"action":"data","learner":"{learner}"}}"#);
    let (status, body) = guardian_post(db, sub, &body, 1);
    assert_eq!(status, 200, "{body}");
    serde_json::from_str(&body).unwrap()
}

/// Pat shares Robin with Ana, and Ana uploads the form Pat signed; the
/// grant's ID.
fn shared(access: &Access<MemoryStore>, db: &Sqlite) -> (String, String) {
    let robin = learner(db, PAT, "Robin", 3);
    let (status, body) = post(access, db, PAT, &share(&robin));
    assert_eq!(status, 200, "{body}");
    let given = page(&body).given;
    assert_eq!(given.len(), 1);
    assert!(given[0].waiting_for_form, "nothing shared before the form");
    let grant = given[0].id.clone();
    let (status, body) = post(access, db, EXPERT, &confirm_form(&grant));
    assert_eq!(status, 200, "{body}");
    (robin, grant)
}

fn consent_level(db: &Sqlite, learner: &str) -> i64 {
    db.query_i64(&format!(
        "SELECT consent_level FROM blue_eel_learners WHERE learner_id = '{learner}'"
    ))
}

#[test]
fn the_committed_migration_is_the_tables() {
    assert_eq!(
        include_str!("../../migrations/0009_blue_eel_grants.sql"),
        tables::migration()
            .unwrap()
            .replace("  label TEXT,\n", "")
            .replace("  name TEXT,\n", ""),
        "regenerate migrations/0009_blue_eel_grants.sql from grants::tables::migration()"
    );
    assert_eq!(
        include_str!("../../migrations/0013_blue_eel_grant_practice.sql"),
        tables::practice_migration().unwrap(),
        "regenerate migrations/0013_blue_eel_grant_practice.sql from grants::tables::practice_migration()"
    );
    let db = Sqlite::new();
    for table in tables::ALL {
        let named: Vec<&str> = table.columns.iter().map(|c| c.name).collect();
        assert_eq!(db.columns(table.name), named, "{}", table.name);
    }
}

/// What `EXPERT` holds with `each` live grants and as many waiting for
/// their signed form, and how many queries the page took.
fn held_with(each: usize) -> (Vec<Held>, usize) {
    let db = Sqlite::new();
    db.batch(&format!(
        "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < {each} * 2)
         INSERT INTO blue_eel_learners (learner_id, nickname, avatar, consent_level, created_by, created_at, paused)
         SELECT 'l' || i, 'Robin ' || i, 'otter', 2, '{PAT}', {NOW}, 0 FROM n;
         WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < {each})
         INSERT INTO blue_eel_access_grants (grant_id, learner_id, grantee_sub, email, kind, scopes, approved_by, approved_at, expires_at, notice)
         SELECT 'live' || i, 'l' || i, '{EXPERT}', '{ANA}', 'expert', 'progress', '{PAT}', {NOW} - i, {NOW} + {DAY}, 10 FROM n;
         WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < {each})
         INSERT INTO blue_eel_grant_requests (request_id, via, learner_id, grantee_sub, email, kind, scopes, asked_by, made_at, expires_at)
         SELECT 'wait' || i, '{}', 'l' || ({each} + i), '{EXPERT}', '{ANA}', 'expert', 'progress', '{PAT}', {NOW} + i, {NOW} + {DAY} FROM n;",
        forms::VIA
    ));
    let db = Counted::new(&db);
    let page = run(super::page(&db, EXPERT, NOW, Once::default())).unwrap();
    (page.held, db.reads.get())
}

#[test]
fn an_expert_with_the_most_shares_reads_them_in_a_few_queries() {
    let (held, reads) = held_with(200);
    assert!(reads <= 10, "{reads} queries");
    assert_eq!(held.len(), 400);
    // Waits first, oldest first, then the live ones, newest first, each
    // with its own learner.
    for (n, h) in held.iter().enumerate() {
        let i = n % 200 + 1;
        let (id, learner) = if n < 200 {
            (format!("wait{i}"), 200 + i)
        } else {
            (format!("live{i}"), i)
        };
        assert_eq!(h.id, id);
        assert_eq!(h.nickname, format!("Robin {learner}"));
        assert_eq!(h.waiting_for_form, n < 200);
    }
    assert_eq!(held_with(1).1, held_with(20).1, "never a query a share");
}

#[test]
fn a_guardian_shares_with_an_expert_who_opens_the_learner_into_the_history() {
    let db = Sqlite::new();
    let access = access(&db);
    let (robin, grant) = shared(&access, &db);
    assert_eq!(grant, grant_id(&robin, EXPERT));
    // Ana holds it for 90 days, with the scopes sorted.
    let held = get(&access, &db, EXPERT, NOW).held;
    assert_eq!(held.len(), 1);
    assert_eq!(held[0].nickname, "Robin");
    assert_eq!(held[0].kind, Kind::Expert);
    assert_eq!(held[0].scopes, [Scope::Progress, Scope::Drawings]);
    assert_eq!(held[0].expires_at, NOW + 90 * DAY);
    let (status, body) = post(&access, &db, EXPERT, &open(&grant));
    assert_eq!(status, 200, "{body}");
    assert_eq!(page(&body).opened.unwrap().nickname, "Robin");
    // The Data page lists the grant and names Ana by her part.
    let data = data(&db, PAT, &robin);
    assert_eq!(data.grants.len(), 1);
    assert_eq!(data.grants[0].email, ANA);
    assert_eq!(data.grants[0].scopes, ["progress", "drawings"]);
    let events: Vec<(&str, &str)> = data
        .history
        .iter()
        .map(|e| (e.event.as_str(), e.who.as_str()))
        .collect();
    assert!(events.contains(&(event::APPROVED, "you")), "{events:?}");
    assert!(
        events.contains(&(event::OPENED, "an expert or educator")),
        "{events:?}"
    );
    // Ana confirmed the signed form: kept, listed, level 2.
    assert!(
        events.contains(&(event::FORM_CONFIRMED, "an expert or educator")),
        "{events:?}"
    );
    assert_eq!(data.consent_forms.len(), 1);
    assert_eq!(data.consent_forms[0].grant, grant);
    assert_eq!(data.consent_forms[0].method, "signed-form");
    assert_eq!(data.consent_forms[0].content_type, "application/pdf");
    assert_eq!(consent_level(&db, &robin), 2);
    assert_eq!(data.consent_forms[0].wording, forms::wording());
    assert!(db.dump("blue_eel_consent_forms").contains(&form()));
    // Nobody else opens it, and an unknown grant looks the same.
    for (who, id) in [(PAT, grant.as_str()), (EXPERT, "no-such-grant")] {
        let (status, body) = post(&access, &db, who, &open(id));
        assert_eq!(status, 404, "{body}");
    }
}

/// The plain-forms migration (0021), run again on a database as 0010 left it.
fn with_sealed_columns() -> Sqlite {
    let db = Sqlite::new();
    db.batch("DROP TABLE blue_eel_consent_forms;");
    db.batch(include_str!(
        "../../migrations/0010_blue_eel_consent_forms.sql"
    ));
    db
}

#[test]
fn the_plain_forms_migration_keeps_other_columns_and_stops_on_a_sealed_form() {
    const PLAIN: &str = include_str!("../../migrations/0021_blue_eel_consent_forms_plain.sql");
    // A column another migration added (the personas' `sample`) stays.
    let db = with_sealed_columns();
    db.batch("ALTER TABLE blue_eel_consent_forms ADD COLUMN sample INTEGER NOT NULL DEFAULT 0;");
    db.batch(PLAIN);
    let columns = db.columns("blue_eel_consent_forms");
    assert!(columns.contains(&"sample".to_owned()), "{columns:?}");
    assert!(columns.contains(&"form".to_owned()), "{columns:?}");
    assert!(!columns.iter().any(|c| c.starts_with("sealed")));
    // A sealed form still kept is never dropped.
    let db = with_sealed_columns();
    db.batch(
        "INSERT INTO blue_eel_consent_forms VALUES ('g1', 'l1', 'auth0|ed', 'auth0|pat',
           'signed-form', 1, 'application/pdf', 10, 'aa', 'k', 'f');",
    );
    assert!(db.try_batch(PLAIN).is_err());
    assert!(
        db.columns("blue_eel_consent_forms")
            .contains(&"sealed_form".to_owned())
    );
}

#[test]
fn a_signed_forms_record_outlives_the_form_in_the_history() {
    let db = Sqlite::new();
    let access = access(&db);
    let (robin, grant) = shared(&access, &db);
    let record_for = |sub: &str| {
        let data = data(&db, sub, &robin);
        let event = data
            .history
            .iter()
            .find(|e| e.event == event::FORM_CONFIRMED);
        forms::Record::read(&event.unwrap().detail).unwrap()
    };
    let kept = &data(&db, PAT, &robin).consent_forms[0];
    let record = record_for(PAT);
    assert_eq!(record.form_id, grant);
    assert_eq!(record.sha256, kept.sha256);
    assert_eq!(record.wording, kept.wording);
    assert_eq!(record.content_type, kept.content_type);
    assert_eq!(u64::try_from(record.bytes).unwrap(), kept.bytes);
    // The page names the guardian by their part; the kept row has their ID.
    assert_eq!(record.guardian, "you");
    let by_id = "SELECT COUNT(*) FROM blue_eel_learner_history WHERE event = 'grant_form_confirmed'
         AND json_extract(detail, '$.guardian') = 'auth0|pat'";
    assert_eq!(db.query_i64(by_id), 1);
    // Stopping the share deletes the form, and the record stays.
    let stop = GrantsAction::Revoke { grant };
    assert_eq!(post(&access, &db, PAT, &stop).0, 200);
    assert_eq!(db.count("blue_eel_consent_forms"), 0);
    assert_eq!(record_for(PAT), record);
}

#[test]
fn nothing_is_shared_without_consent_or_the_current_notice() {
    let db = Sqlite::new();
    let access = access(&db);
    let robin = learner(&db, PAT, "Robin", 3);
    // With level 2 closed (no signed form while the review is pending),
    // nothing is approved.
    let mut closed = Consent::committed().unwrap();
    closed.level[2].open_while_review_pending = false;
    let body = serde_json::to_string(&share(&robin)).unwrap();
    let random = [7; 32];
    let refused = run(handle(
        &access,
        &db,
        &Accounts::default(),
        &closed,
        Request {
            sub: PAT,
            email: Some("pat@example.com"),
            method: "POST",
            body: &body,
            now: NOW,
            random: &random,
        },
    ));
    assert_eq!(refused.status, 403, "{}", refused.body);
    assert!(refused.body.contains(NO_CONSENT));
    let stale = GrantsAction::Share {
        learner: robin.clone(),
        email: ANA.into(),
        label: String::new(),
        scopes: vec![Scope::Progress],
        notice: notice() - 1,
    };
    assert_eq!(post(&access, &db, PAT, &stale).0, 409);
    // Approved, it only waits: Ana can't open Robin and Robin stays at
    // level 0 until Ana uploads the signed form.
    let (_, body) = post(&access, &db, PAT, &share(&robin));
    let grant = page(&body).given[0].id.clone();
    assert_eq!(db.count("blue_eel_access_grants"), 0);
    assert_eq!(post(&access, &db, EXPERT, &open(&grant)).0, 404);
    let held = get(&access, &db, EXPERT, NOW).held;
    assert!(held[0].waiting_for_form && held[0].nickname == "Robin");
    assert_eq!(held[0].expires_at, NOW + REQUEST_SECONDS);
    assert_eq!(consent_level(&db, &robin), 0);
    // A renewal needs a live grant with its form.
    let renew = GrantsAction::Renew {
        grant: grant.clone(),
        notice: notice(),
    };
    assert_eq!(post(&access, &db, PAT, &renew).0, 404);
}

#[test]
fn only_the_grantee_confirms_with_a_pdf_jpeg_or_png_of_1_mb_or_less() {
    use base64::Engine as _;
    let b64 = |bytes: &[u8]| base64::engine::general_purpose::STANDARD.encode(bytes);
    let db = Sqlite::new();
    let access = access(&db);
    let robin = learner(&db, PAT, "Robin", 3);
    let (_, body) = post(&access, &db, PAT, &share(&robin));
    let grant = page(&body).given[0].id.clone();
    // Pat can't confirm their own form; nor can a stranger.
    confirm(&db, SAM, "guardian");
    for who in [PAT, SAM] {
        let (status, body) = post(&access, &db, who, &confirm_form(&grant));
        assert_eq!(status, 404, "{body}");
    }
    let with = |form: String| GrantsAction::ConfirmConsent {
        grant: grant.clone(),
        form,
    };
    let (status, body) = post(&access, &db, EXPERT, &with(b64(b"just words")));
    assert_eq!((status, body.contains(forms::NOT_A_FORM)), (400, true));
    assert_eq!(
        post(&access, &db, EXPERT, &with("not base64!".into())).0,
        400
    );
    let mut big = b"%PDF-".to_vec();
    big.resize(super::wire::MAX_FORM_BYTES + 1, b' ');
    assert_eq!(post(&access, &db, EXPERT, &with(b64(&big))).0, 413);
    assert_eq!(db.count("blue_eel_consent_forms"), 0);
    // A JPEG or a PNG photo of the signed form will do.
    let (status, body) = post(&access, &db, EXPERT, &with(b64(b"\xFF\xD8\xFF\xE0photo")));
    assert_eq!(status, 200, "{body}");
    assert!(!page(&body).held[0].waiting_for_form);
    assert_eq!(
        forms::content_type(b"\x89PNG\r\n\x1a\nscan"),
        Some("image/png")
    );
    // Confirmed once: the wait is gone.
    assert_eq!(post(&access, &db, EXPERT, &confirm_form(&grant)).0, 404);
    // A wait nobody confirms ends after 14 days.
    let kit = learner(&db, PAT, "Kit", 9);
    let (_, body) = post(&access, &db, PAT, &share(&kit));
    let kit_grant = page(&body).given[0].id.clone();
    let late = post_at(
        &access,
        &db,
        EXPERT,
        &confirm_form(&kit_grant),
        NOW + REQUEST_SECONDS,
    );
    assert_eq!(late.0, 404, "{}", late.1);
}

#[test]
fn only_an_appointed_expert_past_the_agreement_receives_and_never_the_admin() {
    let db = Sqlite::new();
    let access = with_expert();
    let robin = learner(&db, PAT, "Robin", 3);
    // Ana hasn't accepted the agreement yet, or only an older one: Pat is
    // told what Ana has to do.
    let share_waits = || {
        let (status, body) = post(&access, &db, PAT, &share(&robin));
        assert_eq!(status, 409, "{body}");
        assert!(body.contains(THEY_AGREE_FIRST), "{body}");
    };
    share_waits();
    db.batch(&format!(
        "INSERT INTO blue_eel_expert_asks (sub, agreed_at) VALUES ('{EXPERT}', {NOW});"
    ));
    share_waits();
    for email in ["stranger@example.com", "owner@example.com", "not an email"] {
        let action = GrantsAction::Share {
            learner: robin.clone(),
            email: email.into(),
            label: String::new(),
            scopes: vec![Scope::Progress],
            notice: notice(),
        };
        assert!(post(&access, &db, PAT, &action).0 >= 400, "{email}");
    }
    // An expert can't be given programs; a stranger can't share Robin.
    let programs = GrantsAction::Share {
        learner: robin.clone(),
        email: ANA.into(),
        label: String::new(),
        scopes: vec![Scope::Programs],
        notice: notice(),
    };
    assert_eq!(post(&access, &db, PAT, &programs).0, 400);
    confirm(&db, SAM, "guardian");
    assert_eq!(post(&access, &db, SAM, &share(&robin)).0, 404);
    // The admin makes no follow link.
    let follow = GrantsAction::FollowLink {
        name: String::new(),
        kind: Kind::Expert,
        scopes: vec![Scope::Progress],
    };
    assert_eq!(post(&access, &db, ADMIN, &follow).0, 403);
    assert_eq!(db.count("blue_eel_access_grants"), 0);
}

#[test]
fn an_expert_follow_link_is_approved_once_by_a_guardian_on_join() {
    let db = Sqlite::new();
    let access = access(&db);
    let robin = learner(&db, PAT, "Robin", 3);
    let follow = GrantsAction::FollowLink {
        name: String::new(),
        kind: Kind::Expert,
        scopes: vec![Scope::Progress],
    };
    let (status, body) = post(&access, &db, EXPERT, &follow);
    assert_eq!(status, 200, "{body}");
    let code = page(&body).code.unwrap();
    assert_eq!(code.kind, InvitationKind::FollowLearner);
    // /join says what kind it is and nothing more.
    let ask = format!(r#"{{"code":"{}"}}"#, code.code);
    let preview = run(join::preview(Some(&db), &ask, NOW, true));
    let invitation: Invitation = serde_json::from_str(&preview.body).unwrap();
    assert_eq!(invitation.kind, InvitationKind::FollowLearner);
    assert_eq!(invitation.expires_at, NOW + REQUEST_SECONDS);
    assert!(!preview.body.contains('@') && !preview.body.contains("auth0"));
    let accept = GrantsAction::AcceptFollow {
        label: String::new(),
        code: code.code.clone(),
        learner: robin.clone(),
        notice: notice(),
    };
    let (status, body) = post(&access, &db, PAT, &accept);
    assert_eq!(status, 200, "{body}");
    let given = page(&body).given;
    assert_eq!(given[0].email, ANA);
    assert_eq!(given[0].scopes, [Scope::Progress]);
    assert!(given[0].waiting_for_form);
    // The link worked once, and a wrong code counts toward the limit.
    assert_eq!(post(&access, &db, PAT, &accept).0, 404);
    assert!(db.events().iter().any(|e| e == "invite_code_wrong"));
    // After 14 days an unused link opens nothing.
    let (_, body) = post_at(&access, &db, EXPERT, &follow, NOW + 1);
    let late = GrantsAction::AcceptFollow {
        label: String::new(),
        code: page(&body).code.unwrap().code,
        learner: robin,
        notice: notice(),
    };
    assert_eq!(
        post_at(&access, &db, PAT, &late, NOW + 1 + REQUEST_SECONDS).0,
        404
    );
}

#[test]
fn an_educator_accepts_a_guardians_share_link_until_the_school_year_ends() {
    let db = Sqlite::new();
    let access = access(&db);
    let robin = learner(&db, PAT, "Robin", 3);
    let link = GrantsAction::ShareLink {
        learner: robin.clone(),
        kind: Kind::Educator,
        scopes: vec![Scope::Progress, Scope::Programs],
        notice: notice(),
    };
    let (status, body) = post(&access, &db, PAT, &link);
    assert_eq!(status, 200, "{body}");
    let code = page(&body).code.unwrap();
    assert_eq!(code.kind, InvitationKind::ShareLearner);
    let accept = GrantsAction::AcceptShare {
        name: String::new(),
        code: code.code.clone(),
    };
    // Someone who didn't confirm they teach can't take it.
    confirm(&db, SAM, "guardian");
    assert_eq!(post(&access, &db, SAM, &accept).0, 403);
    confirm(&db, TEA, "educator");
    let (status, body) = post(&access, &db, TEA, &accept);
    assert_eq!(status, 200, "{body}");
    let waiting = page(&body).held;
    assert!(waiting[0].waiting_for_form);
    let (status, body) = post(&access, &db, TEA, &confirm_form(&waiting[0].id));
    assert_eq!(status, 200, "{body}");
    let held = page(&body).held;
    assert_eq!(held[0].kind, Kind::Educator);
    assert_eq!(
        crate::guardians::zip::date(held[0].expires_at),
        "2027-08-01"
    );
    // Pat approved it, Tea accepted it.
    let data = data(&db, PAT, &robin);
    let accepted = data
        .history
        .iter()
        .find(|e| e.event == event::ACCEPTED)
        .unwrap();
    assert_eq!(accepted.who, "an expert or educator");
    assert_eq!(post(&access, &db, TEA, &accept).0, 404, "it works once");
}

#[test]
fn the_share_panel_asks_during_a_session_and_the_guardian_answers() {
    let db = Sqlite::new();
    let access = access(&db);
    let robin = learner(&db, PAT, "Robin", 3);
    let ask = GrantsAction::Ask {
        learner: robin.clone(),
        email: ANA.into(),
        scopes: vec![Scope::Drawings],
    };
    // No session running: no request.
    assert_eq!(post(&access, &db, PAT, &ask).0, 403);
    let start = format!(r#"{{"action":"start","learner":"{robin}","minutes":15}}"#);
    let started = run(sessions::handle(
        &db,
        sessions::Request {
            sub: PAT,
            verified: true,
            sharing: true,
            teaching: false,
            method: "POST",
            body: &start,
            now: NOW,
        },
    ));
    assert_eq!(started.status, 200, "{}", started.body);
    let (status, body) = post(&access, &db, PAT, &ask);
    assert_eq!(status, 200, "{body}");
    let waiting = page(&body).waiting;
    assert_eq!(waiting.len(), 1);
    assert_eq!(waiting[0].nickname, "Robin");
    // /api/me counts it for the guardian, and for nobody else.
    assert_eq!(run(crate::grants::waiting_for(&db, PAT, NOW)).ok(), Some(1));
    assert_eq!(
        run(crate::grants::waiting_for(&db, EXPERT, NOW)).ok(),
        Some(0)
    );
    assert!(
        page(&body).given.is_empty(),
        "nothing shared before approval"
    );
    // Declined: gone. Asked again and approved: shared.
    let decline = GrantsAction::Decline {
        request: waiting[0].id.clone(),
    };
    let (_, body) = post(&access, &db, PAT, &decline);
    assert_eq!(page(&body).waiting, Vec::<Waiting>::new());
    let (_, body) = post_at(&access, &db, PAT, &ask, NOW + 1);
    let request = page(&body).waiting[0].id.clone();
    let approve = GrantsAction::Approve {
        label: String::new(),
        request,
        notice: notice(),
    };
    let (status, body) = post_at(&access, &db, PAT, &approve, NOW + 2);
    assert_eq!(status, 200, "{body}");
    let after = page(&body);
    assert_eq!(after.waiting, Vec::<Waiting>::new());
    assert_eq!(after.given[0].scopes, [Scope::Drawings]);
    // A request nobody answers ends after 14 days.
    let (_, body) = post_at(&access, &db, PAT, &share(&robin), NOW + 3);
    assert_eq!(page(&body).waiting, Vec::<Waiting>::new());
}

#[test]
fn a_guardian_renews_and_a_guardian_or_the_expert_revokes() {
    let db = Sqlite::new();
    let access = access(&db);
    let (robin, grant) = shared(&access, &db);
    let renew = GrantsAction::Renew {
        grant: grant.clone(),
        notice: notice(),
    };
    let later = NOW + 80 * DAY;
    let (status, body) = post_at(&access, &db, PAT, &renew, later);
    assert_eq!(status, 200, "{body}");
    assert_eq!(page(&body).given[0].expires_at, later + 90 * DAY);
    // Unrenewed, it ends by itself.
    let held = get(&access, &db, EXPERT, later + 90 * DAY).held;
    assert_eq!(held, Vec::<Held>::new());
    // A stranger can't end it; Ana can.
    let revoke = GrantsAction::Revoke {
        grant: grant.clone(),
    };
    confirm(&db, SAM, "guardian");
    assert_eq!(post(&access, &db, SAM, &revoke).0, 404);
    assert_eq!(post(&access, &db, EXPERT, &revoke).0, 200);
    assert_eq!(db.count("blue_eel_access_grants"), 0);
    assert_eq!(
        db.count("blue_eel_consent_forms"),
        0,
        "the form goes with it"
    );
    assert_eq!(post(&access, &db, EXPERT, &open(&grant)).0, 404);
    // A share still waiting for its form can be stopped too.
    let (_, body) = post_at(&access, &db, PAT, &share(&robin), NOW + 1);
    let waiting = page(&body).given[0].id.clone();
    let stop = GrantsAction::Revoke { grant: waiting };
    let (status, body) = post_at(&access, &db, PAT, &stop, NOW + 2);
    assert_eq!(status, 200, "{body}");
    assert_eq!(page(&body).given, Vec::<super::wire::Given>::new());
    assert_eq!(get(&access, &db, EXPERT, NOW).held, Vec::<Held>::new());
}

#[test]
fn a_learner_is_shared_with_at_most_five_people() {
    let db = Sqlite::new();
    let access = access(&db);
    let robin = learner(&db, PAT, "Robin", 3);
    for n in 0..5 {
        db.batch(&format!(
            "INSERT INTO blue_eel_access_grants (grant_id, learner_id, grantee_sub, email, kind, scopes, approved_by, approved_at, expires_at, notice) VALUES ('g{n}', '{robin}', 'auth0|t{n}', 't{n}@example.com', 'educator', 'progress', '{PAT}', {NOW}, {}, 5);",
            NOW + DAY
        ));
    }
    let (status, body) = post(&access, &db, PAT, &share(&robin));
    assert_eq!(status, 400, "{body}");
    assert!(body.contains("up to 5"), "{body}");
}

#[test]
fn a_deleted_learners_grants_stop_working_at_once() {
    let db = Sqlite::new();
    let access = access(&db);
    let (robin, grant) = shared(&access, &db);
    let delete = format!(r#"{{"action":"delete_learner","learner":"{robin}"}}"#);
    assert_eq!(guardian_post(&db, PAT, &delete, 1).0, 200);
    assert_eq!(db.count("blue_eel_access_grants"), 0);
    assert_eq!(db.count("blue_eel_consent_forms"), 0);
    assert_eq!(post(&access, &db, EXPERT, &open(&grant)).0, 404);
    assert_eq!(get(&access, &db, EXPERT, NOW).held, Vec::<Held>::new());
}

#[test]
fn leaving_or_deleting_an_account_takes_its_grants() {
    let db = Sqlite::new();
    let access = access(&db);
    let (robin, _) = shared(&access, &db);
    // Sam joins Robin; Pat leaves: the grant Pat approved goes, Robin stays.
    let (_, body) = guardian_post(
        &db,
        PAT,
        &format!(r#"{{"action":"invite_guardian","learner":"{robin}"}}"#),
        4,
    );
    let code = serde_json::from_str::<GuardianPage>(&body)
        .unwrap()
        .code
        .unwrap()
        .code;
    confirm(&db, SAM, "guardian");
    let accept = format!(r#"{{"action":"accept_invite","code":"{code}"}}"#);
    assert_eq!(guardian_post(&db, SAM, &accept, 5).0, 200);
    assert_eq!(
        guardian_post(&db, PAT, r#"{"action":"delete_account"}"#, 6).0,
        200
    );
    assert_eq!(db.count("blue_eel_learners"), 1);
    assert_eq!(db.count("blue_eel_access_grants"), 0);
    assert_eq!(db.count("blue_eel_consent_forms"), 0);
    // An educator who deletes their account takes what they hold.
    let link = GrantsAction::ShareLink {
        learner: robin,
        kind: Kind::Educator,
        scopes: vec![Scope::Progress],
        notice: notice(),
    };
    let (_, body) = post(&access, &db, SAM, &link);
    let code = page(&body).code.unwrap().code;
    confirm(&db, TEA, "educator");
    let (_, body) = post(
        &access,
        &db,
        TEA,
        &GrantsAction::AcceptShare {
            name: String::new(),
            code,
        },
    );
    let waiting = page(&body).held[0].id.clone();
    assert_eq!(post(&access, &db, TEA, &confirm_form(&waiting)).0, 200);
    assert_eq!(db.count("blue_eel_access_grants"), 1);
    assert_eq!(db.count("blue_eel_consent_forms"), 1);
    assert_eq!(
        guardian_post(&db, TEA, r#"{"action":"delete_account"}"#, 7).0,
        200
    );
    assert_eq!(db.count("blue_eel_access_grants"), 0);
    assert_eq!(db.count("blue_eel_consent_forms"), 0);
}

#[test]
fn removing_an_expert_ends_every_grant_they_hold() {
    let db = Sqlite::new();
    let access = access(&db);
    let (_, grant) = shared(&access, &db);
    let remove = format!(r#"{{"action":"remove","sub":"{EXPERT}"}}"#);
    run(crate::asks::after_admin(Some(&db), &remove, NOW + 1));
    assert_eq!(db.count("blue_eel_access_grants"), 0);
    assert_eq!(db.count("blue_eel_consent_forms"), 0);
    assert!(db.dump("blue_eel_learner_history").contains(&grant));
}

/// `restore/replay-deletes.sql` after a restore put grant rows back.
#[test]
fn a_restore_replays_ended_grants_and_declined_requests() {
    let db = Sqlite::new();
    let access = access(&db);
    let (robin, grant) = shared(&access, &db);
    let revoke = GrantsAction::Revoke {
        grant: grant.clone(),
    };
    assert_eq!(post_at(&access, &db, PAT, &revoke, NOW + 1).0, 200);
    let kit = learner(&db, PAT, "Kit", 9);
    let (_, body) = post(&access, &db, PAT, &share(&kit));
    let kit_grant = page(&body).given[0].id.clone();
    let delete = format!(r#"{{"action":"delete_learner","learner":"{kit}"}}"#);
    assert_eq!(guardian_post(&db, PAT, &delete, 1).0, 200);
    // The restore brings both grants back, and a declined request.
    db.batch(&format!(
        "INSERT INTO blue_eel_access_grants (grant_id, learner_id, grantee_sub, email, kind, scopes, approved_by, approved_at, expires_at, notice) VALUES ('{grant}', '{robin}', '{EXPERT}', '{ANA}', 'expert', 'progress', '{PAT}', {NOW}, {}, 5);
         INSERT INTO blue_eel_access_grants (grant_id, learner_id, grantee_sub, email, kind, scopes, approved_by, approved_at, expires_at, notice) VALUES ('{kit_grant}', '{kit}', '{EXPERT}', '{ANA}', 'expert', 'progress', '{PAT}', {NOW}, {}, 5);
         INSERT INTO blue_eel_grant_requests (request_id, via, learner_id, grantee_sub, email, kind, scopes, asked_by, made_at, expires_at) VALUES ('r1', 'ask', '{robin}', '{EXPERT}', '{ANA}', 'expert', 'progress', '{PAT}', {NOW}, {});
         INSERT INTO blue_eel_learner_history VALUES ('h1', {NOW}, '{robin}', '{PAT}', 'grant_declined', 'r1');
         INSERT INTO blue_eel_consent_forms VALUES ('{grant}', '{robin}', '{EXPERT}', '{PAT}', 'signed-form', {NOW}, 'application/pdf', 3, 'x', 'k', 'f');
         INSERT INTO blue_eel_consent_forms VALUES ('{kit_grant}', '{kit}', '{EXPERT}', '{PAT}', 'signed-form', {NOW}, 'application/pdf', 3, 'x', 'k', 'f');",
        NOW + DAY,
        NOW + DAY,
        NOW + DAY
    ));
    let replay = include_str!("../../restore/replay-deletes.sql");
    db.batch(replay);
    assert_eq!(db.count("blue_eel_access_grants"), 0);
    assert_eq!(db.count("blue_eel_grant_requests"), 0);
    assert_eq!(db.count("blue_eel_consent_forms"), 0);
    // Approved and confirmed again after the revoke, a grant stays.
    let (status, _) = post_at(&access, &db, PAT, &share(&robin), NOW + 5);
    assert_eq!(status, 200);
    let (status, _) = post_at(&access, &db, EXPERT, &confirm_form(&grant), NOW + 6);
    assert_eq!(status, 200);
    db.batch(replay);
    assert_eq!(db.count("blue_eel_access_grants"), 1);
    assert_eq!(db.count("blue_eel_consent_forms"), 1);
}

#[test]
fn while_off_the_route_answers_503_and_needs_a_verified_email() {
    use crate::api::{Call, Route};
    use auth_sdk_token_check::User;
    let db = Sqlite::new();
    let access = access(&db);
    let committed = Consent::committed().unwrap();
    let call = Call {
        route: Route::Grants,
        method: "GET",
        body: "",
        now: NOW,
    };
    let pat = || User {
        sub: PAT.into(),
        email: Some("pat@example.com".into()),
    };
    let off = run(route::answer_grants(
        call,
        Ok(pat()),
        Some(&access),
        Some(&committed),
        Some(&db),
        &Accounts::default(),
        false,
        &[1; 32],
    ));
    assert_eq!(off.status, 503);
    assert!(off.body.contains(SHARING_OFF));
    let unverified = run(route::answer_grants(
        call,
        Ok(User {
            sub: PAT.into(),
            email: None,
        }),
        Some(&access),
        Some(&committed),
        Some(&db),
        &Accounts::default(),
        true,
        &[1; 32],
    ));
    assert_eq!(unverified.status, 403);
    let on = run(route::answer_grants(
        call,
        Ok(pat()),
        Some(&access),
        Some(&committed),
        Some(&db),
        &Accounts::default(),
        true,
        &[1; 32],
    ));
    assert_eq!(on.status, 200, "{}", on.body);
}

/// Blue Eel's copy of the wire reads the same file
/// (`blue_eel/src/grants/tests.rs`).
#[test]
fn the_grants_wire_file_is_what_the_worker_reads_and_writes() {
    #[derive(serde::Deserialize)]
    struct Wire {
        actions: Vec<GrantsAction>,
        page: GrantsPage,
    }
    let wire: Wire = serde_json::from_str(include_str!("../../tests/grants-wire.json")).unwrap();
    assert_eq!(wire.actions.len(), 14);
    assert_eq!(wire.page.notice, notice());
    assert_eq!(wire.page.held[0].kind, Kind::Educator);
}

mod names;
mod practice;
