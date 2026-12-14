//! The record table on `SQLite`, the engine D1 runs, through the same
//! `product_db` statements the Worker sends.

use rusqlite::types::Value as Sql;
use rusqlite::{Connection, params_from_iter};

use bear_down_core::Team;
use bear_down_core::record::{Entry, from_guides, parse_lines};
use product_db::{Statement, Value, Write, WriteBatch, budget, check_statement};

use super::*;

fn database() -> Connection {
    let db = Connection::open_in_memory().unwrap();
    db.execute_batch(include_str!("../../migrations/0001_bear_down_record.sql"))
        .unwrap();
    db
}

fn params(statement: &Statement) -> Vec<Sql> {
    statement
        .values()
        .iter()
        .map(|v| match v {
            Value::Text(t) => Sql::Text(t.clone()),
            Value::Int(n) => Sql::Integer(*n),
            Value::Real(n) => Sql::Real(*n),
            Value::Null => Sql::Null,
        })
        .collect()
}

/// Writes `entry` as the Worker does: the budget charge, then the row, in
/// one transaction.
fn save(db: &Connection, entry: &Entry) -> Result<(), String> {
    let writes: Vec<Write> = vec![insert(entry)?.into()];
    let batch =
        WriteBatch::new(1, budget::ROWS_WRITTEN_PER_DAY, &writes).map_err(|e| e.to_string())?;
    let tx = db.unchecked_transaction().map_err(|e| e.to_string())?;
    for statement in &batch.statements {
        check_statement(statement).map_err(|e| e.to_string())?;
        tx.execute(statement.sql(), params_from_iter(params(statement)))
            .map_err(|e| e.to_string())?;
    }
    tx.commit().map_err(|e| e.to_string())
}

/// What the deploy reads, with [`READ_SQL`].
fn read(db: &Connection) -> Vec<String> {
    let mut prepared = db.prepare(READ_SQL).unwrap();
    prepared
        .query_map([], |row| row.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

/// The first text column of every row `query` matches.
fn texts(db: &Connection, query: &Select) -> Vec<String> {
    let statement = Statement::select(query).unwrap();
    check_statement(&statement).unwrap();
    let mut prepared = db.prepare(statement.sql()).unwrap();
    prepared
        .query_map(params_from_iter(params(&statement)), |row| row.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

fn guide(team: &str, generated_at: &str) -> String {
    serde_json::json!({
        "generated_at": generated_at,
        "season": 2026,
        "week": 15,
        "model": "2026-12-05",
        "team": team,
        "focus": { "odds": { "playoffs": 0.5, "champion": 0.03 } },
        "games": [{ "id": "2026_15_CHI_GB", "away": "CHI", "home": "GB", "home_win_probability": 0.6 }]
    })
    .to_string()
}

fn entry(generated_at: &str) -> Entry {
    let guides: Vec<String> = Team::all()
        .map(|team| guide(team.abbr(), generated_at))
        .collect();
    from_guides(&guides, Some("abc".into())).unwrap().unwrap()
}

#[test]
fn the_migration_is_the_tables() {
    assert_eq!(
        include_str!("../../migrations/0001_bear_down_record.sql"),
        migration().unwrap(),
        "regenerate migrations/0001_bear_down_record.sql from record::migration()"
    );
}

#[test]
fn builds_are_kept_once_and_read_oldest_first() {
    let db = database();
    let late = entry("2026-12-13T21:15:00Z");
    let early = entry("2026-12-13T06:00:00Z");
    save(&db, &late).unwrap();
    save(&db, &early).unwrap();
    // The same build again is refused by the key, never a second row.
    assert!(save(&db, &early).is_err());
    assert_eq!(
        texts(&db, &recorded("2026-12-13T06:00:00Z")),
        ["2026-12-13T06:00:00Z"]
    );
    assert_eq!(texts(&db, &recorded("2026-12-14T06:00:00Z")).len(), 0);
    let lines = read(&db).join("\n");
    assert_eq!(parse_lines(&lines), Ok(vec![early, late]));
}

#[test]
fn a_recorded_build_cant_be_changed_or_removed() {
    let db = database();
    save(&db, &entry("2026-12-13T06:00:00Z")).unwrap();
    let update = db.execute("UPDATE bear_down_record SET entry = '{}'", []);
    assert!(update.unwrap_err().to_string().contains("append-only"));
    let delete = db.execute("DELETE FROM bear_down_record", []);
    assert!(delete.unwrap_err().to_string().contains("append-only"));
    assert_eq!(read(&db).len(), 1);
}

#[test]
fn the_recorder_reads_the_site_only_for_a_new_build() {
    let bears = guide("CHI", "2026-12-13T06:00:00Z");
    assert_eq!(step(None, None), Step::Unreadable);
    assert_eq!(step(Some("<html>"), None), Step::Unreadable);
    assert_eq!(
        step(Some(&bears), None),
        Step::New("2026-12-13T06:00:00Z".into())
    );
    assert_eq!(step(Some(&bears), Some("2026-12-13T06:00:00Z")), Step::Same);
    assert_eq!(
        step(Some(&bears), Some("2026-12-12T06:00:00Z")),
        Step::New("2026-12-13T06:00:00Z".into())
    );
}

#[test]
fn the_deploy_reads_the_record_as_the_table_keeps_it() {
    let release = include_str!("../../../cloudflare/mise.toml");
    assert!(
        release.contains(&format!("--command \"{READ_SQL}\"")),
        "bear_down/cloudflare/mise.toml should read the record with record::READ_SQL"
    );
}
