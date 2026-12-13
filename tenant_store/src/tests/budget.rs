//! Decision 0021 item 4: writes stop at the tenant's daily budget, and a
//! refused write keeps nothing.

use crate::budget::{self, ROWS_WRITTEN_PER_DAY, STORAGE_BYTES};
use crate::{Delete, Error, Insert, Select, Write};

use super::sqlite::{db, rows, scope, write};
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
    let (blue, bear) = (scope("blue_eel"), scope("bear_down"));
    // Each note write charges 2 rows: its own and the usage row.
    write(&mut db, &blue, 7, 6, &[note(1)]).unwrap();
    write(&mut db, &blue, 7, 6, &[note(2)]).unwrap();
    write(&mut db, &blue, 7, 6, &[note(3)]).unwrap();
    let refused = write(&mut db, &blue, 7, 6, &[note(4)]);
    assert_eq!(
        refused,
        Err(Error::OverBudget {
            tenant: "blue_eel".to_owned(),
            budget: 6
        })
    );
    let count = Select::all(&NOTES).count();
    assert_eq!(rows(&db, &blue, &count), ["3"]);
    let used = budget::used(&blue, 7).unwrap();
    assert_eq!(super::sqlite::rows_raw(&db, &used), ["6"]);

    // Another tenant has its own budget, and tomorrow starts again.
    write(&mut db, &bear, 7, 6, &[note(1)]).unwrap();
    write(&mut db, &blue, 8, 6, &[note(4)]).unwrap();
    assert_eq!(rows(&db, &blue, &count), ["4"]);
}

#[test]
fn test_a_batch_is_charged_for_every_change_and_index() {
    let s = scope("blue_eel");
    let feedback: Write = Insert::row(&FEEDBACK)
        .value("id", "a")
        .value("topic", "t")
        .value("created_at", 1)
        .into();
    let batch = crate::WriteBatch::new(
        &s,
        1,
        100,
        &[feedback, note(1), Delete::rows(&NOTES).into()],
    )
    .unwrap();
    // usage 1 + feedback (row and index) 2 + note 1 + delete 1
    assert_eq!(batch.charged, 5);
    assert!(
        batch.statements[0]
            .sql()
            .starts_with("INSERT INTO tenant_usage")
    );
    assert_eq!(batch.statements.len(), 4);
    assert!(crate::WriteBatch::new(&s, 1, 100, &[]).is_err());
}

#[test]
fn test_a_batch_too_big_for_the_budget_is_refused_whole() {
    let mut db = db();
    let s = scope("blue_eel");
    let writes: Vec<Write> = (1..=5).map(note).collect();
    assert!(matches!(
        write(&mut db, &s, 1, 5, &writes),
        Err(Error::OverBudget { .. })
    ));
    assert_eq!(rows(&db, &s, &Select::all(&NOTES).count()), ["0"]);
}

#[test]
fn test_top_up_counts_extra_rows_up_to_the_budget() {
    let mut db = db();
    let s = scope("blue_eel");
    write(&mut db, &s, 1, 10, &[note(1)]).unwrap();
    super::sqlite::run(&db, &budget::top_up(&s, 1, 100).unwrap());
    assert_eq!(
        super::sqlite::rows_raw(&db, &budget::used(&s, 1).unwrap()),
        ["10"]
    );
    assert!(matches!(
        write(&mut db, &s, 1, 10, &[note(2)]),
        Err(Error::OverBudget { .. })
    ));
}

#[test]
fn test_days_are_utc_days() {
    assert_eq!(budget::day(0), 0);
    assert_eq!(budget::day(86_399_999), 0);
    assert_eq!(budget::day(86_400_000), 1);
}

/// The budgets match `standards/radar/limits.toml`, where Jim sets them.
#[test]
fn test_budgets_match_limits_toml() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../standards/radar/limits.toml"
    );
    let text = std::fs::read_to_string(path).unwrap();
    let file: toml::Table = text.parse().unwrap();
    let budget = |key: &str| {
        file["limit"]
            .as_array()
            .unwrap()
            .iter()
            .find(|l| l["key"].as_str() == Some(key))
            .and_then(|l| l.get("budget"))
            .and_then(toml::Value::as_integer)
            .and_then(|n| u64::try_from(n).ok())
            .unwrap_or_else(|| panic!("{key} has no budget in limits.toml"))
    };
    assert_eq!(
        budget("d1_products_rows_written_per_day"),
        ROWS_WRITTEN_PER_DAY
    );
    assert_eq!(budget("d1_products_storage_bytes"), STORAGE_BYTES);
}
