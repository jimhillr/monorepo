//! Which family accounts are deleted for not being opened, and every way
//! one must not be.

use std::cell::RefCell;

use super::mail::{Drained, Mail, Sender, drain};
use super::unopened::{DELETE_AFTER, DETAIL, Deleted, WARN_AFTER, WARNED_FOR};
use super::*;
use crate::access::tests::{NOW, run};
use crate::closing::Closing;
use crate::feedback::tests::{NOBODY_OPENS, Sqlite};
use crate::lookup::tests::Accounts;
use crate::persona::Scoped;
use auth_sdk_account::product::Handler;

const PAT: &str = "auth0|pat";
const SAM: &str = "auth0|sam";
const KIT: &str = "learner-kit";
const LOU: &str = "learner-lou";

/// Takes every email, or refuses every one.
#[derive(Default)]
struct Post {
    sent: RefCell<Vec<Mail>>,
    refuses: bool,
}

impl Sender for Post {
    #[allow(clippy::unused_async_trait_impl)] // The binding's signature.
    async fn send(&self, mail: &Mail) -> bool {
        if !self.refuses {
            self.sent.borrow_mut().push(mail.clone());
        }
        !self.refuses
    }
}

fn adult(db: &Sqlite, sub: &str, guardian: u8, opened: u64) {
    db.batch(&format!(
        "INSERT INTO blue_eel_adults (sub, guardian, educator, blocked, notice, confirmed_at, consent_method, consent_at)
           VALUES ('{sub}', {guardian}, 1, 0, 15, {opened}, '', 0);
         INSERT INTO blue_eel_adult_seen (sub, email, seen_at, opened_at, warned_at)
           VALUES ('{sub}', '', {opened}, {opened}, 0);"
    ));
}

fn learner(db: &Sqlite, id: &str, guardians: &[&str]) {
    db.batch(&format!(
        "INSERT INTO blue_eel_learners (learner_id, nickname, avatar, consent_level, created_by, created_at, paused)
           VALUES ('{id}', '{id}', 'otter', 0, '{}', {NOW}, 0)",
        guardians[0]
    ));
    for sub in guardians {
        db.batch(&format!(
            "INSERT INTO blue_eel_guardians (learner_id, guardian_sub, since) VALUES ('{id}', '{sub}', {NOW})"
        ));
    }
}

/// Pat alone looks after Kit, and opened Blue Eel last at [`NOW`].
fn pats_family() -> Sqlite {
    // Years of sweeps count as one day's writes here, so more of them fit.
    let db = Sqlite::with_budget(100_000);
    db.batch(include_str!("../../migrations/0022_blue_eel_personas.sql"));
    adult(&db, PAT, 1, NOW);
    learner(&db, KIT, &[PAT]);
    db
}

fn sweep_at(db: &Sqlite, now: u64) -> Swept {
    let real = Scoped::new(db, false);
    let swept = run(sweep(&real, &real.sample(), now));
    assert!(!swept.stopped);
    swept
}

fn send(db: &Sqlite, post: &Post, now: u64) -> Drained {
    let known = [
        (PAT, "pat@example.com"),
        (SAM, "sam@example.com"),
        ("auth0|new", "new@example.com"),
    ];
    send_to(db, post, &Accounts::with(&known), now)
}

fn send_to(db: &Sqlite, post: &Post, accounts: &Accounts, now: u64) -> Drained {
    run(drain(&Scoped::new(db, false), post, accounts, now)).unwrap()
}

/// Every day from `from` for `days`: the sweep, then the emails.
fn days(db: &Sqlite, post: &Post, from: u64, days: u64) -> Deleted {
    let mut all = Deleted::default();
    for day in 0..days {
        let now = from + day * DAY;
        let done = sweep_at(db, now).unopened;
        all.accounts += done.accounts;
        all.failed += done.failed;
        send(db, post, now);
    }
    all
}

fn seen_column(db: &Sqlite, sub: &str, column: &str) -> u64 {
    let kept = db.query_i64(&format!(
        "SELECT {column} FROM blue_eel_adult_seen WHERE sub = '{sub}'"
    ));
    u64::try_from(kept).unwrap()
}

/// Pat's account, warned by email [`WARN_AFTER`] and a day after [`NOW`].
fn warned_family(post: &Post) -> (Sqlite, u64) {
    let db = pats_family();
    let when = NOW + WARN_AFTER + DAY;
    assert_eq!(sweep_at(&db, when).warned, 1);
    assert_eq!(send(&db, post, when).sent, 1);
    assert_eq!(seen_column(&db, PAT, "warned_at"), when);
    (db, when)
}

/// Long after everything about Pat's account is due.
const LONG_AFTER: u64 = NOW + DELETE_AFTER + 60 * DAY;

#[test]
fn an_account_nobody_opens_for_three_years_is_deleted_after_its_email() {
    let db = pats_family();
    db.batch(&format!(
        "INSERT INTO blue_eel_programs (program_id, owner_sub, name, practice, technique, made_at, changed_at)
           VALUES ('p', '{PAT}', 'Letters', '[]', '', {NOW}, {NOW});
         INSERT INTO blue_eel_expert_asks (sub, agreed_at, agreement) VALUES ('{PAT}', 0, 0);"
    ));
    let post = Post::default();
    // Nothing for the first 1,004 days, then one email.
    assert_eq!(days(&db, &post, NOW, 1_005), Deleted::default());
    assert!(post.sent.borrow().is_empty());
    assert_eq!(days(&db, &post, NOW + 1_005 * DAY, 93), Deleted::default());
    assert_eq!(db.count("blue_eel_learners"), 1);
    let keep_by = date(NOW + DELETE_AFTER + DAY);
    {
        let sent = post.sent.borrow();
        assert_eq!(sent.len(), 1);
        assert_eq!(sent[0].to, "pat@example.com");
        assert!(sent[0].text.contains(&keep_by), "{}", sent[0].text);
        assert!(sent[0].text.contains("sign in"));
    }
    // The day the email named, and the one after it for the US: still there.
    for day in [1_096, 1_097, 1_098] {
        assert_eq!(sweep_at(&db, NOW + day * DAY).unopened.accounts, 0, "{day}");
    }
    assert_eq!(sweep_at(&db, NOW + 1_099 * DAY).unopened.accounts, 1);
    for table in [
        "blue_eel_learners",
        "blue_eel_guardians",
        "blue_eel_adults",
        "blue_eel_adult_seen",
        "blue_eel_programs",
        "blue_eel_expert_asks",
        "blue_eel_mail_outbox",
    ] {
        assert_eq!(db.count(table), 0, "{table}");
    }
    // The record of it stays, and a restore deletes it again by that.
    let history = db.dump("blue_eel_learner_history");
    assert!(history.contains("account_deleted") && history.contains(DETAIL));
    assert!(history.contains("learner_deleted"));
    adult(&db, PAT, 1, NOW);
    learner(&db, KIT, &[PAT]);
    db.batch(include_str!("../../restore/replay-deletes.sql"));
    for table in [
        "blue_eel_learners",
        "blue_eel_adults",
        "blue_eel_adult_seen",
    ] {
        assert_eq!(db.count(table), 0, "{table}");
    }
}

#[test]
fn an_email_that_never_went_out_deletes_nobody() {
    // Emails off: the sweep runs for years and nothing drains the outbox.
    let db = pats_family();
    for day in (0..2_500).step_by(5) {
        assert_eq!(sweep_at(&db, NOW + day * DAY).unopened, Deleted::default());
    }
    // One waits at a time; the old ones were dropped unsent.
    assert_eq!(db.count("blue_eel_mail_outbox"), 1);
    // Emails on, but every send is refused.
    let refusing = Post {
        refuses: true,
        ..Post::default()
    };
    assert_eq!(
        days(&db, &refusing, NOW + 2_500 * DAY, 150),
        Deleted::default()
    );
    assert_eq!(seen_column(&db, PAT, "warned_at"), 0);
    // The first that goes out gives its full time from then, however late.
    let post = Post::default();
    let sent = NOW + 2_650 * DAY;
    assert_eq!(days(&db, &post, sent, 90), Deleted::default());
    assert_eq!(post.sent.borrow().len(), 1);
    let named = date(seen_column(&db, PAT, "warned_at") + WARNED_FOR);
    assert!(post.sent.borrow()[0].text.contains(&named));
    assert_eq!(days(&db, &post, sent + 90 * DAY, 10).accounts, 1);
}

#[test]
fn a_guardian_with_no_email_is_never_deleted() {
    let db = pats_family();
    let post = Post::default();
    let nobody = Accounts::with(&[]);
    for day in 0..300 {
        let now = NOW + WARN_AFTER + day * DAY;
        assert_eq!(sweep_at(&db, now).unopened, Deleted::default());
        assert_eq!(send_to(&db, &post, &nobody, now).sent, 0);
    }
    assert!(post.sent.borrow().is_empty());
    assert_eq!(db.count("blue_eel_mail_outbox"), 0);
    assert_eq!(db.count("blue_eel_learners"), 1);
}

/// While the account service can't say where the email goes, it waits, and
/// nobody is deleted for it.
#[test]
fn a_warning_nobody_can_address_waits_and_deletes_nobody() {
    let db = pats_family();
    let post = Post::default();
    let unknown = Accounts::default();
    for day in 0..300 {
        let now = NOW + WARN_AFTER + day * DAY;
        assert_eq!(sweep_at(&db, now).unopened, Deleted::default());
        assert_eq!(send_to(&db, &post, &unknown, now).sent, 0);
    }
    assert_eq!(seen_column(&db, PAT, "warned_at"), 0);
    // It goes out once it can.
    let after = NOW + WARN_AFTER + 300 * DAY;
    sweep_at(&db, after);
    assert_eq!(send(&db, &post, after).sent, 1);
}

#[test]
fn signing_in_after_the_email_keeps_the_account_for_three_more_years() {
    let post = Post::default();
    let (db, warned) = warned_family(&post);
    // One day before the date the email named.
    let back = warned + 91 * DAY;
    run(signed_in(&db, PAT, back)).unwrap();
    assert_eq!(seen_column(&db, PAT, "warned_at"), 0);
    assert_eq!(sweep_at(&db, LONG_AFTER).unopened, Deleted::default());
    assert_eq!(db.count("blue_eel_learners"), 1);
    // Away again: a new email first, then the full time.
    assert_eq!(
        days(&db, &post, back + WARN_AFTER - DAY, 93),
        Deleted::default()
    );
    assert_eq!(post.sent.borrow().len(), 2);
}

#[test]
fn a_warning_already_waiting_is_not_sent_to_somebody_who_came_back() {
    let db = pats_family();
    let when = NOW + WARN_AFTER + DAY;
    assert_eq!(sweep_at(&db, when).warned, 1);
    run(signed_in(&db, PAT, when + 60)).unwrap();
    let post = Post::default();
    let drained = send(&db, &post, when + 120);
    assert_eq!((drained.sent, drained.dropped), (0, 1));
    assert_eq!(seen_column(&db, PAT, "warned_at"), 0);
}

#[test]
fn coming_back_while_the_email_is_being_sent_voids_it() {
    let db = pats_family();
    let when = NOW + WARN_AFTER + DAY;
    // Read as away, then they signed in, then the send was recorded.
    run(signed_in(&db, PAT, when)).unwrap();
    let old = i64::try_from(NOW).unwrap();
    run(Db::write(&db, &[unopened::warned(PAT, old, old, when + 1)])).unwrap();
    assert_eq!(seen_column(&db, PAT, "warned_at"), 0);
    // Even a stray old warning never stands for a later time away.
    db.batch(&format!(
        "UPDATE blue_eel_adult_seen SET warned_at = {}",
        when + 1
    ));
    assert_eq!(
        sweep_at(&db, when + DELETE_AFTER + 30 * DAY).unopened,
        Deleted::default()
    );
    assert_eq!(db.count("blue_eel_learners"), 1);
}

#[test]
fn a_sign_in_that_cannot_be_kept_is_refused_only_after_a_warning() {
    let post = Post::default();
    let (db, warned) = warned_family(&post);
    db.batch(
        "CREATE TRIGGER full BEFORE UPDATE ON blue_eel_adult_seen
         BEGIN SELECT RAISE(ABORT, 'full'); END",
    );
    assert!(run(signed_in(&db, PAT, warned + DAY)).is_err());
    let db = pats_family();
    db.batch(
        "CREATE TRIGGER full BEFORE UPDATE ON blue_eel_adult_seen
         BEGIN SELECT RAISE(ABORT, 'full'); END",
    );
    assert!(run(signed_in(&db, PAT, NOW + 9 * DAY)).is_ok());
}

#[test]
fn a_learner_session_an_educator_starts_counts_for_their_only_guardian() {
    let post = Post::default();
    let session = |db: &Sqlite, learner: &str, when: u64| {
        db.batch(&format!(
            "INSERT INTO blue_eel_learner_history (id, at, learner_id, actor, event, detail)
             VALUES ('s-{when}', {when}, '{learner}', 'auth0|ed', '{}', 'ends 1')",
            crate::sessions::educator::event::STARTED
        ));
    };
    // Before the email: no email, and the three years start at the session.
    let db = pats_family();
    let practiced = NOW + 300 * DAY;
    session(&db, KIT, practiced);
    assert_eq!(sweep_at(&db, NOW + WARN_AFTER + DAY).warned, 0);
    assert_eq!(seen_column(&db, PAT, "opened_at"), practiced);
    // When Pat last signed in stays true.
    assert_eq!(seen_column(&db, PAT, "seen_at"), NOW);
    assert_eq!(sweep_at(&db, practiced + WARN_AFTER + DAY).warned, 1);
    // After the email: it is void, and nothing is deleted.
    let (db, warned) = warned_family(&post);
    session(&db, KIT, warned + 5 * DAY);
    assert_eq!(sweep_at(&db, LONG_AFTER).unopened, Deleted::default());
    assert_eq!(seen_column(&db, PAT, "warned_at"), 0);
    assert_eq!(db.count("blue_eel_learners"), 1);
}

#[test]
fn a_learner_with_another_guardian_stays_with_them() {
    let post = Post::default();
    let (db, _) = warned_family(&post);
    adult(&db, SAM, 1, LONG_AFTER - DAY);
    learner(&db, LOU, &[PAT, SAM]);
    assert_eq!(sweep_at(&db, LONG_AFTER).unopened.accounts, 1);
    let learners = db.dump("blue_eel_learners");
    assert!(!learners.contains(KIT) && learners.contains(LOU));
    let guardians = db.dump("blue_eel_guardians");
    assert!(!guardians.contains(PAT) && guardians.contains(SAM));
    assert!(db.dump("blue_eel_adults").contains(SAM));
}

#[test]
fn it_waits_while_the_other_guardian_may_still_keep_their_account() {
    let post = Post::default();
    let (db, _) = warned_family(&post);
    adult(&db, SAM, 1, LONG_AFTER - DAY);
    learner(&db, LOU, &[PAT, SAM]);
    let closing = |now| Closing::new(&db, "record", now);
    run(closing(LONG_AFTER - 60).close(SAM)).unwrap();
    assert_eq!(sweep_at(&db, LONG_AFTER).unopened, Deleted::default());
    assert!(db.dump("blue_eel_learners").contains(LOU));
    // Sam's account erased: Pat's goes, with both learners.
    run(closing(LONG_AFTER + 60).erase(SAM)).unwrap();
    assert_eq!(sweep_at(&db, LONG_AFTER + DAY).unopened.accounts, 1);
    assert_eq!(db.count("blue_eel_learners"), 0);
}

#[test]
fn keeping_a_deleted_account_counts_as_opening_it() {
    let post = Post::default();
    let (db, warned) = warned_family(&post);
    db.batch(&format!(
        "INSERT INTO blue_eel_programs (program_id, owner_sub, name, practice, technique, made_at, changed_at)
           VALUES ('p', '{PAT}', 'Letters', '[]', '', {NOW}, {NOW})"
    ));
    let closing = |now| Closing::new(&db, "record", now);
    run(closing(warned + 60 * DAY).close(PAT)).unwrap();
    // Hidden, so it is the account service's to erase, never the sweep's.
    assert_eq!(sweep_at(&db, LONG_AFTER).unopened, Deleted::default());
    run(closing(LONG_AFTER).open(PAT)).unwrap();
    assert_eq!(sweep_at(&db, LONG_AFTER + DAY).unopened, Deleted::default());
    assert_eq!(seen_column(&db, PAT, "opened_at"), LONG_AFTER);
    assert_eq!(db.count("blue_eel_programs"), 1);
}

#[test]
fn only_family_accounts_go_and_nobody_the_admin_appointed() {
    let db = pats_family();
    db.batch(&format!(
        "INSERT INTO blue_eel_appointments (sub, relation, email, appointed_by, appointed_at)
           VALUES ('{PAT}', 'domain_expert', '', 'auth0|owner', {NOW})"
    ));
    // Teaches, and looks after nobody.
    adult(&db, "auth0|ed", 0, NOW);
    let post = Post::default();
    assert_eq!(days(&db, &post, NOW + WARN_AFTER, 200), Deleted::default());
    assert!(post.sent.borrow().is_empty());
    assert_eq!(db.count("blue_eel_adults"), 2);
    // When the educator last signed in is of no more use, so it goes.
    assert!(!db.dump("blue_eel_adult_seen").contains("auth0|ed"));
    // No longer appointed: emailed first, like anybody.
    db.batch("DELETE FROM blue_eel_appointments");
    assert_eq!(sweep_at(&db, LONG_AFTER + 200 * DAY).warned, 1);
}

#[test]
fn one_that_cannot_be_deleted_never_holds_up_the_others() {
    let post = Post::default();
    let (db, _) = warned_family(&post);
    db.batch(&format!(
        "CREATE TRIGGER stuck BEFORE DELETE ON blue_eel_adults WHEN OLD.sub = '{PAT}'
         BEGIN SELECT RAISE(ABORT, 'stuck'); END"
    ));
    adult(&db, SAM, 1, NOW + 1);
    learner(&db, LOU, &[SAM]);
    db.batch(&format!(
        "UPDATE blue_eel_adult_seen SET warned_at = {} WHERE sub = '{SAM}'",
        NOW + WARN_AFTER + DAY
    ));
    let done = sweep_at(&db, LONG_AFTER).unopened;
    assert_eq!((done.accounts, done.failed), (1, 1));
    // Pat's delete is one batch: none of it happened.
    assert_eq!(db.dump("blue_eel_learners").matches(KIT).count(), 2);
    assert!(!db.dump("blue_eel_learners").contains(LOU));
}

#[test]
fn a_restore_makes_everybody_be_emailed_again() {
    let post = Post::default();
    let (db, _) = warned_family(&post);
    db.batch(include_str!("../../restore/replay-deletes.sql"));
    assert_eq!(seen_column(&db, PAT, "warned_at"), 0);
    assert_eq!(sweep_at(&db, LONG_AFTER).unopened, Deleted::default());
    assert_eq!(db.count("blue_eel_learners"), 1);
}

#[test]
fn the_three_years_start_when_the_rule_does() {
    let db = Sqlite::before_one_to_one();
    db.batch(include_str!("../../migrations/0022_blue_eel_personas.sql"));
    let today: u64 = db
        .query_i64("SELECT CAST(strftime('%s', 'now') AS INTEGER)")
        .try_into()
        .unwrap();
    db.batch(&format!(
        "INSERT INTO blue_eel_adults (sub, guardian, educator, blocked, notice, confirmed_at, consent_method, consent_at)
           VALUES ('{PAT}', 1, 0, 0, 1, 5, '', 0), ('{SAM}', 1, 0, 0, 1, 5, '', 0);
         INSERT INTO blue_eel_adult_seen (sub, email, seen_at, warned_at) VALUES ('{PAT}', 'pat@example.com', 5, 7);"
    ));
    db.batch(NOBODY_OPENS);
    for sub in [PAT, SAM] {
        assert!(seen_column(&db, sub, "opened_at") >= today, "{sub}");
        assert_eq!(seen_column(&db, sub, "seen_at"), 5, "{sub}");
        assert_eq!(seen_column(&db, sub, "warned_at"), 0, "{sub}");
    }
    let post = Post::default();
    assert_eq!(sweep_at(&db, today + WARN_AFTER - DAY).warned, 0);
    assert_eq!(days(&db, &post, today, 3), Deleted::default());
    // A sign-in the Worker before this one kept, with no opened_at, counts.
    db.batch(&format!(
        "INSERT INTO blue_eel_adults (sub, guardian, educator, blocked, notice, confirmed_at, consent_method, consent_at)
           VALUES ('auth0|new', 1, 0, 0, 1, 5, '', 0);
         INSERT INTO blue_eel_adult_seen (sub, email, seen_at) VALUES ('auth0|new', 'new@example.com', {today})"
    ));
    assert_eq!(sweep_at(&db, today + DAY).warned, 0);
}
