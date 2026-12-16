//! The odds tables on `SQLite`, the engine D1 runs, with the SQL the
//! computing job sends (`bear_down_core::odds`).

use rusqlite::Connection;

use bear_down_core::Team;
use bear_down_core::odds::{Computation, READ_CURRENT_SQL, Row, insert_rows, set_current};

use super::*;

const MIGRATION: &str = include_str!("../../migrations/0002_bear_down_odds.sql");

fn database() -> Connection {
    let db = Connection::open_in_memory().unwrap();
    db.execute_batch(include_str!("../../migrations/0001_bear_down_record.sql"))
        .unwrap();
    db.execute_batch(MIGRATION).unwrap();
    db
}

fn guide(team: &str, key: &str) -> String {
    serde_json::json!({
        "generated_at": "2026-12-14T04:27:37Z",
        "season": 2026,
        "week": 15,
        "model": "2026-12-14",
        "inputs": key,
        "team": team,
        "games": [{ "id": "2026_15_CHI_GB", "why": "Green Bay's loss" }]
    })
    .to_string()
}

fn computation(key: &str) -> Computation {
    let rows = Team::all()
        .map(|team| Row::from_guide(&guide(team.abbr(), key)).unwrap())
        .collect();
    Computation::new(rows).unwrap()
}

fn current(db: &Connection) -> Option<String> {
    db.query_row(READ_CURRENT_SQL, [], |row| row.get(0)).ok()
}

fn count(db: &Connection) -> i64 {
    db.query_row("SELECT COUNT(*) FROM bear_down_odds", [], |row| row.get(0))
        .unwrap()
}

/// What the job sends: the rows, then the current key.
fn publish(db: &Connection, computation: &Computation) {
    db.execute_batch(&insert_rows(computation).unwrap())
        .unwrap();
    db.execute_batch(&set_current(computation.key(), "2026-12-14T05:00:00Z"))
        .unwrap();
}

#[test]
fn the_migration_is_the_tables() {
    assert_eq!(
        MIGRATION,
        migration().unwrap(),
        "regenerate migrations/0002_bear_down_odds.sql from odds::migration()"
    );
}

#[test]
fn the_migration_runs_twice() {
    let db = database();
    db.execute_batch(MIGRATION).unwrap();
}

#[test]
fn a_whole_computation_becomes_current() {
    let db = database();
    assert_eq!(current(&db), None);
    publish(&db, &computation("aaa"));
    assert_eq!(count(&db), 32);
    assert_eq!(current(&db).as_deref(), Some("aaa"));
    let guide: String = db
        .query_row(
            "SELECT guide FROM bear_down_odds WHERE inputs = 'aaa' AND team = 'CHI'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert!(guide.contains("Green Bay's loss"));
    // A new key keeps the old rows and moves the pointer.
    publish(&db, &computation("bbb"));
    assert_eq!(count(&db), 64);
    assert_eq!(current(&db).as_deref(), Some("bbb"));
}

#[test]
fn the_same_key_again_writes_nothing() {
    let db = database();
    publish(&db, &computation("aaa"));
    let set_at = |db: &Connection| -> String {
        db.query_row("SELECT set_at FROM bear_down_odds_current", [], |row| {
            row.get(0)
        })
        .unwrap()
    };
    let first = set_at(&db);
    db.execute_batch(&insert_rows(&computation("aaa")).unwrap())
        .unwrap();
    db.execute_batch(&set_current("aaa", "2026-12-14T09:00:00Z"))
        .unwrap();
    assert_eq!(count(&db), 32);
    assert_eq!(set_at(&db), first);
}

#[test]
fn a_partial_batch_leaves_the_old_key_current_and_a_retry_finishes_it() {
    let db = database();
    publish(&db, &computation("aaa"));
    // Only the first half of the new computation's rows arrive.
    let rows = insert_rows(&computation("bbb")).unwrap();
    let half: String = rows.lines().take(17).collect::<Vec<_>>().join("\n");
    db.execute_batch(&half).unwrap();
    db.execute_batch(&set_current("bbb", "2026-12-14T05:00:00Z"))
        .unwrap();
    assert_eq!(current(&db).as_deref(), Some("aaa"));
    // The retry adds only the missing rows, then the key moves.
    publish(&db, &computation("bbb"));
    assert_eq!(count(&db), 64);
    assert_eq!(current(&db).as_deref(), Some("bbb"));
}

#[test]
fn odds_cant_be_changed_or_removed() {
    let db = database();
    publish(&db, &computation("aaa"));
    let update = db.execute("UPDATE bear_down_odds SET guide = '{}'", []);
    assert!(update.unwrap_err().to_string().contains("append-only"));
    let delete = db.execute("DELETE FROM bear_down_odds", []);
    assert!(delete.unwrap_err().to_string().contains("append-only"));
    let gone = db.execute("DELETE FROM bear_down_odds_current", []);
    assert!(gone.unwrap_err().to_string().contains("only ever replaced"));
    assert_eq!(count(&db), 32);
}

#[test]
fn the_current_key_cant_name_half_a_computation() {
    let db = database();
    publish(&db, &computation("aaa"));
    let by_hand = db.execute(
        "UPDATE bear_down_odds_current SET inputs = 'nope' WHERE slot = 1",
        [],
    );
    assert!(
        by_hand
            .unwrap_err()
            .to_string()
            .contains("whole computation")
    );
    let second = db.execute(
        "INSERT INTO bear_down_odds_current (slot, inputs, set_at) VALUES (2, 'aaa', 'x')",
        [],
    );
    assert!(second.is_err());
    assert_eq!(current(&db).as_deref(), Some("aaa"));
}

#[test]
fn the_triggers_count_every_team() {
    assert_eq!(Team::all().count(), 32, "the triggers in GUARDS say 32");
}

#[test]
fn read_current_guides_sql_returns_all_teams_using_index() {
    let db = database();
    publish(&db, &computation("aaa"));
    publish(&db, &computation("bbb"));

    let mut stmt = db
        .prepare(bear_down_core::odds::READ_CURRENT_GUIDES_SQL)
        .unwrap();
    let rows: Vec<(String, String)> = stmt
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(rows.len(), 32);
    assert!(rows.iter().all(|(_, g)| g.contains("\"inputs\":\"bbb\"")));

    let plan_sql = format!(
        "EXPLAIN QUERY PLAN {}",
        bear_down_core::odds::READ_CURRENT_GUIDES_SQL
    );
    let mut plan_stmt = db.prepare(&plan_sql).unwrap();
    let plans: Vec<String> = plan_stmt
        .query_map([], |row| row.get(3))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    for plan in plans {
        assert!(
            !plan.contains("SCAN"),
            "READ_CURRENT_GUIDES_SQL did a SCAN: {plan}"
        );
    }
}
