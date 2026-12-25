//! Every product's real tables, backed up and restored on `SQLite`.

use std::future::Future;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use rusqlite::Connection;
use rusqlite::types::{Value as Sql, ValueRef};
use serde_json::Value;

use super::export::{Export, Rows, Source, export, parse_raw, raw_body};
use super::*;

/// `SQLite` in memory, answering as D1's API does.
struct Local(Connection);

impl Source for Local {
    async fn read(&self, statements: &[String]) -> Result<Vec<Rows>, String> {
        statements.iter().map(|sql| query(&self.0, sql)).collect()
    }
}

fn query(db: &Connection, sql: &str) -> Result<Rows, String> {
    let mut statement = db.prepare(sql).map_err(|e| format!("{e}: {sql}"))?;
    let width = statement.column_count();
    let rows = statement
        .query_map([], |row| {
            (0..width)
                .map(|i| {
                    Ok(match row.get_ref(i)? {
                        ValueRef::Integer(n) => Value::from(n),
                        ValueRef::Real(n) => Value::from(n),
                        ValueRef::Text(t) => Value::from(String::from_utf8_lossy(t).into_owned()),
                        ValueRef::Null | ValueRef::Blob(_) => Value::Null,
                    })
                })
                .collect::<rusqlite::Result<Vec<_>>>()
        })
        .map_err(|e| e.to_string())?;
    rows.collect::<Result<_, _>>().map_err(|e| e.to_string())
}

/// Nothing here ever waits, so one poll finishes.
fn now<F: Future>(future: F) -> F::Output {
    match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(out) => out,
        Poll::Pending => panic!("the local database never waits"),
    }
}

fn local(sql: &str) -> Local {
    let db = Connection::open_in_memory().unwrap();
    db.execute_batch(sql).unwrap();
    Local(db)
}

fn back_up(db: &Local) -> Export {
    now(export(db, "test")).unwrap()
}

fn text_of(export: &Export) -> String {
    let mut sql = String::new();
    flate2::read::GzDecoder::new(export.gzip.as_slice())
        .read_to_string(&mut sql)
        .unwrap();
    sql
}

fn restore(export: &Export) -> Local {
    let sql = text_of(export);
    assert!(sql.ends_with("-- end of backup\n"));
    // One line can hold several statements only inside a trigger, and no
    // single statement may pass D1's limit.
    for line in sql.lines() {
        assert!(line.len() <= 100_000, "a statement of {} bytes", line.len());
    }
    local(&sql)
}

/// Everything in a database: its schema and every value with its type.
fn contents(db: &Local) -> Vec<(String, Rows)> {
    let names = query(
        &db.0,
        "SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name",
    )
    .unwrap();
    let mut out = vec![(
        "schema".to_owned(),
        query(
            &db.0,
            "SELECT type, name, sql FROM sqlite_master ORDER BY type, name",
        )
        .unwrap(),
    )];
    for name in names {
        let name = name[0].as_str().unwrap();
        let columns = query(
            &db.0,
            &format!("SELECT name FROM pragma_table_info('{name}')"),
        )
        .unwrap()
        .iter()
        .map(|c| format!("quote(\"{}\")", c[0].as_str().unwrap()))
        .collect::<Vec<_>>()
        .join(", ");
        let rows = query(
            &db.0,
            &format!("SELECT {columns} FROM \"{name}\" ORDER BY 1, 2"),
        )
        .or_else(|_| {
            query(
                &db.0,
                &format!("SELECT {columns} FROM \"{name}\" ORDER BY 1"),
            )
        });
        out.push((name.to_owned(), rows.unwrap()));
    }
    out
}

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Every Worker folder that binds a D1 database, with its database's name.
/// A trial's throwaway databases (`s1`) hold nothing to keep.
fn worker_databases() -> Vec<(PathBuf, String)> {
    fn walk(dir: &Path, depth: usize, out: &mut Vec<(PathBuf, String)>) {
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            if path.is_dir() {
                let skip = ["target", "node_modules", "build", "dist"].contains(&name.as_str());
                if depth < 3 && !skip && !name.starts_with('.') {
                    walk(&path, depth + 1, out);
                }
            } else if name == "wrangler.toml" {
                let toml = std::fs::read_to_string(&path).unwrap();
                out.extend(
                    toml.lines()
                        .filter_map(|l| l.strip_prefix("database_name = \""))
                        .map(|l| (dir.to_owned(), l.trim_end_matches('"').to_owned())),
                );
            }
        }
    }
    let mut out = Vec::new();
    walk(&repo(), 0, &mut out);
    out.retain(|(_, name)| !name.starts_with("jhr-db-s1-"));
    out.sort();
    out
}

/// A Worker's migrations, on an empty database.
fn migrated(worker: &Path) -> Local {
    let mut files: Vec<_> = std::fs::read_dir(worker.join("migrations"))
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .collect();
    files.sort();
    let db = local(
        "CREATE TABLE d1_migrations(id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT UNIQUE, \
         applied_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP NOT NULL);",
    );
    for file in files {
        db.0.execute_batch(&std::fs::read_to_string(&file).unwrap())
            .unwrap();
        db.0.execute(
            "INSERT INTO d1_migrations(name) VALUES(?1)",
            [file.file_name().unwrap().to_string_lossy()],
        )
        .unwrap();
    }
    db
}

/// Puts three rows of awkward values in every table that takes them, and
/// says how many tables did. Nobody has asked to be deleted: that has its
/// own test.
fn seed(db: &Local) -> usize {
    let tables = query(
        &db.0,
        "SELECT name FROM sqlite_master WHERE type = 'table' \
         AND name NOT LIKE 'sqlite%' AND name NOT IN ('d1_migrations', 'product_db_deletions')",
    )
    .unwrap();
    let mut seeded = 0;
    for table in &tables {
        let table = table[0].as_str().unwrap();
        let columns = query(
            &db.0,
            &format!("SELECT name, type FROM pragma_table_info('{table}')"),
        )
        .unwrap();
        for n in 1..=3i64 {
            let values: Vec<Sql> = columns
                .iter()
                .map(|c| match (c[0].as_str().unwrap(), c[1].as_str().unwrap()) {
                    ("deleted_at", _) => Sql::Null,
                    ("budget", _) => Sql::Integer(1 << 60),
                    (_, "INTEGER") => Sql::Integer(n + (1 << 55)),
                    (_, "BLOB") => Sql::Blob(vec![0, 0xFF, u8::try_from(n).unwrap()]),
                    (_, "REAL") => Sql::Real(0.1 * f64::from(u8::try_from(n).unwrap())),
                    _ => Sql::Text(format!("it's {n};\n-- é 🐻 \"x\"")),
                })
                .collect();
            let marks = vec!["?"; values.len()].join(",");
            let sql = format!("INSERT INTO \"{table}\" VALUES({marks})");
            if db
                .0
                .execute(&sql, rusqlite::params_from_iter(values))
                .is_ok()
                && n == 1
            {
                seeded += 1;
            }
        }
    }
    seeded
}

/// Each product's database, built from its own migrations, comes back the
/// same: schema, triggers, counters and every value.
#[test]
fn every_product_database_restores_exactly() {
    let found = worker_databases();
    assert!(found.len() >= 6, "{found:?}");
    for (worker, name) in found {
        let db = migrated(&worker);
        assert!(seed(&db) > 0, "{name}: no table took a row");
        let export = back_up(&db);
        assert!(export.one_moment, "{name}");
        assert_eq!(export.left_out, BTreeMap::new(), "{name}");
        assert_eq!(contents(&restore(&export)), contents(&db), "{name}");
    }
}

/// The names the Workers bind are production, so each is backed up.
#[test]
fn every_worker_database_is_backed_up() {
    for (_, name) in worker_databases() {
        assert!(is_production(&name), "{name}");
    }
    for name in [
        "jhr-db-p2-1c5nk0j4",
        "jhr-db-s1-1c5nk0j4",
        "jhr-db-d1-1c5nk0j4",
    ] {
        assert!(!is_production(name), "{name}");
    }
}

/// PRIV-401 on Blue Eel's real tables: nothing of a deleted account is in
/// the file but the fingerprint a restore needs and the record of consent.
#[test]
fn a_deleted_account_is_left_out() {
    let db = migrated(&repo().join("sparkhill/blue_eel_manage_worker"));
    db.0.execute_batch(
        "INSERT INTO product_db_deletions(id, owner, owner_hash, requested_at, erase_at)
           VALUES('r1', 'auth0|gone', 'hash-of-gone', 5, 9);
         INSERT INTO blue_eel_adult_seen(sub, email, seen_at, warned_at, deleted_at)
           VALUES('auth0|gone', 'gone@example.com', 1, 0, 5), ('auth0|here', 'here@example.com', 1, 0, NULL);
         INSERT INTO blue_eel_parked_access(id, sub, row)
           VALUES('p1', 'auth0|gone', '{\"email\":\"gone@example.com\"}');",
    )
    .unwrap();
    let export = back_up(&db);
    let sql = text_of(&export);
    assert!(!sql.contains("auth0|gone") && !sql.contains("gone@example.com"));
    assert!(sql.contains("hash-of-gone") && sql.contains("here@example.com"));
    assert_eq!(export.left_out["blue_eel_adult_seen"], 1);
    assert_eq!(export.left_out["blue_eel_parked_access"], 1);
    assert_eq!(export.rows["product_db_deletions"], 1);
    restore(&export);
}

/// Every soft-deleted table in Blue Eel is one the rules above cover.
#[test]
fn every_table_with_deleted_at_leaves_deleted_rows_out() {
    let db = migrated(&repo().join("sparkhill/blue_eel_manage_worker"));
    let tables = query(
        &db.0,
        "SELECT m.name FROM sqlite_master m JOIN pragma_table_info(m.name) c \
         WHERE m.type = 'table' AND c.name = 'deleted_at'",
    )
    .unwrap();
    assert!(tables.len() >= 11, "{tables:?}");
    seed(&db);
    for table in &tables {
        let table = table[0].as_str().unwrap();
        db.0.execute(&format!("UPDATE \"{table}\" SET deleted_at = 1"), [])
            .unwrap();
    }
    let export = back_up(&db);
    for table in &tables {
        assert_eq!(export.rows[table[0].as_str().unwrap()], 0, "{table:?}");
    }
}

/// A 1 MB form and a long state file are past D1's 100 KB statement limit.
#[test]
fn long_values_come_back_whole() {
    let db = local("CREATE TABLE t(a TEXT, b BLOB, c TEXT, n INTEGER);");
    let blob: Vec<u8> = (0..1_000_003u32).map(|i| (i % 251) as u8).collect();
    let long = "é'🐻\n".repeat(60_000);
    db.0.execute(
        "INSERT INTO t VALUES(?1, ?2, ?3, 7), ('short', NULL, 'x', -1)",
        rusqlite::params![long, blob, long],
    )
    .unwrap();
    let back = restore(&back_up(&db));
    assert_eq!(contents(&back), contents(&db));
}

/// Past one answer's size a table is read in pages, gaps in its row IDs and
/// all.
#[test]
fn a_big_table_is_read_in_pages() {
    let db = local(
        "CREATE TABLE small(a TEXT); INSERT INTO small VALUES('x');
         CREATE TABLE big(id INTEGER PRIMARY KEY, a TEXT);
         WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 3000)
         INSERT INTO big SELECT i * 3 - 5000, hex(zeroblob(1000 + i % 700)) FROM n;
         CREATE TABLE last(a TEXT); INSERT INTO last VALUES('y');",
    );
    let export = back_up(&db);
    assert!(!export.one_moment);
    assert_eq!(export.rows["big"], 3000);
    assert_eq!(contents(&restore(&export)), contents(&db));
}

/// A database whose answers lose the last row of every table read.
struct Short(Local);

impl Source for Short {
    async fn read(&self, statements: &[String]) -> Result<Vec<Rows>, String> {
        let mut answers = self.0.read(statements).await?;
        for (sql, rows) in statements.iter().zip(&mut answers) {
            if sql.contains("quote(\"a\")") && sql.contains("ORDER BY rowid") {
                rows.pop();
            }
        }
        Ok(answers)
    }
}

/// A short answer fails the backup, for a table read whole and for one read
/// in pages.
#[test]
fn missing_rows_fail_the_backup() {
    let small = "CREATE TABLE t(a TEXT); INSERT INTO t VALUES('x'), ('y'), ('z');";
    let error = now(export(&Short(local(small)), "t")).unwrap_err();
    assert_eq!(error, "t: 2 rows came back of 3");
    let big = "CREATE TABLE t(a TEXT);
         WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 3000)
         INSERT INTO t SELECT hex(zeroblob(1000)) FROM n;";
    let error = now(export(&Short(local(big)), "t")).unwrap_err();
    assert!(error.contains("rows came back of"), "{error}");
}

/// Rows written between two reads are no fault: each read is held to the
/// count from its own transaction.
#[test]
fn a_live_table_may_grow_between_reads() {
    struct Growing(Local);
    impl Source for Growing {
        async fn read(&self, statements: &[String]) -> Result<Vec<Rows>, String> {
            let answers = self.0.read(statements).await?;
            self.0.0.execute("INSERT INTO t VALUES('new')", []).unwrap();
            Ok(answers)
        }
    }
    let db = Growing(local("CREATE TABLE t(a TEXT); INSERT INTO t VALUES('x');"));
    // The schema and the measure were read first, so two rows are new.
    assert_eq!(now(export(&db, "test")).unwrap().rows["t"], 3);
}

/// What can't be written exactly fails the backup instead of thinning it.
#[test]
fn a_backup_that_would_not_be_whole_fails() {
    let zero = local("CREATE TABLE t(a TEXT); INSERT INTO t VALUES('a' || char(0) || 'b');");
    assert!(now(export(&zero, "t")).unwrap_err().contains("zero byte"));
    let empty = local("");
    assert!(now(export(&empty, "t")).unwrap_err().contains("no tables"));
    let search = local("CREATE VIRTUAL TABLE t USING fts5(a);");
    assert!(now(export(&search, "t")).unwrap_err().contains("virtual"));
}

#[test]
fn reads_the_api_answers() {
    let sql = ["SELECT 1".to_owned(), "SELECT 2".to_owned()];
    assert_eq!(
        raw_body(&sql),
        r#"{"batch":[{"sql":"SELECT 1"},{"sql":"SELECT 2"}]}"#
    );
    let good = r#"{"success":true,"result":[
        {"success":true,"results":{"columns":["a"],"rows":[["x"]]}},
        {"success":true,"results":{"columns":["a"],"rows":[]}}]}"#;
    assert_eq!(
        parse_raw(good, 2).unwrap(),
        vec![vec![vec![Value::from("x")]], vec![]]
    );
    assert!(parse_raw(good, 1).is_err(), "a missing answer is an error");
    assert!(parse_raw(r#"{"success":true,"result":[{}]}"#, 1).is_err());
    assert!(parse_raw(r#"{"success":true}"#, 1).is_err());
    assert!(parse_raw("<html>", 1).is_err());
    let refused = parse_raw(r#"{"success":false,"errors":[{"code":10000}]}"#, 1);
    assert!(refused.unwrap_err().contains("10000"));

    let list = r#"{"success":true,"result":[{"name":"jimhillr-pane","uuid":"a-1"}],
        "result_info":{"total_count":1}}"#;
    assert_eq!(parse_databases(list).unwrap()[0].name, "jimhillr-pane");
    for bad in [
        r#"{"success":true,"result":[{"name":"a","uuid":"1"}],"result_info":{"total_count":2}}"#,
        r#"{"success":true,"result":[{"name":"../a","uuid":"1"}]}"#,
        r#"{"success":true}"#,
        r#"{"success":false,"errors":[]}"#,
        "<html>",
    ] {
        assert!(parse_databases(bad).is_err(), "{bad}");
    }
}

#[test]
fn sundays_also_keep_a_weekly_copy() {
    // 2026-12-27 is a Sunday.
    let sunday = 1_798_329_600_000;
    assert!(is_sunday(sunday) && is_sunday(sunday + 86_399_999));
    assert!(!is_sunday(sunday - 1) && !is_sunday(sunday + 86_400_000));
    assert_eq!(
        object_stems("db", "2026-12-27T08:10:03.123Z", true),
        [
            "daily/db/2026-12-27T08-10-03-123Z",
            "weekly/db/2026-12-27T08-10-03-123Z"
        ]
    );
    assert_eq!(object_stems("db", "2026-12-28T08:10:03Z", false).len(), 1);
}

#[test]
fn the_report_is_red_when_any_database_has_no_copy() {
    let db = local("CREATE TABLE t(a TEXT); INSERT INTO t VALUES('x');");
    let export = back_up(&db);
    let manifest = Manifest::new("db", "2026-12-27T08:10:03Z", &export);
    assert_eq!(manifest.sha256.len(), 64);
    let good = DatabaseResult::done(&manifest, vec!["daily/db/x.sql.gz".into()]);
    let bad = DatabaseResult::failed("other", "HTTP 500".into());
    let report = |databases| BackupReport::new("t".into(), databases, Vec::new());
    assert_eq!(report(vec![good.clone()]).status, Status::Green);
    assert_eq!(report(vec![good.clone(), bad]).status, Status::Red);
    assert_eq!(report(Vec::new()).status, Status::Red);
    let mut big = good;
    big.bytes = STORAGE_BUDGET_BYTES / 80;
    let report = report(vec![big]);
    assert_eq!(report.status, Status::Yellow);
    assert!(report.summary().contains("1 of 1 databases"));
    let failed = BackupReport::failed("t".into(), "no token".into());
    assert_eq!(
        (failed.status, failed.error.as_str()),
        (Status::Red, "no token")
    );
}

/// The bucket's own rules delete each copy when this file says, and within
/// the year Blue Eel's notices promise.
#[test]
fn the_bucket_keeps_copies_as_long_as_we_say() {
    const { assert!(WEEKLY_DAYS < 365 && DAILY_DAYS < WEEKLY_DAYS) };
    let script = include_str!("../../../../standards/scripts/free-tiers.sh");
    let bucket = include_str!("../../wrangler.toml")
        .split("binding = \"BACKUPS\"\nbucket_name = \"")
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .unwrap();
    assert!(script.contains(&format!("R2_BACKUPS=\"{bucket}\"")));
    assert!(script.contains(&format!("BACKUP_DAILY_DAYS={DAILY_DAYS}")));
    assert!(script.contains(&format!("BACKUP_WEEKLY_DAYS={WEEKLY_DAYS}")));
}
