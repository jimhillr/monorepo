//! AVF-009: card details in an imported database are never written
//! unencrypted. Until the new database can keep them encrypted, the
//! import leaves them out and says so.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use av4_import::Note;
use common::import;
use common::made_up::{CARD_VALUES, MadeUp};
use rusqlite::types::ValueRef;

#[test]
fn avf_009_card_details_are_left_out_and_the_person_is_told() {
    for layout in [2, 13, 18] {
        let (db, report) = import(&MadeUp::at(layout));
        assert!(report.notes.contains(&Note::CardDetailsLeftOut(2)));
        let message = Note::CardDetailsLeftOut(2).to_string();
        assert!(message.contains("2 customer(s)"));
        assert!(message.contains("not brought over"));
        assert!(CARD_VALUES.iter().all(|value| !message.contains(value)));

        // Nothing in any table holds a card value.
        let tables: Vec<String> = db
            .prepare("SELECT name FROM sqlite_master WHERE type = 'table'")
            .unwrap()
            .query_map([], |row| row.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        assert!(tables.len() > 10);
        for table in tables {
            let mut select = db.prepare(&format!("SELECT * FROM {table}")).unwrap();
            let columns = select.column_count();
            let mut rows = select.query([]).unwrap();
            while let Some(row) = rows.next().unwrap() {
                for column in 0..columns {
                    if let ValueRef::Text(bytes) = row.get_ref(column).unwrap() {
                        let found = String::from_utf8_lossy(bytes);
                        assert!(CARD_VALUES.iter().all(|value| !found.contains(value)));
                    }
                }
            }
        }
    }
}

#[test]
fn avf_009_a_database_with_no_card_details_gets_no_message() {
    let mut database = MadeUp::at(18);
    let customers = database.table("Customers");
    let card_columns: Vec<usize> = (0..customers.columns.len())
        .filter(|index| customers.columns[*index].0.contains(" CC "))
        .collect();
    assert_eq!(card_columns.len(), 3);
    for row in &mut customers.rows {
        for index in &card_columns {
            row.cells[*index] = common::rows::text("  ");
        }
    }
    let (_, report) = import(&database);
    assert!(report.notes.is_empty());
}
