//! The access logic on the memory store, and the D1 store's SQL on real
//! SQLite: fail closed, batches all or nothing, append-only history and the
//! hash chain.

use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use rusqlite::{Connection, params_from_iter};

use super::sql::{Statement, Value};
use super::*;
use crate::levels::Levels;
use crate::{Relationship, Schema};

pub(super) const SCHEMA: &str = "definition user {}
    definition blue_eel {
      relation admin: user
      relation domain_expert: user
      relation reviewer: user
      permission appoint = admin
      permission tune = domain_expert + admin
      permission review = reviewer + domain_expert + admin
    }";

pub(super) const LEVELS: &str = r#"
    [[level]]
    relation = "domain_expert"
    name = "Domain expert"
    description = "Reviews the lettering."

    [[level]]
    relation = "reviewer"
    name = "Reviewer"
    description = "Reads the feedback."
"#;

pub(super) const JIM: &str = "auth0|jim";
pub(super) const ANN: &str = "auth0|ann";
pub(super) const BOB: &str = "auth0|bob";
pub(super) const NOW: u64 = 1_765_000_000;

/// Runs a future whose store never waits (memory or SQLite).
pub(super) fn run<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    match future
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()))
    {
        Poll::Ready(out) => out,
        Poll::Pending => panic!("the test stores never wait"),
    }
}

fn access<S: AccessStore>(store: S) -> Access<S> {
    let schema = Schema::parse(SCHEMA).unwrap();
    let levels = Levels::parse(LEVELS, &schema).unwrap();
    let admins = Relationship::parse_lines(&format!("blue_eel:main#admin@user:{JIM}")).unwrap();
    Access::new(schema, levels, admins, store).unwrap()
}

/// The same story on any store.
fn appoint_change_remove<S: AccessStore>(store: S) -> Access<S> {
    let a = access(store);
    run(async {
        assert!(!a.check(ANN, "tune").await.unwrap());
        a.ask(ANN, "Ann", "ann@example.com", NOW).await.unwrap();
        assert_eq!(a.requests(JIM).await.unwrap().len(), 1);

        a.appoint(
            JIM,
            ANN,
            "domain_expert",
            "Ann, therapist",
            "lettering",
            NOW + 1,
        )
        .await
        .unwrap();
        assert!(a.check(ANN, "tune").await.unwrap());
        assert!(a.check(ANN, "review").await.unwrap());
        assert!(!a.check(ANN, "appoint").await.unwrap());
        assert!(
            a.requests(JIM).await.unwrap().is_empty(),
            "the request goes"
        );
        assert_eq!(
            a.ask(ANN, "", "ann@example.com", NOW + 1).await,
            Err(AccessError::AlreadyAppointed)
        );

        let ann = a.appointments(JIM).await.unwrap().remove(0);
        assert_eq!(ann.label.as_deref(), Some("Ann, therapist"));
        assert_eq!(ann.email, None);
        a.set_label(JIM, ANN, " Ann, school therapist ")
            .await
            .unwrap();

        a.change_level(JIM, ANN, "reviewer", "reads only", NOW + 3)
            .await
            .unwrap();
        assert!(!a.check(ANN, "tune").await.unwrap());
        assert!(a.check(ANN, "review").await.unwrap());

        a.remove(JIM, ANN, "done", NOW + 4).await.unwrap();
        assert!(!a.check(ANN, "review").await.unwrap(), "at once");

        let history = a.history(JIM).await.unwrap();
        let levels: Vec<_> = history
            .iter()
            .map(|e| (e.level_before.as_deref(), e.level_after.as_deref()))
            .collect();
        assert_eq!(
            levels,
            [
                (None, Some("domain_expert")),
                (Some("domain_expert"), Some("reviewer")),
                (Some("reviewer"), None),
            ]
        );
        assert!(history.iter().all(|e| e.actor_sub == JIM && e.sub == ANN));
        assert_eq!(a.verify_history().await.unwrap(), Ok(()));
    });
    a
}

#[test]
fn the_admin_appoints_changes_and_removes() {
    appoint_change_remove(MemoryStore::new());
}

#[test]
fn only_the_admin_appoints() {
    let a = access(MemoryStore::new());
    run(async {
        a.appoint(JIM, ANN, "domain_expert", "", "", NOW)
            .await
            .unwrap();
        assert_eq!(
            a.appoint(ANN, BOB, "reviewer", "", "", NOW).await,
            Err(AccessError::Forbidden)
        );
        assert_eq!(
            a.remove(BOB, ANN, "", NOW).await,
            Err(AccessError::Forbidden)
        );
        assert_eq!(a.requests(ANN).await, Err(AccessError::Forbidden));
        assert_eq!(a.history(ANN).await, Err(AccessError::Forbidden));
        assert_eq!(a.decline(ANN, BOB).await, Err(AccessError::Forbidden));
    });
}

#[test]
fn the_admin_and_unknown_levels_cant_be_appointed() {
    let a = access(MemoryStore::new());
    run(async {
        for relation in ["admin", "tune", "curator"] {
            assert_eq!(
                a.appoint(JIM, ANN, relation, "", "", NOW).await,
                Err(AccessError::UnknownLevel(relation.to_owned()))
            );
        }
        assert_eq!(
            a.appoint(JIM, JIM, "reviewer", "", "", NOW).await,
            Err(AccessError::IsAdmin)
        );
        assert_eq!(a.remove(JIM, JIM, "", NOW).await, Err(AccessError::IsAdmin));
        assert_eq!(
            a.remove(JIM, ANN, "", NOW).await,
            Err(AccessError::NotAppointed)
        );
        a.appoint(JIM, ANN, "reviewer", "", "", NOW).await.unwrap();
        assert_eq!(
            a.appoint(JIM, ANN, "reviewer", "", "", NOW).await,
            Err(AccessError::AlreadyAppointed)
        );
        assert!(matches!(
            a.appoint(JIM, "has space", "reviewer", "", "", NOW).await,
            Err(AccessError::BadSubject(_))
        ));
    });
}

#[test]
fn a_store_error_fails_closed_but_the_admin_still_passes() {
    let store = MemoryStore::new();
    let a = access(store);
    run(async {
        a.appoint(JIM, ANN, "domain_expert", "", "", NOW)
            .await
            .unwrap();
        a.store().fail(true);
        assert!(!a.check(ANN, "tune").await.unwrap());
        assert!(a.check(JIM, "tune").await.unwrap());
        assert!(a.check(JIM, "appoint").await.unwrap());
        assert!(matches!(
            a.appoint(JIM, BOB, "reviewer", "", "", NOW).await,
            Err(AccessError::Store(_))
        ));
        a.store().fail(false);
        assert!(a.check(ANN, "tune").await.unwrap());
    });
}

#[test]
fn a_row_naming_no_level_grants_nothing() {
    let store = MemoryStore::new();
    let a = access(store);
    run(async {
        let row = |relation: &str| {
            Change::Appoint(Appointment {
                sub: ANN.to_owned(),
                relation: relation.to_owned(),
                label: None,
                email: None,
                appointed_by: JIM.to_owned(),
                appointed_at: NOW,
            })
        };
        // Written past the logic, as a hand edit of the database could.
        let entry = |id| HistoryEntry {
            id,
            at: NOW,
            actor_sub: JIM.to_owned(),
            sub: ANN.to_owned(),
            level_before: None,
            level_after: None,
            reason: String::new(),
            prev_hash: String::new(),
            hash: String::new(),
        };
        a.store().commit(&row("admin"), &entry(1)).await.unwrap();
        assert!(!a.check(ANN, "appoint").await.unwrap());
        assert!(!a.check(ANN, "tune").await.unwrap());
        assert!(
            a.check(ANN, "nonsense").await.is_err(),
            "unknown permissions are a bug"
        );
        assert_eq!(a.verify_history().await.unwrap().unwrap_err().id, 1);
    });
}

#[test]
fn a_taken_history_id_changes_nothing() {
    let a = access(MemoryStore::new());
    run(async {
        let first = a
            .appoint(JIM, ANN, "domain_expert", "", "", NOW)
            .await
            .unwrap();
        // Bob's appointment, made from the same last row as Ann's.
        let late = Change::Appoint(Appointment {
            sub: BOB.to_owned(),
            relation: "reviewer".to_owned(),
            label: None,
            email: None,
            appointed_by: JIM.to_owned(),
            appointed_at: NOW,
        });
        assert!(a.store().commit(&late, &first).await.is_err());
        assert!(!a.check(BOB, "review").await.unwrap());
    });
}

#[test]
fn stale_and_declined_requests_go() {
    let a = access(MemoryStore::new());
    run(async {
        a.ask(ANN, "", "a@example.com", NOW).await.unwrap();
        a.ask(BOB, "", "b@example.com", NOW + STALE_REQUEST_SECS)
            .await
            .unwrap();
        assert_eq!(
            a.ask(JIM, "", "jim@example.com", NOW).await,
            Err(AccessError::IsAdmin)
        );
        assert_eq!(a.requests(JIM).await.unwrap().len(), 2, "never the admin");
        assert_eq!(
            a.waiting(JIM, NOW + STALE_REQUEST_SECS + 1).await.unwrap(),
            1,
            "stale ones don't count"
        );
        assert_eq!(
            a.my_request(BOB, NOW + STALE_REQUEST_SECS).await.unwrap(),
            Some(NOW + STALE_REQUEST_SECS)
        );
        assert_eq!(
            a.my_request(ANN, NOW + STALE_REQUEST_SECS + 1)
                .await
                .unwrap(),
            None
        );
        assert_eq!(a.waiting(ANN, NOW).await, Err(AccessError::Forbidden));
        a.prune_requests(NOW + STALE_REQUEST_SECS + 1)
            .await
            .unwrap();
        let left: Vec<_> = a
            .requests(JIM)
            .await
            .unwrap()
            .into_iter()
            .map(|r| r.sub)
            .collect();
        assert_eq!(left, [BOB]);
        a.decline(JIM, BOB).await.unwrap();
        assert_eq!(a.requests(JIM).await.unwrap().len(), 0);
    });
}

#[test]
fn the_chain_finds_an_edited_or_missing_row() {
    let a = appoint_change_remove(MemoryStore::new());
    let history = run(a.history(JIM)).unwrap();

    let mut edited = history[1].clone();
    edited.level_after = Some("domain_expert".to_owned());
    a.store().tamper_with_history(edited);
    let broken = run(a.verify_history()).unwrap().unwrap_err();
    assert_eq!(broken.id, 2);

    let mut missing = history.clone();
    missing.remove(1);
    assert_eq!(
        chain::verify(&HistoryStart::default(), &missing)
            .unwrap_err()
            .id,
        2
    );
    let mut rehashed = history;
    rehashed[0].reason = "changed".to_owned();
    rehashed[0].hash = chain::hash(&rehashed[0]);
    assert_eq!(
        chain::verify(&HistoryStart::default(), &rehashed)
            .unwrap_err()
            .id,
        2,
        "the next row names the old hash"
    );
}

#[test]
fn admins_are_only_the_admin_relation() {
    let schema = Schema::parse(SCHEMA).unwrap();
    let levels = Levels::parse(LEVELS, &schema).unwrap();
    let wrong = Relationship::parse_lines("blue_eel:main#domain_expert@user:auth0|jim").unwrap();
    assert!(Access::new(schema.clone(), levels.clone(), wrong, MemoryStore::new()).is_err());
    let other = Relationship::parse_lines("blue_eel:other#admin@user:auth0|jim").unwrap();
    assert!(Access::new(schema, levels, other, MemoryStore::new()).is_err());
}

#[test]
fn a_tenant_is_a_plain_identifier() {
    for bad in ["", "Blue", "1x", "a-b", "a; DROP TABLE x", "a b"] {
        assert!(Sql::new(bad).is_err(), "{bad}");
    }
    assert!(Sql::new("blue_eel").is_ok());
}

/// The D1 store's statements on SQLite, which D1 runs.
pub(super) struct SqliteStore {
    pub(super) db: Connection,
    pub(super) sql: Sql,
}

impl SqliteStore {
    pub(super) fn new() -> Self {
        Self::with(Sql::new("blue_eel").unwrap())
    }

    pub(super) fn with(sql: Sql) -> Self {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch(&sql.migration()).unwrap();
        db.execute_batch(&sql.migration()).unwrap(); // Twice is fine.
        Self { db, sql }
    }

    fn rows<T>(
        &self,
        (query, values): Statement,
        row: impl Fn(&rusqlite::Row<'_>) -> rusqlite::Result<T>,
    ) -> Result<Vec<T>, StoreError> {
        let mut statement = self.db.prepare(&query).map_err(err)?;
        let rows = statement
            .query_map(params_from_iter(values.iter().map(sqlite)), row)
            .map_err(err)?;
        rows.collect::<Result<_, _>>().map_err(err)
    }

    fn run(&self, (query, values): Statement) -> Result<(), StoreError> {
        self.db
            .execute(&query, params_from_iter(values.iter().map(sqlite)))
            .map_err(err)?;
        Ok(())
    }
}

fn sqlite(value: &Value) -> rusqlite::types::Value {
    match value {
        Value::Text(t) => rusqlite::types::Value::Text(t.clone()),
        Value::Int(n) => rusqlite::types::Value::Integer(i64::try_from(*n).unwrap()),
        Value::Null => rusqlite::types::Value::Null,
    }
}

#[allow(clippy::needless_pass_by_value)]
fn err(e: rusqlite::Error) -> StoreError {
    StoreError(e.to_string())
}

fn int(row: &rusqlite::Row<'_>, i: usize) -> rusqlite::Result<u64> {
    let n: i64 = row.get(i)?;
    u64::try_from(n).map_err(|_| rusqlite::Error::IntegralValueOutOfRange(i, n))
}

/// The tables have a label, an email or both.
fn appointment(row: &rusqlite::Row<'_>) -> rusqlite::Result<Appointment> {
    let called = |column: &str| match row.as_ref().column_index(column) {
        Ok(i) => row.get(i),
        Err(_) => Ok(None),
    };
    Ok(Appointment {
        sub: row.get("sub")?,
        relation: row.get("relation")?,
        label: called("label")?,
        email: called("email")?,
        appointed_by: row.get("appointed_by")?,
        appointed_at: int(row, row.as_ref().column_index("appointed_at")?)?,
    })
}

pub(crate) fn start(row: &rusqlite::Row<'_>) -> rusqlite::Result<HistoryStart> {
    Ok(HistoryStart {
        id: int(row, 0)?,
        hash: row.get(1)?,
    })
}

fn entry(row: &rusqlite::Row<'_>) -> rusqlite::Result<HistoryEntry> {
    Ok(HistoryEntry {
        id: int(row, 0)?,
        at: int(row, 1)?,
        actor_sub: row.get(2)?,
        sub: row.get(3)?,
        level_before: row.get(4)?,
        level_after: row.get(5)?,
        reason: row.get(6)?,
        prev_hash: row.get(7)?,
        hash: row.get(8)?,
    })
}

#[allow(clippy::unused_async_trait_impl)] // rusqlite never waits; the trait is async for D1.
impl AccessStore for SqliteStore {
    fn names(&self) -> Names {
        self.sql.names()
    }

    async fn appointment(&self, sub: &str) -> Result<Option<Appointment>, StoreError> {
        Ok(self
            .rows((self.sql.appointment(), vec![sub.into()]), appointment)?
            .pop())
    }

    async fn appointments(&self) -> Result<Vec<Appointment>, StoreError> {
        self.rows((self.sql.appointments(), vec![]), appointment)
    }

    async fn requests(&self) -> Result<Vec<AccessRequest>, StoreError> {
        self.rows((self.sql.requests(), vec![]), |row| {
            Ok(AccessRequest {
                sub: row.get(0)?,
                name: row.get(1)?,
                email: row.get(2)?,
                requested_at: int(row, 3)?,
            })
        })
    }

    async fn put_request(&self, request: &AccessRequest) -> Result<(), StoreError> {
        self.run(self.sql.put_request(request))
    }

    async fn delete_request(&self, sub: &str) -> Result<(), StoreError> {
        self.run((self.sql.delete_request(), vec![sub.into()]))
    }

    async fn delete_requests_before(&self, cutoff: u64) -> Result<(), StoreError> {
        self.run((self.sql.delete_requests_before(), vec![Value::Int(cutoff)]))
    }

    async fn set_label(&self, sub: &str, label: Option<&str>) -> Result<(), StoreError> {
        self.run((self.sql.set_label(), vec![sub.into(), label.into()]))
    }

    async fn last_entry(&self) -> Result<Option<HistoryEntry>, StoreError> {
        Ok(self.rows((self.sql.last_entry(), vec![]), entry)?.pop())
    }

    async fn history(&self) -> Result<Vec<HistoryEntry>, StoreError> {
        self.rows((self.sql.history(), vec![]), entry)
    }

    async fn history_start(&self) -> Result<HistoryStart, StoreError> {
        let Some(query) = self.sql.history_start() else {
            return Ok(HistoryStart::default());
        };
        let start = self.rows((query, vec![]), start)?.pop();
        Ok(start.unwrap_or_default())
    }

    async fn commit(&self, change: &Change, entry: &HistoryEntry) -> Result<(), StoreError> {
        // As D1 runs a batch: one transaction, all or nothing.
        self.db.execute_batch("BEGIN").map_err(err)?;
        for statement in self.sql.commit(change, entry) {
            if let Err(e) = self.run(statement) {
                self.db.execute_batch("ROLLBACK").map_err(err)?;
                return Err(e);
            }
        }
        self.db.execute_batch("COMMIT").map_err(err)
    }
}

#[test]
fn the_d1_statements_work_on_sqlite() {
    appoint_change_remove(SqliteStore::new());
}

#[test]
fn on_sqlite_a_taken_history_id_undoes_the_batch() {
    let a = access(SqliteStore::new());
    run(async {
        let first = a
            .appoint(JIM, ANN, "domain_expert", "", "", NOW)
            .await
            .unwrap();
        let late = Change::Appoint(Appointment {
            sub: BOB.to_owned(),
            relation: "reviewer".to_owned(),
            label: None,
            email: None,
            appointed_by: JIM.to_owned(),
            appointed_at: NOW,
        });
        assert!(a.store().commit(&late, &first).await.is_err());
        assert!(a.store().appointment(BOB).await.unwrap().is_none());
    });
}

#[test]
fn on_sqlite_the_history_cant_be_edited_or_deleted() {
    let a = appoint_change_remove(SqliteStore::new());
    let db = &a.store().db;
    for statement in [
        "UPDATE blue_eel_access_history SET reason = 'x' WHERE id = 1",
        "DELETE FROM blue_eel_access_history WHERE id = 3",
        "DELETE FROM blue_eel_access_history",
    ] {
        let e = db.execute(statement, []).unwrap_err();
        assert!(e.to_string().contains("append-only"), "{statement}: {e}");
    }
    // Past the triggers, as someone with the database's deploy token could:
    db.execute_batch(
        "DROP TRIGGER blue_eel_access_history_no_update;
         UPDATE blue_eel_access_history SET level_after = 'domain_expert' WHERE id = 3;",
    )
    .unwrap();
    assert_eq!(run(a.verify_history()).unwrap().unwrap_err().id, 3);
}

/// Ends every row of `log`'s history `table` up to `id`, as a product's
/// sweep does: the start first, then the rows.
pub(crate) fn end_up_to(db: &Connection, log: &str, table: &str, id: u64) -> rusqlite::Result<()> {
    db.execute_batch(&format!(
        "BEGIN;
         INSERT INTO blue_eel_history_starts (log, id, hash)
         SELECT '{log}', id, hash FROM {table} WHERE id = {id}
         ON CONFLICT (log) DO UPDATE SET id = excluded.id, hash = excluded.hash;"
    ))?;
    let ended = db.execute(&format!("DELETE FROM {table} WHERE id <= {id}"), []);
    db.execute_batch(if ended.is_ok() { "COMMIT" } else { "ROLLBACK" })?;
    ended.map(|_| ())
}

#[test]
fn a_history_that_ends_goes_on_from_its_start() {
    const TABLE: &str = "blue_eel_access_history";
    // 1970-01-12: three years ago whenever this runs.
    const OLD: u64 = 1_000_000;
    // 2100-01-01: never three years ago.
    const RECENT: u64 = 4_102_444_800;
    let a = access(SqliteStore::with(Sql::new("blue_eel").unwrap().ending()));
    let db = &a.store().db;
    db.execute_batch(&a.store().sql.end_migration()).unwrap();
    db.execute_batch(&a.store().sql.end_migration()).unwrap(); // Twice is fine.
    run(async {
        a.appoint(JIM, ANN, "domain_expert", "", "", OLD)
            .await
            .unwrap();
        a.change_level(JIM, ANN, "reviewer", "", OLD).await.unwrap();
        a.remove(JIM, ANN, "", OLD).await.unwrap();
    });
    let all = run(a.history(JIM)).unwrap();
    assert_eq!(run(a.verify_history()).unwrap(), Ok(()));

    // Rows three years old go only once the start covers them.
    let e = db.execute(&format!("DELETE FROM {TABLE} WHERE id = 1"), []);
    assert!(e.unwrap_err().to_string().contains("three years"));
    end_up_to(db, ACCESS_LOG, TABLE, 1).unwrap();
    assert_eq!(run(a.history(JIM)).unwrap(), all[1..]);
    assert_eq!(run(a.verify_history()).unwrap(), Ok(()));

    // A row taken past the start still breaks the chain.
    let short = &all[2..];
    let start = run(a.store().history_start()).unwrap();
    assert_eq!(chain::verify(&start, short).unwrap_err().id, 2);

    // With every row gone, the next one still goes on from the last.
    let last = all.last().unwrap();
    end_up_to(db, ACCESS_LOG, TABLE, last.id).unwrap();
    assert_eq!(run(a.history(JIM)).unwrap(), []);
    let next = run(a.appoint(JIM, BOB, "domain_expert", "", "", RECENT)).unwrap();
    assert_eq!((next.id, &next.prev_hash), (last.id + 1, &last.hash));
    assert_eq!(run(a.verify_history()).unwrap(), Ok(()));

    // One under three years old stays.
    assert!(end_up_to(db, ACCESS_LOG, TABLE, next.id).is_err());
    assert_eq!(run(a.history(JIM)).unwrap(), [next]);
}
