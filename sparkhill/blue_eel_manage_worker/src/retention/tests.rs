//! Rights phase 4 on SQLite, the engine D1 runs.

use std::cell::RefCell;

use super::mail::{About, Drained, Mail, Notice, OutboxRow, Sender, compose, drain};
use super::*;
use crate::access::tests::{NOW, run};
use crate::feedback::tests::Sqlite;

const PAT: &str = "auth0|pat";
const SAM: &str = "auth0|sam";
const ROBIN: &str = "learner-robin";

/// Pat and Sam look after Robin; Pat signed in `pat_seen` seconds ago.
fn family(pat_seen: u64) -> Sqlite {
    let db = Sqlite::new();
    for sub in [PAT, SAM] {
        db.batch(&format!(
            "INSERT INTO blue_eel_adults VALUES ('{sub}', 1, 0, 0, 1, {c}, '', 0);
             INSERT INTO blue_eel_guardians VALUES ('{ROBIN}', '{sub}', {c});",
            c = NOW - 800 * DAY
        ));
    }
    db.batch(&format!(
        "INSERT INTO blue_eel_learners VALUES ('{ROBIN}', 'Robin', 'otter', 2, '{PAT}', {c}, 0);
         INSERT INTO blue_eel_adult_seen VALUES ('{PAT}', 'pat@example.com', {p}, 0);
         INSERT INTO blue_eel_adult_seen VALUES ('{SAM}', 'sam@example.com', {NOW}, 0);",
        c = NOW - 800 * DAY,
        p = NOW - pat_seen
    ));
    db
}

fn grant(db: &Sqlite, id: &str, learner: &str, expires_at: u64) {
    db.batch(&format!(
        "INSERT INTO blue_eel_access_grants VALUES ('{id}', '{learner}', 'auth0|ed',
           'ed@example.com', 'expert', 'progress', '{PAT}', {a}, {expires_at}, 9);
         INSERT INTO blue_eel_consent_forms VALUES ('{id}', '{learner}', 'auth0|ed', '{PAT}',
           'signed_form', {a}, 'application/pdf', 10, 'aa', 1, 'Zg==');",
        a = NOW - 100 * DAY
    ));
}

fn request(db: &Sqlite, id: &str, expires_at: u64) {
    db.batch(&format!(
        "INSERT INTO blue_eel_grant_requests VALUES ('{id}', 'ask', '{ROBIN}', 'auth0|ed',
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
fn the_committed_migration_is_the_tables() {
    assert_eq!(
        include_str!("../../migrations/0014_blue_eel_retention.sql"),
        tables::migration().unwrap(),
        "regenerate migrations/0014_blue_eel_retention.sql from retention::tables::migration()"
    );
    let db = Sqlite::new();
    for table in tables::ALL {
        let named: Vec<&str> = table.columns.iter().map(|c| c.name).collect();
        assert_eq!(db.columns(table.name), named, "{}", table.name);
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
    const { assert!(WARN_AFTER < DELETE_AFTER) };
}

#[test]
fn signing_in_is_recorded_once_a_day_and_clears_a_warning() {
    let db = family(30 * DAY);
    run(seen(&db, PAT, Some(" Pat@Example.com "), NOW));
    assert_eq!(
        db.query_i64(&format!(
            "SELECT seen_at FROM blue_eel_adult_seen WHERE sub = '{PAT}'"
        )),
        i64::try_from(NOW).unwrap()
    );
    db.batch(&format!(
        "UPDATE blue_eel_adult_seen SET warned_at = 5 WHERE sub = '{PAT}'"
    ));
    run(seen(&db, PAT, None, NOW + 60));
    assert_eq!(
        db.query_i64(&format!(
            "SELECT warned_at FROM blue_eel_adult_seen WHERE sub = '{PAT}'"
        )),
        0
    );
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
fn a_guardian_away_21_months_is_warned_once() {
    let db = family(22 * 30 * DAY);
    let swept = run(sweep(&db, NOW));
    assert_eq!(swept.warned, 1);
    assert_eq!(swept.accounts, 0);
    let outbox = db.dump("blue_eel_mail_outbox");
    assert!(outbox.contains("inactive") && outbox.contains(PAT));
    assert_eq!(run(sweep(&db, NOW + DAY)).warned, 0);
    // Coming back clears it, and nothing is deleted.
    run(seen(&db, PAT, None, NOW + DAY));
    assert_eq!(db.count("blue_eel_learners"), 1);
}

#[test]
fn a_guardian_away_24_months_loses_only_the_learners_only_they_look_after() {
    let db = family(25 * 30 * DAY);
    // Pat alone looks after Kim; Robin stays with Sam.
    db.batch(&format!(
        "INSERT INTO blue_eel_learners VALUES ('learner-kim', 'Kim', 'fox', 0, '{PAT}', 0, 0);
         INSERT INTO blue_eel_guardians VALUES ('learner-kim', '{PAT}', 0);"
    ));
    let swept = run(sweep(&db, NOW));
    assert_eq!(swept.accounts, 1);
    let learners = db.dump("blue_eel_learners");
    assert!(learners.contains("Robin") && !learners.contains("Kim"));
    assert!(!db.dump("blue_eel_adults").contains(PAT));
    assert!(!db.dump("blue_eel_adult_seen").contains(PAT));
    let history = db.dump("blue_eel_learner_history");
    assert!(history.contains("account_deleted") && history.contains(event::INACTIVE));
    assert!(history.contains("guardian_left"));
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
        email: "ed@example.com",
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
        email: "ed@example.com",
        until: 0,
    };
    for i in 0..30 {
        let writes = run(mail::queue_for_guardians(&db, "", about, NOW + i)).unwrap();
        run(crate::feedback::store::FeedbackDb::write(&db, &writes)).unwrap();
    }
    assert_eq!(db.count("blue_eel_mail_outbox"), 60);
    let sender = Outbox::default();
    let first = run(drain(&db, &sender, NOW + DAY)).unwrap();
    assert_eq!(first.sent, usize::try_from(mail::PER_RUN).unwrap());
    let sent = sender.0.borrow();
    assert!(sent.iter().all(Mail::names_robin));
    drop(sent);
    run(drain(&db, &sender, NOW + DAY)).unwrap();
    run(drain(&db, &sender, NOW + DAY)).unwrap();
    // 60 a day, then nothing until tomorrow.
    assert_eq!(
        run(drain(&db, &sender, NOW + DAY)).unwrap(),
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
        email: "ed@example.com",
        until: NOW + 90 * DAY,
    };
    let writes = run(mail::queue_for_guardians(&db, "", about, NOW)).unwrap();
    run(crate::feedback::store::FeedbackDb::write(&db, &writes)).unwrap();
    let refusing = Outbox(RefCell::default(), true);
    let drained = run(drain(&db, &refusing, NOW)).unwrap();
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
        if notice != Notice::Inactive {
            assert!(mail.text.contains("Robin"), "{notice:?}");
        }
        if matches!(notice, Notice::Shared | Notice::Ending | Notice::Inactive) {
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
