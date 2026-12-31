//! Rights phase 4 on SQLite, the engine D1 runs.

use std::cell::RefCell;

use super::mail::{About, Drained, Mail, Notice, OutboxRow, Sender, compose, drain};
use super::*;
use crate::access::tests::{NOW, run};
use crate::feedback::tests::Sqlite;
use crate::lookup::tests::Accounts;

const PAT: &str = "auth0|pat";
const SAM: &str = "auth0|sam";
const ROBIN: &str = "learner-robin";

async fn sweep(db: &Sqlite, now: u64) -> Swept {
    super::sweep(db, db, now).await
}

/// Pat and Sam look after Robin; Pat signed in `pat_seen` seconds ago.
fn family(pat_seen: u64) -> Sqlite {
    let db = Sqlite::new();
    for sub in [PAT, SAM] {
        db.batch(&format!(
            "INSERT INTO blue_eel_adults (sub, guardian, educator, blocked, notice, confirmed_at, consent_method, consent_at) VALUES ('{sub}', 1, 0, 0, 1, {c}, '', 0);
             INSERT INTO blue_eel_guardians (learner_id, guardian_sub, since) VALUES ('{ROBIN}', '{sub}', {c});",
            c = NOW - 800 * DAY
        ));
    }
    db.batch(&format!(
        "INSERT INTO blue_eel_learners VALUES ('{ROBIN}', 'Robin', 'otter', 2, '{PAT}', {c}, 0);
         INSERT INTO blue_eel_adult_seen (sub, email, seen_at) VALUES ('{PAT}', 'pat@example.com', {p});
         INSERT INTO blue_eel_adult_seen (sub, email, seen_at) VALUES ('{SAM}', 'sam@example.com', {NOW});",
        c = NOW - 800 * DAY,
        p = NOW - pat_seen
    ));
    db
}

fn grant(db: &Sqlite, id: &str, learner: &str, expires_at: u64) {
    db.batch(&format!(
        "INSERT INTO blue_eel_access_grants (grant_id, learner_id, grantee_sub, email, kind, scopes, approved_by, approved_at, expires_at, notice) VALUES ('{id}', '{learner}', 'auth0|ed',
           'ed@example.com', 'expert', 'progress', '{PAT}', {a}, {expires_at}, 9);
         INSERT INTO blue_eel_consent_forms VALUES ('{id}', '{learner}', 'auth0|ed', '{PAT}',
           'signed_form', {a}, 'application/pdf', 10, 'aa', 1, 'Zg==');",
        a = NOW - 100 * DAY
    ));
}

fn request(db: &Sqlite, id: &str, expires_at: u64) {
    db.batch(&format!(
        "INSERT INTO blue_eel_grant_requests (request_id, via, learner_id, grantee_sub, email, kind, scopes, asked_by, made_at, expires_at) VALUES ('{id}', 'ask', '{ROBIN}', 'auth0|ed',
           'ed@example.com', 'expert', 'progress', '{PAT}', {m}, {expires_at})",
        m = expires_at - 14 * DAY
    ));
}

#[derive(Default)]
struct Outbox(RefCell<Vec<Mail>>, bool);

impl Sender for Outbox {
    #[allow(clippy::unused_async_trait_impl)] // The binding's signature.
    async fn send(&self, mail: &Mail) -> bool {
        if self.1 {
            return false;
        }
        self.0.borrow_mut().push(mail.clone());
        true
    }
}

#[test]
fn the_crons_are_the_ones_wrangler_declares() {
    let wrangler: toml::Value = toml::from_str(include_str!("../../wrangler.toml")).unwrap();
    let crons: Vec<&str> = wrangler["triggers"]["crons"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|c| c.as_str())
        .collect();
    assert_eq!(crons, [CRON]);
    assert!(sweeps_at(3 * 3_600 + 7 * 60));
    assert!(sweeps_at(NOW + 3 * 3_600 + 420));
    assert!(!sweeps_at(NOW + 4 * 3_600 + 420));
    let mail = &wrangler["send_email"][0];
    assert_eq!(mail["name"].as_str(), Some("GUARDIAN_MAIL_SENDER"));
    assert_eq!(
        mail["allowed_sender_addresses"][0].as_str(),
        Some(super::mail::FROM)
    );
}

#[test]
fn dates_are_utc_days() {
    assert_eq!(date(0), "1970-01-01");
    assert_eq!(date(1_797_033_600), "2026-12-12");
    assert_eq!(date(951_782_400), "2000-02-29");
}

#[test]
fn the_history_delete_stays_clear_of_its_trigger() {
    // The trigger refuses rows younger than 94,608,000 seconds.
    const { assert!(HISTORY_FOR > 94_608_000) };
}

#[test]
fn signing_in_is_recorded_once_a_day_with_the_newest_email() {
    let db = family(30 * DAY);
    run(seen(&db, PAT, Some(" Pat@Example.com "), NOW));
    assert_eq!(
        db.query_i64(&format!(
            "SELECT seen_at FROM blue_eel_adult_seen WHERE sub = '{PAT}'"
        )),
        i64::try_from(NOW).unwrap()
    );
    run(seen(&db, PAT, None, NOW + 2 * DAY));
    // The email is kept when the token carries none.
    assert!(db.dump("blue_eel_adult_seen").contains("pat@example.com"));
    // Someone who never answered the adult question isn't tracked.
    run(seen(&db, "auth0|stranger", Some("x@example.com"), NOW));
    assert!(!db.dump("blue_eel_adult_seen").contains("stranger"));
}

#[test]
fn the_sweep_deletes_what_ended_and_keeps_what_is_live() {
    let db = family(30 * DAY);
    grant(&db, "g-ended", ROBIN, NOW - DAY);
    grant(&db, "g-live", "learner-other", NOW + 60 * DAY);
    request(&db, "r-ended", NOW - 1);
    request(&db, "r-live", NOW + DAY);
    db.batch(&format!(
        "INSERT INTO blue_eel_learner_codes VALUES ('old', 'guardian', '{ROBIN}', '{PAT}', {e});
         INSERT INTO blue_eel_learner_codes VALUES ('new', 'guardian', '{ROBIN}', '{PAT}', {l});
         INSERT INTO blue_eel_learner_history VALUES ('h-old', {o}, '{ROBIN}', '{PAT}', 'learner_created', '');
         INSERT INTO blue_eel_learner_history VALUES ('h-new', {n}, '{ROBIN}', '{PAT}', 'learner_created', '');",
        e = NOW - 1,
        l = NOW + DAY,
        o = NOW - 4 * 365 * DAY,
        n = NOW - 2 * 365 * DAY,
    ));
    for grant in ["g-ended", "g-live"] {
        db.batch(&format!(
            "INSERT INTO blue_eel_grant_letters (grant_id, learner_id, grantee_sub, guardian_sub,
               expression, level, tries, passes, last_at)
             VALUES ('{grant}', '{ROBIN}', 'auth0|ed', '{PAT}', 'a', 'letter', 1, 1, {NOW})"
        ));
    }
    let swept = run(sweep(&db, NOW));
    assert_eq!(swept.requests, 1);
    assert_eq!(swept.grants, 1);
    assert!(!swept.stopped);
    let grants = db.dump("blue_eel_access_grants");
    assert!(!grants.contains("g-ended") && grants.contains("g-live"));
    let forms = db.dump("blue_eel_consent_forms");
    assert!(!forms.contains("g-ended") && forms.contains("g-live"));
    let practice = db.dump("blue_eel_grant_letters");
    assert!(!practice.contains("g-ended") && practice.contains("g-live"));
    let requests = db.dump("blue_eel_grant_requests");
    assert!(!requests.contains("r-ended") && requests.contains("r-live"));
    let codes = db.dump("blue_eel_learner_codes");
    assert!(!codes.contains("old") && codes.contains("new"));
    let history = db.dump("blue_eel_learner_history");
    assert!(!history.contains("h-old") && history.contains("h-new"));
    assert!(history.contains(event::GRANT_EXPIRED) && history.contains("g-ended"));
    assert!(history.contains(event::REQUEST_DROPPED) && history.contains("r-ended"));
    // A second sweep finds nothing more.
    let again = run(sweep(&db, NOW));
    assert_eq!((again.requests, again.grants), (0, 0));
}

/// The experts' logs, with an old and a new row in each. The two
/// hash-chained ones chain `old` and `new`.
fn logs_of(old: u64, new: u64) -> Sqlite {
    let db = Sqlite::new();
    db.batch(&format!(
        "INSERT INTO blue_eel_access_history VALUES
           (1, {old}, 'auth0|jim', 'auth0|gone', NULL, 'domain_expert', '', 'start', 'a1'),
           (2, {old}, 'auth0|jim', 'auth0|gone', 'domain_expert', NULL, '', 'a1', 'a2'),
           (3, {new}, 'auth0|jim', 'auth0|here', NULL, 'domain_expert', '', 'a2', 'a3');
         INSERT INTO blue_eel_flag_history VALUES
           (1, {old}, 'auth0|jim', 'auth0|gone', 'f', NULL, 'on', 'w', 'start', 'f1'),
           (2, {new}, 'auth0|jim', 'auth0|here', 'f', NULL, 'on', 'w', 'f1', 'f2');
         INSERT INTO blue_eel_feedback_history (id, at, actor_sub, feedback_id, change) VALUES
           ('h1', {old}, 'auth0|gone', 'n1', 'added'), ('h2', {new}, 'auth0|here', 'n2', 'added');
         INSERT INTO blue_eel_tracings_history (id, at, actor_sub, tracing_id, change) VALUES
           ('t1', {old}, 'auth0|gone', 'n1', 'uploaded'), ('t2', {new}, 'auth0|here', 'n2', 'uploaded');"
    ));
    db
}

const LOGS: [&str; 4] = [
    "blue_eel_access_history",
    "blue_eel_flag_history",
    "blue_eel_feedback_history",
    "blue_eel_tracings_history",
];

#[test]
fn the_experts_logs_end_after_three_years() {
    let db = logs_of(NOW - 4 * 365 * DAY, NOW - 2 * 365 * DAY);
    assert!(!run(sweep(&db, NOW)).stopped);
    for log in LOGS {
        let rows = db.dump(log);
        assert!(!rows.contains("auth0|gone"), "{log}: {rows}");
        assert!(rows.contains("auth0|here"), "{log}: {rows}");
    }
    // The chained ones go on from the last row that went.
    let starts = db.dump("blue_eel_history_starts");
    assert!(starts.contains("a2") && starts.contains("f1"), "{starts}");
    // A second sweep finds nothing more and moves neither start.
    assert!(!run(sweep(&db, NOW)).stopped);
    assert_eq!(db.dump("blue_eel_history_starts"), starts);
}

#[test]
fn nobody_can_delete_a_younger_log_row_or_edit_any() {
    let db = logs_of(1, NOW);
    for log in LOGS {
        let delete = db.raw(&format!("DELETE FROM {log} WHERE at = {NOW}"));
        assert!(delete.is_err(), "{log}");
        assert!(
            db.raw(&format!("UPDATE {log} SET at = 1")).is_err(),
            "{log}"
        );
    }
    // An old row of a chained log goes only once the start covers it.
    assert!(
        db.raw("DELETE FROM blue_eel_access_history WHERE id = 1")
            .is_err()
    );
    assert!(
        db.raw("DELETE FROM blue_eel_flag_history WHERE id = 1")
            .is_err()
    );
}

#[test]
fn the_logs_migration_is_the_one_auth_sdk_writes() {
    let migration = include_str!("../../migrations/0033_blue_eel_experts_logs_end.sql");
    let tenant = crate::access::TENANT;
    let access = auth_sdk_authz::access::Sql::new(tenant).unwrap();
    let flags = auth_sdk_authz::flags::sql::Sql::new(tenant).unwrap();
    assert!(migration.contains(&access.end_migration()));
    assert!(migration.contains(&flags.end_migration()));
    assert!(migration.contains(&auth_sdk_authz::access::HISTORY_SECS.to_string()));
}

#[test]
fn a_sweep_deletes_in_bounded_batches() {
    let db = family(30 * DAY);
    for i in 0..60 {
        request(&db, &format!("r{i:02}"), NOW - 1);
    }
    // Every row shares one end date: all go at once rather than never.
    let swept = run(sweep(&db, NOW));
    assert_eq!(swept.requests, 50);
    assert_eq!(db.count("blue_eel_grant_requests"), 0);
    let db = family(30 * DAY);
    for i in 0..60_u64 {
        request(&db, &format!("r{i:02}"), NOW - 100 + i);
    }
    assert_eq!(run(sweep(&db, NOW)).requests, 49);
    assert_eq!(run(sweep(&db, NOW)).requests, 11);
    assert_eq!(db.count("blue_eel_grant_requests"), 0);
}

#[test]
fn a_warning_from_the_rule_before_this_one_is_never_sent() {
    let db = family(25 * 30 * DAY);
    db.batch(&format!(
        "INSERT INTO blue_eel_mail_outbox (mail_id, to_sub, notice, learner_id, nickname, about, until_at, made_at)
         VALUES ('old', '{PAT}', 'inactive', '', '', '', {NOW}, {NOW})"
    ));
    let sender = Outbox::default();
    assert_eq!(
        run(drain(&db, &sender, &Accounts::default(), NOW))
            .unwrap()
            .dropped,
        1
    );
    assert!(sender.0.borrow().is_empty());
}

#[test]
fn each_guardian_is_reminded_once_before_a_share_ends() {
    let db = family(DAY);
    grant(&db, "g-soon", ROBIN, NOW + 10 * DAY);
    grant(&db, "g-later", ROBIN, NOW + 40 * DAY);
    assert_eq!(run(sweep(&db, NOW)).reminded, 1);
    assert_eq!(db.count("blue_eel_mail_outbox"), 2);
    assert_eq!(run(sweep(&db, NOW + DAY)).reminded, 0);
    // A renewal names a new end date, so it is reminded again.
    db.batch(&format!(
        "UPDATE blue_eel_access_grants SET expires_at = {} WHERE grant_id = 'g-soon'",
        NOW + 12 * DAY
    ));
    assert_eq!(run(sweep(&db, NOW + DAY)).reminded, 1);
}

#[test]
fn notices_skip_the_guardian_who_acted() {
    let db = family(DAY);
    let about = About {
        notice: Notice::Ended,
        learner: ROBIN,
        who: "ed@example.com",
        until: 0,
    };
    let writes = run(mail::queue_for_guardians(&db, PAT, about, NOW)).unwrap();
    assert_eq!(writes.len(), 1);
    run(crate::feedback::store::FeedbackDb::write(&db, &writes)).unwrap();
    let outbox = db.dump("blue_eel_mail_outbox");
    assert!(outbox.contains(SAM) && !outbox.contains(PAT));
    // A learner who doesn't exist tells nobody.
    let gone = About {
        learner: "nobody",
        ..about
    };
    assert_eq!(
        run(mail::queue_for_guardians(&db, "", gone, NOW))
            .unwrap()
            .len(),
        0
    );
}

#[test]
fn waiting_mail_is_sent_within_the_daily_cap() {
    let db = family(DAY);
    let about = About {
        notice: Notice::Requested,
        learner: ROBIN,
        who: "ed@example.com",
        until: 0,
    };
    for i in 0..30 {
        let writes = run(mail::queue_for_guardians(&db, "", about, NOW + i)).unwrap();
        run(crate::feedback::store::FeedbackDb::write(&db, &writes)).unwrap();
    }
    assert_eq!(db.count("blue_eel_mail_outbox"), 60);
    let sender = Outbox::default();
    let first = run(drain(&db, &sender, &Accounts::default(), NOW + DAY)).unwrap();
    assert_eq!(first.sent, usize::try_from(mail::PER_RUN).unwrap());
    let sent = sender.0.borrow();
    assert!(sent.iter().all(Mail::names_robin));
    drop(sent);
    run(drain(&db, &sender, &Accounts::default(), NOW + DAY)).unwrap();
    run(drain(&db, &sender, &Accounts::default(), NOW + DAY)).unwrap();
    // 60 a day, then nothing until tomorrow.
    assert_eq!(
        run(drain(&db, &sender, &Accounts::default(), NOW + DAY)).unwrap(),
        Drained::default()
    );
    assert_eq!(db.count("blue_eel_mail_outbox"), 0);
    assert_eq!(sender.0.borrow().len(), 60);
}

#[test]
fn mail_with_no_address_is_dropped_and_a_refused_send_waits() {
    let db = family(DAY);
    db.batch(&format!(
        "UPDATE blue_eel_adult_seen SET email = '' WHERE sub = '{PAT}'"
    ));
    let about = About {
        notice: Notice::Shared,
        learner: ROBIN,
        who: "ed@example.com",
        until: NOW + 90 * DAY,
    };
    let writes = run(mail::queue_for_guardians(&db, "", about, NOW)).unwrap();
    run(crate::feedback::store::FeedbackDb::write(&db, &writes)).unwrap();
    let refusing = Outbox(RefCell::default(), true);
    // Nobody can say where Pat's goes yet, so it waits; Sam's kept email is
    // used, and the send refuses it.
    let drained = run(drain(&db, &refusing, &Accounts::default(), NOW)).unwrap();
    assert_eq!((drained.waiting, drained.failed), (1, 1));
    assert_eq!(db.count("blue_eel_mail_outbox"), 2);
    // Pat has no email now; Sam does.
    let accounts = Accounts::with(&[(SAM, "sam@new.example")]);
    let drained = run(drain(&db, &refusing, &accounts, NOW)).unwrap();
    assert_eq!((drained.sent, drained.dropped, drained.failed), (0, 1, 1));
    assert_eq!(db.count("blue_eel_mail_outbox"), 1);
    // Unsent mail goes after 7 days.
    run(sweep(&db, NOW + 8 * DAY));
    assert_eq!(db.count("blue_eel_mail_outbox"), 0);
}

#[test]
fn every_notice_reads_plainly() {
    for notice in Notice::ALL {
        let row = OutboxRow {
            mail_id: "m".into(),
            to_sub: PAT.into(),
            notice: notice.name().into(),
            learner_id: ROBIN.into(),
            nickname: "Robin".into(),
            about: "ed@example.com".into(),
            until_at: i64::try_from(NOW).unwrap(),
            made_at: 0,
        };
        let mail = compose(&row, "pat@example.com").unwrap();
        assert_eq!(mail.to, "pat@example.com");
        assert!(mail.subject.starts_with("Blue Eel"), "{}", mail.subject);
        assert!(mail.text.contains("aren't read"));
        assert!(mail.text.contains("/privacy"));
        // About the whole account, not one learner.
        let names = notice != Notice::Unopened;
        assert_eq!(mail.text.contains("Robin"), names, "{notice:?}");
        if matches!(notice, Notice::Shared | Notice::Ending | Notice::Unopened) {
            assert!(mail.text.contains("2026-12-12"), "{notice:?}");
        }
        assert_eq!(Notice::parse(notice.name()), Some(notice));
    }
}

impl Mail {
    fn names_robin(&self) -> bool {
        self.text.contains("Robin") && self.to.ends_with("@example.com")
    }
}

/// Standards decision 0056, item 5: a notice goes to the email the guardian
/// has now, and never to a kept one the account service says is nobody's.
#[test]
fn a_notice_goes_to_the_email_the_guardian_has_now() {
    let db = family(DAY);
    let about = |who| About {
        notice: Notice::Ended,
        learner: ROBIN,
        who,
        until: 0,
    };
    for who in ["Ms. Rivera", "Mr. Okafor"] {
        let writes = run(mail::queue_for_guardians(&db, "", about(who), NOW)).unwrap();
        run(crate::feedback::store::FeedbackDb::write(&db, &writes)).unwrap();
    }
    let sender = Outbox::default();
    let accounts = Accounts::with(&[(PAT, "pat@new.example")]);
    let drained = run(drain(&db, &sender, &accounts, NOW)).unwrap();
    assert_eq!((drained.sent, drained.dropped), (2, 2));
    let sent = sender.0.borrow();
    assert!(sent.iter().all(|mail| mail.to == "pat@new.example"));
    assert!(sent.iter().any(|mail| mail.text.contains("Ms. Rivera")));
    // Each guardian is looked up once a run.
    let mut asked = accounts.asked.borrow().clone();
    asked.sort_unstable();
    assert_eq!(asked, [PAT, SAM]);
}
