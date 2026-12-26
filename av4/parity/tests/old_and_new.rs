//! One database, in the original's file format and in the port's, read
//! by the dump. The original's file is a made-up one from the import
//! crate's tests; the port's is that same file imported.

#[path = "../../import/tests/common/mod.rs"]
mod common;

use std::collections::BTreeSet;

use av4_import::Answers;
use av4_parity::dump::{self, Dump, NULL};
use rusqlite::Connection;

/// The made-up database of the import tests as the original's file and
/// as the port's, both dumped.
fn both() -> (Dump, Dump) {
    let folder = tempfile::tempdir().unwrap();
    let made_up = common::made_up::MadeUp::at(13);
    let old_path = folder.path().join("old.av4db");
    std::fs::write(&old_path, made_up.bytes()).unwrap();
    let new_path = folder.path().join("new.av4db");
    let mut db = Connection::open(&new_path).unwrap();
    av4_import::import_bytes(made_up.bytes(), &mut db, &Answers::default()).unwrap();
    drop(db);
    (
        dump::read(&old_path).unwrap(),
        dump::read(&new_path).unwrap(),
    )
}

/// The tables both programs keep rows in.
fn shared(old: &Dump) -> impl Iterator<Item = (&String, &Vec<Vec<String>>)> {
    old.iter()
        .filter(|(table, _)| !["database_version", "report_scratch"].contains(&table.as_str()))
}

#[test]
fn the_originals_tables_come_out_under_the_ports_names_with_every_row() {
    let (old, new) = both();
    assert!(old.contains_key("customers") && old.contains_key("orders"));
    for (table, rows) in shared(&old) {
        let there = new
            .get(table)
            .unwrap_or_else(|| panic!("{table} is not in the port's dump"));
        assert_eq!(rows.len(), there.len(), "{table}");
    }
}

#[test]
fn every_value_the_original_stored_reads_the_same_from_the_ports_file() {
    let (old, new) = both();
    let mut checked = 0;
    // The import rewrites Products as it goes (it folds the baseline
    // rows in), so that table is not the same rows on purpose.
    for (table, rows) in shared(&old).filter(|(table, _)| *table != "products") {
        let there: BTreeSet<&String> = new[table].iter().flatten().collect();
        for field in rows.iter().flatten() {
            if field.ends_with(&format!("={NULL}")) {
                // The import fills what the original left empty; a run
                // of the port itself is what shows how it stores those.
                continue;
            }
            assert!(
                there.contains(field),
                "{table}: {field} is not in the port's file"
            );
            checked += 1;
        }
    }
    assert!(checked > 50, "only {checked} values were compared");
}

#[test]
fn card_columns_are_in_neither_dump() {
    let (old, new) = both();
    for field in old.values().chain(new.values()).flatten().flatten() {
        let heading = field.split('=').next().unwrap().to_lowercase();
        assert!(
            !heading.contains("cc_") && !heading.contains(" cc ") && !heading.contains("card"),
            "{heading}"
        );
    }
}
