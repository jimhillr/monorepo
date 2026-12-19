//! Decision 0021 item 4: writes stop at the product's daily budget, and a
//! refused write keeps nothing.

use crate::budget::{self, ROWS_WRITTEN_PER_DAY};
use crate::{Delete, Error, Insert, Select, Write, WriteBatch};

use super::sqlite::{db, rows, rows_of, run, write};
use super::tables::{FEEDBACK, NOTES};

fn note(id: i64) -> Write {
    Insert::row(&NOTES)
        .value("id", id)
        .value("body", "b")
        .value("score", 1.0)
        .into()
}

#[test]
fn test_writes_stop_at_the_budget_and_keep_nothing() {
    let mut db = db();
    // Each note write charges 2 rows: its own and the usage row.
    write(&mut db, 7, 6, &[note(1)]).unwrap();
    write(&mut db, 7, 6, &[note(2)]).unwrap();
    write(&mut db, 7, 6, &[note(3)]).unwrap();
    assert_eq!(
        write(&mut db, 7, 6, &[note(4)]),
        Err(Error::OverBudget { budget: 6 })
    );
    let count = Select::all(&NOTES).count();
    assert_eq!(rows(&db, &count), ["3"]);
    assert_eq!(rows_of(&db, &budget::used(7).unwrap()), ["6"]);

    // Tomorrow starts again.
    write(&mut db, 8, 6, &[note(4)]).unwrap();
    assert_eq!(rows(&db, &count), ["4"]);
}

#[test]
fn test_a_batch_is_charged_for_every_change_and_index() {
    let feedback: Write = Insert::row(&FEEDBACK)
        .value("id", "a")
        .value("topic", "t")
        .value("created_at", 1)
        .into();
    let batch = WriteBatch::new(1, 100, &[feedback, note(1), Delete::rows(&NOTES).into()]).unwrap();
    // usage 1 + feedback (row and index) 2 + note 1 + delete 1
    assert_eq!(batch.charged, 5);
    assert!(
        batch.statements[0]
            .sql()
            .starts_with("INSERT INTO product_db_usage")
    );
    assert_eq!(batch.statements.len(), 4);
    assert!(WriteBatch::new(1, 100, &[]).is_err());
}

#[test]
fn test_a_batch_too_big_for_the_budget_is_refused_whole() {
    let mut db = db();
    let writes: Vec<Write> = (1..=5).map(note).collect();
    assert!(matches!(
        write(&mut db, 1, 5, &writes),
        Err(Error::OverBudget { .. })
    ));
    assert_eq!(rows(&db, &Select::all(&NOTES).count()), ["0"]);
}

#[test]
fn test_top_up_counts_extra_rows_up_to_the_budget() {
    let mut db = db();
    write(&mut db, 1, 10, &[note(1)]).unwrap();
    run(&db, &budget::top_up(1, 100).unwrap());
    assert_eq!(rows_of(&db, &budget::used(1).unwrap()), ["10"]);
    assert!(matches!(
        write(&mut db, 1, 10, &[note(2)]),
        Err(Error::OverBudget { .. })
    ));
}

#[test]
fn test_days_are_utc_days() {
    assert_eq!(budget::day(0), 0);
    assert_eq!(budget::day(86_399_999), 0);
    assert_eq!(budget::day(86_400_000), 1);
}

/// The budget matches `standards/radar/limits.toml`, where Jim sets it.
#[test]
#[expect(
    clippy::disallowed_methods,
    reason = "reads standards/radar/limits.toml to compare the budget"
)]
fn test_budget_matches_limits_toml() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../standards/radar/limits.toml"
    );
    let text = std::fs::read_to_string(path).unwrap();
    let file: toml::Table = text.parse().unwrap();
    let budget = file["limit"]
        .as_array()
        .unwrap()
        .iter()
        .find(|l| l["key"].as_str() == Some("d1_product_rows_written_per_day"))
        .and_then(|l| l.get("budget"))
        .and_then(toml::Value::as_integer)
        .and_then(|n| u64::try_from(n).ok());
    assert_eq!(budget, Some(ROWS_WRITTEN_PER_DAY));
}
