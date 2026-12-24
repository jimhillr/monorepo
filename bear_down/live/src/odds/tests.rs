//! The odds tables on `SQLite`, the engine D1 runs, with the SQL the
//! computing job sends (`bear_down_core::odds`).

use rusqlite::Connection;

use bear_down_core::Team;
use bear_down_core::odds::{Computation, READ_CURRENT_SQL, Row, insert_rows, set_current};

use super::*;

const MIGRATION: &str = include_str!("../../migrations/0002_bear_down_odds.sql");

const PROVISIONAL_MIGRATION: &str =
    include_str!("../../migrations/0004_bear_down_odds_provisional.sql");
const BOUNDED_MIGRATION: &str = include_str!("../../migrations/0006_bear_down_odds_bounded.sql");

/// The odds tables before `0006`, when nothing removed a row.
fn unbounded_database() -> Connection {
    let db = Connection::open_in_memory().unwrap();
    db.execute_batch(include_str!("../../migrations/0001_bear_down_record.sql"))
        .unwrap();
    db.execute_batch(MIGRATION).unwrap();
    db.execute_batch(PROVISIONAL_MIGRATION).unwrap();
    db
}

fn database() -> Connection {
    let db = unbounded_database();
    db.execute_batch(BOUNDED_MIGRATION).unwrap();
    db
}

fn guide(team: &str, key: &str) -> String {
    guide_at(team, key, "2026-12-14T04:27:37Z")
}

fn guide_at(team: &str, key: &str, at: &str) -> String {
    serde_json::json!({
        "generated_at": at,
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

/// Computation `n` of a season, one an hour: key `k<n>`.
fn nth(n: u32) -> Computation {
    let at = format!("2026-12-{:02}T{:02}:00:00Z", 1 + n / 24, n % 24);
    let rows = Team::all()
        .map(|team| Row::from_guide(&guide_at(team.abbr(), &format!("k{n:03}"), &at)).unwrap())
        .collect();
    Computation::new(rows).unwrap()
}

/// The keys the table holds, in order.
fn keys(db: &Connection) -> Vec<String> {
    db.prepare("SELECT DISTINCT inputs FROM bear_down_odds ORDER BY inputs")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

fn names(numbers: std::ops::Range<u32>) -> Vec<String> {
    numbers.map(|n| format!("k{n:03}")).collect()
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
fn odds_cant_be_changed_and_the_ones_being_served_cant_be_removed() {
    let db = database();
    publish(&db, &computation("aaa"));
    let update = db.execute("UPDATE bear_down_odds SET guide = '{}'", []);
    assert!(update.unwrap_err().to_string().contains("append-only"));
    let delete = db.execute("DELETE FROM bear_down_odds", []);
    assert!(delete.unwrap_err().to_string().contains("being served"));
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

/// Runs a `product_db::Select` against SQLite the way `ProductDb` runs it on D1.
fn to_rusqlite(value: &product_db::Value) -> rusqlite::types::Value {
    match value {
        product_db::Value::Text(s) => rusqlite::types::Value::Text(s.clone()),
        product_db::Value::Int(n) => rusqlite::types::Value::Integer(*n),
        product_db::Value::Real(n) => rusqlite::types::Value::Real(*n),
        product_db::Value::Null => rusqlite::types::Value::Null,
    }
}

fn query_current(db: &Connection) -> Option<String> {
    let stmt = product_db::Statement::select(&current_key()).unwrap();
    product_db::check_statement(&stmt).unwrap();
    let params: Vec<_> = stmt.values().iter().map(to_rusqlite).collect();
    let mut prepared = db.prepare(stmt.sql()).unwrap();
    let mut rows = prepared.query(rusqlite::params_from_iter(params)).unwrap();
    rows.next().unwrap().map(|r| r.get(0).unwrap())
}

fn query_guide(db: &Connection, inputs: &str, team: Team) -> Option<GuideRow> {
    let stmt = product_db::Statement::select(&guide_query(inputs, team)).unwrap();
    product_db::check_statement(&stmt).unwrap();
    let params: Vec<_> = stmt.values().iter().map(to_rusqlite).collect();
    let mut prepared = db.prepare(stmt.sql()).unwrap();
    let mut rows = prepared.query(rusqlite::params_from_iter(params)).unwrap();
    rows.next().unwrap().map(|r| GuideRow {
        inputs: r.get(0).unwrap(),
        provisional: r.get(1).unwrap(),
        guide: r.get(2).unwrap(),
    })
}

fn explain(db: &Connection, select: &product_db::Select) -> Vec<String> {
    let stmt = product_db::Statement::select(select).unwrap();
    let params: Vec<_> = stmt.values().iter().map(to_rusqlite).collect();
    let sql = format!("EXPLAIN QUERY PLAN {}", stmt.sql());
    let mut prepared = db.prepare(&sql).unwrap();
    prepared
        .query_map(rusqlite::params_from_iter(params), |r| {
            r.get::<_, String>(3)
        })
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

#[test]
fn api_queries_read_current_and_past_guides() {
    let db = database();
    assert_eq!(query_current(&db), None);
    publish(&db, &computation("aaa"));
    publish(&db, &computation("bbb"));

    assert_eq!(query_current(&db).as_deref(), Some("bbb"));
    let current_bears = query_guide(&db, "bbb", Team::BEARS).unwrap();
    assert_eq!(current_bears.inputs, "bbb");
    assert_eq!(current_bears.provisional, 0);
    assert!(current_bears.guide.contains("\"inputs\":\"bbb\""));

    // Past computation stays readable by its key.
    let past_bears = query_guide(&db, "aaa", Team::BEARS).unwrap();
    assert_eq!(past_bears.inputs, "aaa");
    assert!(past_bears.guide.contains("\"inputs\":\"aaa\""));

    // Missing key returns None.
    assert_eq!(query_guide(&db, "missing", Team::BEARS), None);
}

#[test]
fn provisional_rows_are_never_served() {
    let db = database();
    let mut rows = computation("prov1").rows().to_vec();
    for row in &mut rows {
        row.provisional = true;
    }
    let prov = Computation::new(rows).unwrap();
    publish(&db, &prov);

    // Even when current points at a provisional computation, guide_query
    // refuses to return it (decision 0019 point 5).
    assert_eq!(query_current(&db).as_deref(), Some("prov1"));
    assert_eq!(query_guide(&db, "prov1", Team::BEARS), None);
    assert_eq!(
        non_provisional(GuideRow {
            inputs: "prov1".into(),
            provisional: 1,
            guide: "{}".into(),
        }),
        None
    );
    assert!(
        non_provisional(GuideRow {
            inputs: "aaa".into(),
            provisional: 0,
            guide: "{}".into(),
        })
        .is_some()
    );
}

#[test]
fn queries_use_indexes_never_full_table_scan() {
    let db = database();
    for plan in explain(&db, &current_key()) {
        assert!(!plan.contains("SCAN"), "current_key did a SCAN: {plan}");
    }
    for plan in explain(&db, &guide_query("aaa", Team::BEARS)) {
        assert!(!plan.contains("SCAN"), "guide_query did a SCAN: {plan}");
    }
}

#[test]
fn etag_formatting_and_matching() {
    assert_eq!(etag("abc123"), "\"abc123\"");
    assert!(etag_matches(Some("\"abc123\""), "abc123"));
    assert!(etag_matches(Some("W/\"abc123\""), "abc123"));
    assert!(etag_matches(Some("\"other\", \"abc123\""), "abc123"));
    assert!(etag_matches(Some("*"), "abc123"));
    assert!(!etag_matches(Some("\"other\""), "abc123"));
    assert!(!etag_matches(Some("abc123"), "abc123"));
    assert!(!etag_matches(None, "abc123"));
}

#[test]
fn the_provisional_migration_is_its_table() {
    assert_eq!(
        PROVISIONAL_MIGRATION,
        provisional_migration().unwrap(),
        "regenerate migrations/0004_bear_down_odds_provisional.sql from odds::provisional_migration()"
    );
    database().execute_batch(PROVISIONAL_MIGRATION).unwrap();
}

fn provisional_computation(key: &str) -> Computation {
    let mut rows = computation(key).rows().to_vec();
    for row in &mut rows {
        row.provisional = true;
    }
    Computation::new(rows).unwrap()
}

fn set_provisional(db: &Connection, key: &str, at: &str) -> rusqlite::Result<usize> {
    db.execute(
        "INSERT INTO bear_down_odds_provisional (slot, inputs, set_at) VALUES (1, ?1, ?2) ON CONFLICT (slot) DO UPDATE SET inputs = excluded.inputs, set_at = excluded.set_at",
        [key, at],
    )
}

#[test]
fn the_provisional_pointer_names_only_a_whole_provisional_computation() {
    let db = database();
    publish(&db, &computation("aaa"));
    // An ordinary computation can't be named provisional.
    assert!(set_provisional(&db, "aaa", "2026-12-14T06:00:00Z").is_err());
    // Nor half a provisional one.
    let rows = insert_rows(&provisional_computation("ppp")).unwrap();
    let half: String = rows.lines().take(17).collect::<Vec<_>>().join("\n");
    db.execute_batch(&half).unwrap();
    assert!(set_provisional(&db, "ppp", "2026-12-14T06:00:00Z").is_err());
    db.execute_batch(&rows).unwrap();
    assert_eq!(set_provisional(&db, "ppp", "2026-12-14T06:00:00Z"), Ok(1));
    assert!(
        db.execute("DELETE FROM bear_down_odds_provisional", [])
            .is_err()
    );
}

fn pointer_at(inputs: &str, set_at: &str) -> Pointer {
    Pointer {
        inputs: inputs.into(),
        set_at: set_at.into(),
    }
}

#[test]
fn the_site_sees_provisional_odds_only_until_a_newer_current_key() {
    let current = Some(pointer_at("aaa", "2026-12-20T18:00:00Z"));
    let provisional = Some(pointer_at("ppp", "2026-12-20T21:15:00Z"));
    assert_eq!(
        site_pick(current.clone(), provisional.clone()),
        Some(("ppp".into(), true))
    );
    // nflverse's final made a new current key after it: that wins.
    let newer = Some(pointer_at("bbb", "2026-12-20T22:40:00Z"));
    assert_eq!(
        site_pick(newer, provisional.clone()),
        Some(("bbb".into(), false))
    );
    assert_eq!(
        site_pick(current.clone(), None),
        Some(("aaa".into(), false))
    );
    assert_eq!(site_pick(None, provisional), Some(("ppp".into(), true)));
    assert_eq!(site_pick(None, None), None);
    // An unreadable time keeps the current key.
    assert_eq!(
        site_pick(current, Some(pointer_at("ppp", "soon"))),
        Some(("aaa".into(), false))
    );
}

fn query_site_guide(db: &Connection, inputs: &str, provisional: bool) -> Option<GuideRow> {
    let stmt =
        product_db::Statement::select(&site_guide_query(inputs, Team::BEARS, provisional)).unwrap();
    let params: Vec<_> = stmt.values().iter().map(to_rusqlite).collect();
    let mut prepared = db.prepare(stmt.sql()).unwrap();
    let mut rows = prepared
        .query_map(rusqlite::params_from_iter(params), |r| {
            Ok(GuideRow {
                inputs: r.get(0)?,
                provisional: r.get(1)?,
                guide: r.get(2)?,
            })
        })
        .unwrap();
    rows.next().map(Result::unwrap)
}

#[test]
fn site_queries_read_the_kind_of_row_asked_for_without_a_scan() {
    let db = database();
    publish(&db, &computation("aaa"));
    db.execute_batch(&insert_rows(&provisional_computation("ppp")).unwrap())
        .unwrap();
    assert_eq!(
        query_site_guide(&db, "ppp", true).map(|row| row.provisional),
        Some(1)
    );
    assert_eq!(query_site_guide(&db, "ppp", false), None);
    assert_eq!(
        query_site_guide(&db, "aaa", false).map(|row| row.provisional),
        Some(0)
    );
    assert_eq!(query_site_guide(&db, "aaa", true), None);
    // The monetized-bound read never answers the provisional rows.
    assert_eq!(query_guide(&db, "ppp", Team::BEARS), None);
    for select in [
        pointer(&CURRENT),
        pointer(&PROVISIONAL),
        site_guide_query("ppp", Team::BEARS, true),
    ] {
        for plan in explain(&db, &select) {
            assert!(!plan.contains("SCAN"), "a site query did a SCAN: {plan}");
        }
    }
}

#[test]
fn the_bounded_migration_is_its_triggers() {
    assert_eq!(
        BOUNDED_MIGRATION,
        bounded_migration(),
        "regenerate migrations/0006_bear_down_odds_bounded.sql from odds::bounded_migration()"
    );
    database().execute_batch(BOUNDED_MIGRATION).unwrap();
}

#[test]
fn the_table_never_holds_more_than_the_newest_computations() {
    let db = database();
    for n in 0..KEEP * 3 {
        publish(&db, &nth(n));
        assert!(keys(&db).len() <= KEEP as usize, "after computation {n}");
    }
    // Every one kept is whole, and they are the newest.
    assert_eq!(keys(&db), names(KEEP * 2..KEEP * 3));
    assert_eq!(count(&db), i64::from(KEEP) * 32);
}

#[test]
fn the_migration_removes_the_backlog_and_nothing_being_served() {
    let db = unbounded_database();
    for n in 0..71 {
        publish(&db, &nth(n));
    }
    // An old provisional computation, and a current key gone back to an old
    // one (a betting line that moved and moved back).
    let mut rows = provisional_computation("ppp").rows().to_vec();
    for row in &mut rows {
        row.computed_at = "2026-11-30T00:00:00Z".to_owned();
    }
    let provisional = Computation::new(rows).unwrap();
    db.execute_batch(&insert_rows(&provisional).unwrap())
        .unwrap();
    set_provisional(&db, "ppp", "2026-12-14T06:00:00Z").unwrap();
    db.execute_batch(&set_current("k003", "2026-12-24T05:00:00Z"))
        .unwrap();
    let served = query_guide(&db, "k003", Team::BEARS);
    assert_eq!(keys(&db).len(), 72);

    db.execute_batch(BOUNDED_MIGRATION).unwrap();

    let mut left = vec!["k003".to_owned()];
    left.extend(names(71 - KEEP..71));
    left.push("ppp".to_owned());
    assert_eq!(keys(&db), left);
    assert_eq!(count(&db), i64::from(KEEP + 2) * 32);
    assert_eq!(current(&db).as_deref(), Some("k003"));
    assert_eq!(query_guide(&db, "k003", Team::BEARS), served);
    assert!(query_site_guide(&db, "ppp", true).is_some());

    // Once something newer is served, the old current one goes.
    publish(&db, &nth(71));
    assert!(!keys(&db).contains(&"k003".to_owned()));
    assert_eq!(keys(&db).len(), KEEP as usize + 1);
}

#[test]
fn a_provisional_computation_trims_too() {
    let db = database();
    for n in 0..KEEP {
        publish(&db, &nth(n));
    }
    // Rows alone remove nothing: only naming a whole computation does.
    db.execute_batch(&insert_rows(&nth(KEEP)).unwrap()).unwrap();
    assert_eq!(keys(&db).len(), KEEP as usize + 1);
    let mut rows = nth(KEEP + 1).rows().to_vec();
    for row in &mut rows {
        row.provisional = true;
    }
    let provisional = Computation::new(rows).unwrap();
    db.execute_batch(&insert_rows(&provisional).unwrap())
        .unwrap();
    set_provisional(&db, provisional.key(), "2026-12-24T06:00:00Z").unwrap();
    assert_eq!(keys(&db), names(2..KEEP + 2));
}

#[test]
fn half_a_computation_waiting_for_its_retry_is_kept() {
    let db = database();
    for n in 0..KEEP {
        publish(&db, &nth(n));
    }
    let next = nth(KEEP);
    let half: String = insert_rows(&next)
        .unwrap()
        .lines()
        .take(17)
        .collect::<Vec<_>>()
        .join("\n");
    db.execute_batch(&half).unwrap();
    // Another computation lands before the retry.
    publish(&db, &nth(KEEP + 1));
    publish(&db, &next);
    assert_eq!(current(&db).as_deref(), Some(next.key()));
}

#[test]
fn a_computation_removed_and_made_again_is_whole_and_current() {
    let db = database();
    for n in 0..=KEEP {
        publish(&db, &nth(n));
    }
    assert!(!keys(&db).contains(&"k000".to_owned()));
    // The same inputs again, computed now.
    let rows = Team::all()
        .map(|team| {
            Row::from_guide(&guide_at(team.abbr(), "k000", "2026-12-24T07:00:00Z")).unwrap()
        })
        .collect();
    publish(&db, &Computation::new(rows).unwrap());
    assert_eq!(current(&db).as_deref(), Some("k000"));
    assert_eq!(keys(&db).len(), KEEP as usize);
}
