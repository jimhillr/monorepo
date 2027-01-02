//! The map from the original's columns to the new database's.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeSet;

use av4_import::columns::{CARD_COLUMNS, TABLES};

/// The columns a new database has, table by table.
fn sqlite_columns(table: &str) -> BTreeSet<String> {
    let mut db = rusqlite::Connection::open_in_memory().unwrap();
    av4_core::db::create(&mut db, 2007).unwrap();
    db.prepare(&format!("SELECT name FROM pragma_table_info('{table}')"))
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

#[test]
fn avf_007_every_mapped_column_is_in_the_new_database() {
    for map in TABLES {
        let known = sqlite_columns(map.sqlite);
        assert!(!known.is_empty(), "{} is a table", map.sqlite);
        for (legacy, sqlite, _) in map.columns {
            assert!(
                known.contains(*sqlite),
                "{legacy} goes to a column that exists"
            );
        }
    }
}

#[test]
fn avf_007_every_column_of_layout_18_is_mapped() {
    assert_eq!(av4_core::db::LAYOUT_VERSION, av4_import::layout::NEWEST);
    for map in TABLES {
        let mapped: BTreeSet<String> = map
            .columns
            .iter()
            .map(|(_, sqlite, _)| (*sqlite).to_owned())
            .collect();
        assert_eq!(mapped, sqlite_columns(map.sqlite), "{}", map.sqlite);
    }
}

#[test]
fn avf_009_no_card_column_is_mapped() {
    for map in TABLES {
        for (legacy, _, _) in map.columns {
            assert!(!CARD_COLUMNS.contains(legacy));
            assert!(!legacy.contains(" CC "));
        }
    }
}
