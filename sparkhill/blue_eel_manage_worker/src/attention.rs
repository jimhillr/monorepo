//! What waits for Blue Eel's admin, as numbers only (standards decision
//! 0055 item 8): how many people ask to be experts, how many support
//! requests are open, how much feedback came in since the admin last
//! opened it, and how many of the experts' answers and notes wait for a
//! reply ([`crate::waiting`]). The admin's **Inbox** page reads it from `/api/me`
//! ([`crate::account`]); pane reads it over Workers RPC (`rpc.rs`), which
//! has no public address. Who asked and what they wrote stay here.
//!
//! Privacy requests aren't counted until their inbox moves into Blue Eel
//! (../../../design_system/issues/privacy-inbox-as-a-library.md).

use access_admin_area::{Attention, Fresh, Open};
use auth_sdk_authz::access::{Access, AccessStore, STALE_REQUEST_SECS};
use feedback_worker::seen;
use feedback_worker::support::SUPPORT_REQUESTS;
use product_db::{Op, Select};

use crate::feedback::store::FeedbackDb as Db;
use crate::guardians::count;

/// Counts what waits at `now`, seconds since the Unix epoch.
///
/// # Errors
///
/// Why Blue Eel's database couldn't be read. It never names anyone.
pub async fn read<S: AccessStore, D: Db>(
    access: &Access<S>,
    db: &D,
    now: u64,
) -> Result<Attention, String> {
    // The same 30 days as the Experts page, which shows nobody older.
    let cutoff = now.saturating_sub(STALE_REQUEST_SECS);
    let asks = access
        .store()
        .requests()
        .await
        .map_err(|_| "the access requests could not be read")?
        .iter()
        .filter(|r| r.requested_at >= cutoff)
        .count();
    let support = Select::all(&SUPPORT_REQUESTS).filter("state", Op::Eq, "open");
    let support = count(db, support)
        .await
        .map_err(|_| "the support requests could not be read")?;
    let last: Vec<seen::OpenedAt> = db
        .all(&seen::last_opened())
        .await
        .map_err(|_| "the new feedback could not be read")?;
    let feedback = count(db, seen::since(last.first().copied()))
        .await
        .map_err(|_| "the new feedback could not be read")?;
    let experts = crate::waiting::read(db, |sub| access.is_sealed_admin(sub))
        .await
        .map_err(|_| "the experts' answers and notes could not be read")?;
    Ok(Attention {
        support: Some(open(support)),
        answers: Some(open(experts.answers)),
        notes: Some(open(experts.notes)),
        feedback: Some(Fresh {
            new: open(feedback).open,
        }),
        access: Some(open(asks)),
        ..Attention::default()
    })
}

fn open(count: usize) -> Open {
    Open {
        open: u32::try_from(count).unwrap_or(u32::MAX),
    }
}

#[cfg(test)]
mod tests {
    use auth_sdk_authz::access::MemoryStore;

    use super::*;
    use crate::access::load;
    use crate::access::tests::{ADMIN, NOW, run};
    use crate::feedback::tests::Sqlite;

    /// A support request in `state`, with someone's words in it.
    fn support(db: &Sqlite, id: &str, state: &str) {
        db.write_sql(&format!(
            "INSERT INTO support_requests (id, secret_hash, build, page, subject, question, state, created_at, updated_at)
             VALUES ('{id}', 'hash', 'dev', '/help', 'using', 'Pat needs help', '{state}', {NOW}, {NOW})"
        ));
    }

    #[test]
    fn it_counts_who_waits_and_says_nothing_about_them() {
        let access = load(ADMIN, MemoryStore::with_emails()).unwrap();
        run(access.ask("auth0|pat", "", "pat@example.com", NOW)).unwrap();
        run(access.ask("auth0|sam", "", "sam@example.com", NOW)).unwrap();
        let db = Sqlite::new();
        support(&db, "one", "open");
        support(&db, "two", "answered");
        support(&db, "three", "closed");
        db.write_sql(&format!(
            "INSERT INTO feedback (id, build, page, topic, note, created_at)
             VALUES ('one', 'dev', '/', 'using', 'Zoe loves it', {NOW}000),
                    ('two', 'dev', '/', 'using', 'Pat is stuck', {NOW}000);
             INSERT INTO blue_eel_question_answers (id, question_id, body, author_sub, author_name, at)
             VALUES ('a', 'default-look', 'Zoe likes it', 'auth0|expert', 'Ana', {NOW})"
        ));
        let answer = run(read(&access, &db, NOW)).unwrap();
        assert_eq!(
            serde_json::to_string(&answer).unwrap(),
            r#"{"support":{"open":1},"answers":{"open":1},"notes":{"open":0},"feedback":{"new":2},"access":{"open":2}}"#
        );
        // Opening the page takes the new feedback to 0, as
        // `feedback_manage::handle_staff` does.
        let opened = seen::opened(i64::try_from(NOW).unwrap() * 1000 + 1);
        run(db.write(&[opened.into()])).unwrap();
        let answer = run(read(&access, &db, NOW)).unwrap();
        assert_eq!(answer.feedback, Some(Fresh { new: 0 }));
    }

    #[test]
    fn a_request_the_experts_page_no_longer_shows_isnt_counted() {
        let access = load(ADMIN, MemoryStore::with_emails()).unwrap();
        run(access.ask("auth0|pat", "", "pat@example.com", NOW)).unwrap();
        let later = NOW + STALE_REQUEST_SECS + 1;
        let answer = run(read(&access, &Sqlite::new(), later)).unwrap();
        assert_eq!(answer.access, Some(Open { open: 0 }));
    }

    #[test]
    fn a_database_it_cant_read_is_an_error_not_a_zero() {
        let access = load(ADMIN, MemoryStore::with_emails()).unwrap();
        let db = Sqlite::new();
        db.write_sql("DROP TABLE support_requests");
        let why = run(read(&access, &db, NOW)).unwrap_err();
        assert_eq!(why, "the support requests could not be read");
    }
}
