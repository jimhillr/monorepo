//! AVF-006 and AVF-007: which databases the import refuses, and that
//! a refused import leaves nothing behind.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use av4_import::Error;
use common::made_up::MadeUp;
use common::refused;
use common::rows::{Cell, text};

#[test]
fn avf_006_a_database_from_a_later_version_is_refused() {
    for layout in [14, 18, 19, 99] {
        let mut database = MadeUp::at(13);
        database.state_layout(Some(layout));
        let error = refused(database.bytes());
        assert!(matches!(error, Error::Newer { found } if found == i64::from(layout)));
        let message = error.to_string();
        assert!(
            message.starts_with("Your current database was created with a later version of AV4.")
        );
        assert!(message.contains(&layout.to_string()));
    }
}

#[test]
fn avf_007_a_database_older_than_layout_2_is_refused_with_what_to_do() {
    for layout in [0, 1] {
        let mut database = MadeUp::at(2);
        database.state_layout(Some(layout));
        let error = refused(database.bytes());
        assert!(matches!(error, Error::TooOld { found } if found == i64::from(layout)));
        assert!(
            error
                .to_string()
                .contains("Open the database once in your old AV4")
        );
    }
    let mut no_number = MadeUp::at(2);
    no_number.state_layout(None);
    assert!(matches!(refused(no_number.bytes()), Error::NoLayout));
    let mut no_table = MadeUp::at(2);
    no_table
        .tables
        .retain(|table| table.name != "Database_Version");
    assert!(matches!(refused(no_table.bytes()), Error::NoLayout));
}

#[test]
fn avf_007_a_file_that_cannot_be_read_is_refused() {
    assert!(matches!(refused(b"hello".to_vec()), Error::File(_)));
    let mut older_format = MadeUp::at(5).bytes();
    older_format[0x14] = 0;
    assert!(matches!(refused(older_format), Error::File(_)));
    let whole = MadeUp::at(5).bytes();
    let cut = whole[..whole.len() / 2].to_vec();
    assert!(matches!(refused(cut), Error::File(_)));
    let missing = std::path::Path::new("/nowhere/at/all.AV4DB");
    let mut db = rusqlite::Connection::open_in_memory().unwrap();
    let error = av4_import::import_file(missing, &mut db, &av4_import::Answers::default());
    assert!(matches!(error, Err(Error::Io(_))));
}

#[test]
fn avf_007_a_failed_import_leaves_the_new_database_empty() {
    // Two customers with one number cannot both come in.
    let mut database = MadeUp::at(8);
    database.add("Customers", &[("Customers Number", Cell::Long(1))]);
    let error = refused(database.bytes());
    assert!(matches!(error, Error::Duplicate { table: "customers" }));
    // A column holding what it should not.
    let mut database = MadeUp::at(8);
    database.table("Totals").columns[2].1 = common::jet_file::TEXT;
    database.table("Totals").rows.clear();
    database
        .table("Totals")
        .push(vec![Cell::Long(2006), Cell::Long(5), text("words")]);
    let error = refused(database.bytes());
    assert!(matches!(
        error,
        Error::Column {
            table: "Totals",
            column: "Totals Due"
        }
    ));
    assert!(!error.to_string().contains("words"));
}
