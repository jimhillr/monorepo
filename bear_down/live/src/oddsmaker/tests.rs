//! The `Oddsmaker`'s rules, and its D1 batch run on `SQLite`, the engine
//! D1 runs, against the odds migration.

use rusqlite::types::Value as Sql;
use rusqlite::{Connection, params_from_iter};

use bear_down_core::Team;
use bear_down_core::odds::READ_CURRENT_SQL;
use product_db::{Statement, Value, WriteBatch, budget, check_statement};

use super::*;
use crate::format::{FeedState, FinalCheck};

const KEY: &str = "0123456789abcdef0123456789abcdef";
const NEW_KEY: &str = "fedcba9876543210fedcba9876543210";

fn game(id: &str, state: GameState) -> Game {
    Game {
        id: id.into(),
        state,
        kickoff: "2026-12-20T18:00:00Z".into(),
        away: "GB".into(),
        home: "CHI".into(),
        away_score: 17,
        home_score: 24,
        period: 4,
        clock: String::new(),
        possession: String::new(),
        changed_at: "2026-12-20T21:10:00Z".into(),
        final_check: FinalCheck::Unchecked,
    }
}

fn board(games: Vec<Game>) -> Scoreboard {
    let mut file = Scoreboard::empty(FeedState::Live, "fixture");
    file.games = games;
    file
}

fn ids(list: &[&str]) -> Vec<String> {
    list.iter().map(|id| (*id).to_string()).collect()
}

#[test]
fn the_seat_is_off_unless_named_container() {
    assert_eq!(Seat::named("container"), Seat::Container);
    assert_eq!(Seat::named("off"), Seat::Off);
    assert_eq!(Seat::named(""), Seat::Off);
    assert_eq!(Seat::named("Container"), Seat::Off);
    assert_eq!(Seat::Container.name(), "container");
}

#[test]
fn game_ids_are_nflverse_shaped() {
    assert!(is_game_id("2026_15_GB_CHI"));
    assert!(is_game_id("2026_01_LA_NYJ"));
    assert!(!is_game_id("2026_1_GB_CHI"));
    assert!(!is_game_id("2026_15_gb_CHI"));
    assert!(!is_game_id("2026_15_GB"));
    assert!(!is_game_id("2026_15_GB_CHI_X"));
    assert!(!is_game_id("'; DROP TABLE"));
}

#[test]
fn a_game_turning_final_is_handed_off_once() {
    let before = board(vec![
        game("2026_15_GB_CHI", GameState::InProgress),
        game("2026_15_DAL_PHI", GameState::Final),
        game("2026_15_KC_DEN", GameState::Scheduled),
    ]);
    let after = board(vec![
        game("2026_15_GB_CHI", GameState::Final),
        game("2026_15_DAL_PHI", GameState::Final),
        game("2026_15_KC_DEN", GameState::InProgress),
    ]);
    assert_eq!(finals(Some(&before), &after), ids(&["2026_15_GB_CHI"]));
    // The next poll sees it final already: nothing more.
    assert_eq!(finals(Some(&after), &after), Vec::<String>::new());
}

#[test]
fn the_first_poll_hands_off_nothing() {
    let after = board(vec![game("2026_15_GB_CHI", GameState::Final)]);
    assert_eq!(finals(None, &after), Vec::<String>::new());
}

#[test]
fn a_game_new_to_the_board_or_badly_named_is_not_handed_off() {
    let before = board(vec![game("bad id", GameState::InProgress)]);
    let after = board(vec![
        game("bad id", GameState::Final),
        game("2026_15_GB_CHI", GameState::Final),
    ]);
    assert_eq!(finals(Some(&before), &after), Vec::<String>::new());
}

#[test]
fn pending_keeps_each_game_once_with_its_first_time() {
    let mut pending = Pending::default();
    pending.add(&ids(&["2026_15_GB_CHI", "nope"]), 100);
    pending.add(&ids(&["2026_15_GB_CHI", "2026_15_DAL_PHI"]), 200);
    assert_eq!(pending.games.get("2026_15_GB_CHI"), Some(&100));
    assert_eq!(pending.games.get("2026_15_DAL_PHI"), Some(&200));
    assert_eq!(pending.games.len(), 2);
}

#[test]
fn pending_is_capped() {
    let mut pending = Pending::default();
    let many: Vec<String> = (0..MAX_PENDING + 5)
        .map(|n| format!("{}_{:02}_GB_CHI", 2000 + n / 18, n % 18))
        .collect();
    pending.add(&many, 0);
    assert_eq!(pending.games.len(), MAX_PENDING);
}

#[test]
fn tries_follow_the_steps_from_each_final() {
    let mut pending = Pending::default();
    assert_eq!(pending.next_try(0), None);
    pending.add(&ids(&["2026_15_GB_CHI"]), 1000);
    assert_eq!(pending.next_try(1000), Some(120));
    assert_eq!(pending.next_try(1000 + 120), Some(180));
    assert_eq!(pending.next_try(1000 + 30 * 60), Some(30 * 60));
    assert_eq!(pending.next_try(1000 + 5 * 3600), Some(3600));
    // Past the last step: none, and the game is given up.
    assert_eq!(pending.next_try(1000 + GIVE_UP), None);
    assert_eq!(pending.give_up(1000 + GIVE_UP), 1);
    assert_eq!(pending.games.len(), 0);
}

#[test]
fn a_later_final_gets_its_own_first_steps() {
    let mut pending = Pending::default();
    pending.add(&ids(&["2026_15_GB_CHI"]), 0);
    pending.add(&ids(&["2026_15_DAL_PHI"]), 3000);
    // At 3000 the first game's next step is 3600; the second's is 3120.
    assert_eq!(pending.next_try(3000), Some(120));
    pending.clear(&ids(&["2026_15_DAL_PHI"]));
    assert_eq!(pending.next_try(3000), Some(600));
}

#[test]
fn every_step_is_before_giving_up_and_in_order() {
    assert!(STEPS.windows(2).all(|pair| pair[0] < pair[1]));
    assert!(STEPS.iter().all(|&step| step < GIVE_UP));
}

fn guide(team: &str, key: &str) -> serde_json::Value {
    serde_json::json!({
        "generated_at": "2026-12-21T21:00:00Z",
        "season": 2026,
        "week": 16,
        "model": "2026-12-14",
        "inputs": key,
        "team": team,
        "games": [{ "id": "2026_16_GB_CHI", "why": "Green Bay's loss" }]
    })
}

fn guides(key: &str) -> Vec<serde_json::Value> {
    Team::all().map(|team| guide(team.abbr(), key)).collect()
}

fn ask(current: Option<&str>) -> Ask {
    Ask {
        current: current.map(str::to_owned),
        pending: ids(&["2026_15_GB_CHI", "2026_15_DAL_PHI"]),
    }
}

fn answer(key: &str, guides: Option<Vec<serde_json::Value>>) -> Answer {
    Answer {
        key: key.into(),
        scored: ids(&["2026_15_GB_CHI"]),
        waiting: ids(&["2026_15_DAL_PHI"]),
        guides,
    }
}

#[test]
fn the_containers_answer_shape_reads() {
    let text =
        format!(r#"{{"key":"{KEY}","scored":["2026_15_GB_CHI"],"waiting":[],"guides":null}}"#);
    let read: Answer = serde_json::from_str(&text).unwrap();
    assert_eq!(read.key, KEY);
    assert_eq!(read.guides, None);
    let sent = serde_json::to_string(&ask(None)).unwrap();
    assert_eq!(
        sent,
        r#"{"current":null,"pending":["2026_15_GB_CHI","2026_15_DAL_PHI"]}"#
    );
}

#[test]
fn the_current_key_writes_nothing() {
    assert_eq!(
        check(&ask(Some(KEY)), &answer(KEY, None)),
        Ok(Outcome::Unchanged)
    );
}

#[test]
fn a_new_key_with_its_guides_is_a_computation() {
    let Ok(Outcome::New(computation)) =
        check(&ask(Some(KEY)), &answer(NEW_KEY, Some(guides(NEW_KEY))))
    else {
        panic!("not a new computation");
    };
    assert_eq!(computation.key(), NEW_KEY);
    assert_eq!(computation.rows().len(), 32);
}

#[test]
fn bad_answers_are_refused() {
    let a = ask(Some(KEY));
    assert_eq!(check(&a, &answer("nope", None)), Err(Refusal::BadKey));
    assert_eq!(
        check(&a, &answer(&KEY.to_uppercase(), None)),
        Err(Refusal::BadKey)
    );
    let mut stranger = answer(KEY, None);
    stranger.scored.push("2026_15_KC_DEN".into());
    assert_eq!(check(&a, &stranger), Err(Refusal::NotAsked));
    assert_eq!(check(&a, &answer(NEW_KEY, None)), Err(Refusal::NoGuides));
    // The guides name another key than the answer.
    assert!(matches!(
        check(&a, &answer(NEW_KEY, Some(guides(KEY)))),
        Err(Refusal::OtherKey { .. })
    ));
    // 31 teams.
    let mut short = guides(NEW_KEY);
    short.pop();
    assert!(matches!(
        check(&a, &answer(NEW_KEY, Some(short))),
        Err(Refusal::NotAComputation(_))
    ));
    // A team twice: 33 guides for 32 teams.
    let mut twice = guides(NEW_KEY);
    twice.push(guide(Team::BEARS.abbr(), NEW_KEY));
    assert!(matches!(
        check(&a, &answer(NEW_KEY, Some(twice))),
        Err(Refusal::NotAComputation(_))
    ));
    // Not a guide.
    let mut junk = guides(NEW_KEY);
    junk[3] = serde_json::json!({"hello": "world"});
    assert!(matches!(
        check(&a, &answer(NEW_KEY, Some(junk))),
        Err(Refusal::NotAComputation(_))
    ));
    // Too big.
    let mut big = guides(NEW_KEY);
    big[5]["padding"] = serde_json::Value::String("x".repeat(MAX_GUIDE));
    assert!(matches!(
        check(&a, &answer(NEW_KEY, Some(big))),
        Err(Refusal::TooBig(_))
    ));
}

fn database() -> Connection {
    let db = Connection::open_in_memory().unwrap();
    db.execute_batch(include_str!("../../migrations/0001_bear_down_record.sql"))
        .unwrap();
    db.execute_batch(include_str!("../../migrations/0002_bear_down_odds.sql"))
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

/// Runs `writes` as `ProductDb::write` does: the budget charge, then each
/// change, in one transaction, every statement checked first.
fn write(db: &Connection, writes: &[Write]) -> Result<(), String> {
    let batch =
        WriteBatch::new(1, budget::ROWS_WRITTEN_PER_DAY, writes).map_err(|e| e.to_string())?;
    let tx = db.unchecked_transaction().map_err(|e| e.to_string())?;
    for statement in &batch.statements {
        check_statement(statement).map_err(|e| e.to_string())?;
        tx.execute(statement.sql(), params_from_iter(params(statement)))
            .map_err(|e| e.to_string())?;
    }
    tx.commit().map_err(|e| e.to_string())
}

fn computation(key: &str) -> Computation {
    match check(&ask(None), &answer(key, Some(guides(key)))) {
        Ok(Outcome::New(computation)) => computation,
        other => panic!("{other:?}"),
    }
}

fn current(db: &Connection) -> Option<String> {
    db.query_row(READ_CURRENT_SQL, [], |row| row.get(0)).ok()
}

fn rows(db: &Connection) -> i64 {
    db.query_row("SELECT COUNT(*) FROM bear_down_odds", [], |row| row.get(0))
        .unwrap()
}

#[test]
fn the_batch_writes_a_whole_computation_and_makes_it_current() {
    let db = database();
    write(&db, &writes(&computation(KEY), "2026-12-21T21:00:00Z")).unwrap();
    assert_eq!(rows(&db), 32);
    assert_eq!(current(&db).as_deref(), Some(KEY));
    let (week, model, provisional): (Option<i64>, Option<String>, i64) = db
        .query_row(
            "SELECT week, model, provisional FROM bear_down_odds WHERE team = 'CHI'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    assert_eq!(
        (week, model.as_deref(), provisional),
        (Some(16), Some("2026-12-14"), 0)
    );
    // A newer computation replaces the current key; the old rows stay.
    write(&db, &writes(&computation(NEW_KEY), "2026-12-21T22:00:00Z")).unwrap();
    assert_eq!(rows(&db), 64);
    assert_eq!(current(&db).as_deref(), Some(NEW_KEY));
}

#[test]
fn rows_the_release_step_already_wrote_are_left_alone() {
    let db = database();
    let both = computation(KEY);
    db.execute_batch(&bear_down_core::odds::insert_rows(&both).unwrap())
        .unwrap();
    write(&db, &writes(&both, "2026-12-21T21:00:00Z")).unwrap();
    assert_eq!(rows(&db), 32);
    assert_eq!(current(&db).as_deref(), Some(KEY));
}

#[test]
fn a_partial_batch_leaves_the_old_key_current() {
    let db = database();
    write(&db, &writes(&computation(KEY), "2026-12-21T21:00:00Z")).unwrap();
    let mut partial = writes(&computation(NEW_KEY), "2026-12-21T22:00:00Z");
    partial.remove(0);
    assert!(write(&db, &partial).is_err());
    assert_eq!(rows(&db), 32);
    assert_eq!(current(&db).as_deref(), Some(KEY));
}

#[test]
fn a_season_over_guide_writes_null_week() {
    let db = database();
    let mut list = guides(KEY);
    for guide in &mut list {
        guide["week"] = serde_json::Value::Null;
        guide.as_object_mut().unwrap().remove("model");
    }
    let Ok(Outcome::New(done)) = check(&ask(None), &answer(KEY, Some(list))) else {
        panic!("not a computation");
    };
    write(&db, &writes(&done, "2026-12-21T21:00:00Z")).unwrap();
    let nulls: i64 = db
        .query_row(
            "SELECT COUNT(*) FROM bear_down_odds WHERE week IS NULL AND model IS NULL",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(nulls, 32);
}

#[test]
fn the_container_starts_from_its_named_image_on_standard_4() {
    let mut images = BTreeMap::new();
    images.insert(
        IMAGE.to_owned(),
        "registry.cloudflare.com/acct/jimhillr-bear-down-live@sha256:00".to_owned(),
    );
    images.insert("other".to_owned(), "elsewhere".to_owned());
    let options = start_options(&images).unwrap();
    assert_eq!(
        options,
        serde_json::json!({
            "image": "registry.cloudflare.com/acct/jimhillr-bear-down-live@sha256:00",
            "instance": "standard-4",
            "enableInternet": true,
        })
    );
}

#[test]
fn no_named_image_starts_nothing() {
    let mut images = BTreeMap::new();
    assert!(start_options(&images).is_err());
    images.insert(IMAGE.to_owned(), String::new());
    assert!(start_options(&images).is_err());
    images.insert("other".to_owned(), "elsewhere".to_owned());
    assert!(start_options(&images).unwrap_err().contains("odds"));
}
