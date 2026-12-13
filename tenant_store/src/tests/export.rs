//! Decision 0021 item 5: one tenant's tables and rows out of a dump.

use rusqlite::Connection;

use crate::Tenant;
use crate::export::export;

/// Shaped like `wrangler d1 export`: other tenants, a prefixed table,
/// D1's own migrations table, quotes and semicolons inside values.
const DUMP: &str = r#"PRAGMA defer_foreign_keys=TRUE;
CREATE TABLE d1_migrations(
		id         INTEGER PRIMARY KEY AUTOINCREMENT,
		name       TEXT UNIQUE,
		applied_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP NOT NULL
);
INSERT INTO "d1_migrations" ("id","name","applied_at") VALUES(1,'0001_init.sql','2026-12-13 00:00:00');
CREATE TABLE tenant_usage (
  tenant TEXT NOT NULL,
  day INTEGER NOT NULL,
  rows_written INTEGER NOT NULL,
  budget INTEGER NOT NULL,
  PRIMARY KEY (tenant, day),
  CHECK (rows_written <= budget)
);
INSERT INTO "tenant_usage" ("tenant","day","rows_written","budget") VALUES('blue_eel',20435,4,10000);
INSERT INTO "tenant_usage" ("tenant","day","rows_written","budget") VALUES('bear_down',20435,9,10000);
CREATE TABLE feedback (
  tenant TEXT NOT NULL,
  id TEXT NOT NULL,
  note TEXT,
  PRIMARY KEY (tenant, id)
);
INSERT INTO "feedback" VALUES('blue_eel','a','it''s; great, really');
INSERT INTO "feedback" VALUES('bear_down','a','go bears');
INSERT INTO "feedback" VALUES('blue_eel','b',NULL);
CREATE INDEX feedback_by_note ON feedback (tenant, note);
CREATE TABLE blue_eel_appointments (sub TEXT PRIMARY KEY, relation TEXT NOT NULL);
INSERT INTO "blue_eel_appointments" VALUES('auth0|1','expert');
CREATE TABLE bear_down_appointments (sub TEXT PRIMARY KEY, relation TEXT NOT NULL);
INSERT INTO "bear_down_appointments" VALUES('auth0|2','expert');
CREATE TABLE blue_eel_access_history (id INTEGER PRIMARY KEY, reason TEXT NOT NULL);
CREATE TRIGGER blue_eel_access_history_no_delete
BEFORE DELETE ON blue_eel_access_history
BEGIN SELECT RAISE(ABORT, 'append-only'); END;
"#;

#[test]
fn test_export_keeps_only_the_tenant() {
    let blue = Tenant::new("blue_eel").unwrap();
    let out = export(DUMP, &blue).unwrap();
    assert_eq!(out.tables["feedback"], 2);
    assert_eq!(out.tables["tenant_usage"], 1);
    assert_eq!(out.tables["blue_eel_appointments"], 1);
    assert_eq!(out.tables["blue_eel_access_history"], 0);
    assert_eq!(out.skipped, ["d1_migrations", "bear_down_appointments"]);
    assert!(!out.sql.contains("bear_down"));
    assert!(!out.sql.contains("go bears"));
    assert!(out.sql.contains("feedback_by_note"));

    // The export builds the same tables with the tenant's rows.
    let db = Connection::open_in_memory().unwrap();
    db.execute_batch(&out.sql).unwrap();
    let notes: Vec<Option<String>> = db
        .prepare("SELECT note FROM feedback ORDER BY id")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(notes, [Some("it's; great, really".to_owned()), None]);
    let n: i64 = db
        .query_row("SELECT COUNT(*) FROM tenant_usage", [], |r| r.get(0))
        .unwrap();
    assert_eq!(n, 1);
}

#[test]
fn test_export_of_a_tenant_with_nothing_is_empty() {
    let out = export(DUMP, &Tenant::new("cookbook").unwrap()).unwrap();
    assert_eq!(out.tables["feedback"], 0);
    assert!(!out.sql.contains("INSERT"));
}

#[test]
fn test_an_unreadable_row_stops_the_export() {
    let dump = "CREATE TABLE f (tenant TEXT NOT NULL, id TEXT, PRIMARY KEY (tenant, id));\n\
                INSERT INTO f VALUES(X'00','a');\n";
    assert!(export(dump, &Tenant::new("blue_eel").unwrap()).is_err());
}
