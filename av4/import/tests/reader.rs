//! The reader of the original's file format, against made-up files
//! that hold every shape real files have.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::float_cmp)]

mod common;

use av4_import::jet::{Database, Error};
use av4_import::value::Value;
use common::jet_file::{self, DATE, DOUBLE, JetTable, LONG, MEMO, MONEY, TEXT, YES_NO};
use common::rows::{Cell, Row, State, text};

const COLUMNS: &[(&str, u8)] = &[
    ("Number", LONG),
    ("Name", TEXT),
    ("Amount", MONEY),
    ("Marked", YES_NO),
    ("Reading", DOUBLE),
    ("When", DATE),
    ("Detail", MEMO),
    ("Later Number", LONG),
    ("Later Name", TEXT),
];

fn row(number: i32, name: &str, detail: &str) -> Vec<Cell> {
    vec![
        Cell::Long(number),
        text(name),
        Cell::Money(i64::from(number) * 10_000 + 1),
        Cell::YesNo(number % 2 == 1),
        Cell::Double(f64::from(number) + 0.5),
        Cell::Date(39_000.0 + f64::from(number)),
        text(detail),
        Cell::Long(-number),
        text("later"),
    ]
}

fn read(table: JetTable) -> av4_import::table::Table {
    let name = table.name.clone();
    let database = Database::open(jet_file::build(&[table])).unwrap();
    database.table(&name).unwrap().unwrap()
}

#[test]
fn avf_007_every_kind_of_value_is_read() {
    let mut table = JetTable::new("Things", COLUMNS);
    table.push(row(1, "odd", "short note"));
    table.push(row(2, "even", ""));
    table.push(vec![Cell::Null; COLUMNS.len()]);
    let read = read(table);
    let names: Vec<&str> = read
        .columns
        .iter()
        .map(|column| column.name.as_str())
        .collect();
    assert_eq!(
        names,
        COLUMNS.iter().map(|(name, _)| *name).collect::<Vec<_>>()
    );
    assert_eq!(
        read.rows[0],
        vec![
            Value::Int(1),
            Value::Text("odd".to_owned()),
            Value::Money(10_001),
            Value::Int(-1),
            Value::Real(1.5),
            Value::Date(39_001.0),
            Value::Text("short note".to_owned()),
            Value::Int(-1),
            Value::Text("later".to_owned()),
        ]
    );
    assert_eq!(read.rows[1][1], Value::Text("even".to_owned()));
    assert_eq!(read.rows[1][3], Value::Int(0));
    assert_eq!(read.rows[1][6], Value::Text(String::new()));
    let mut nothing = vec![Value::Null; COLUMNS.len()];
    nothing[3] = Value::Int(0);
    assert_eq!(read.rows[2], nothing);
}

#[test]
fn avf_007_text_beyond_plain_letters_is_read() {
    let mut table = JetTable::new("Things", COLUMNS);
    table.push(row(1, "Zoë’s café", "naïve — façade"));
    let read = read(table);
    assert_eq!(read.rows[0][1], Value::Text("Zoë’s café".to_owned()));
    assert_eq!(read.rows[0][6], Value::Text("naïve — façade".to_owned()));
}

#[test]
fn avf_007_long_text_is_read_wherever_it_is_kept() {
    let on_a_page = "A longer invented note. ".repeat(40);
    let over_pages = "An invented note that goes on and on. ".repeat(400);
    let mut table = JetTable::new("Things", COLUMNS);
    table.push(row(1, "a", &on_a_page));
    table.push(row(2, "b", &over_pages));
    let read = read(table);
    assert_eq!(read.rows[0][6].text(), on_a_page);
    assert_eq!(read.rows[1][6].text(), over_pages);
}

#[test]
fn avf_007_deleted_rows_are_skipped_and_moved_rows_keep_their_place() {
    let mut table = JetTable::new("Things", COLUMNS);
    table.push(row(1, "first", ""));
    table.rows.push(Row {
        cells: row(2, "deleted", ""),
        state: State::Deleted,
    });
    table.rows.push(Row {
        cells: row(3, "moved", ""),
        state: State::Moved,
    });
    table.push(row(4, "last", ""));
    let read = read(table);
    let numbers: Vec<Option<i64>> = read.rows.iter().map(|row| row[0].as_int()).collect();
    assert_eq!(numbers, [Some(1), Some(3), Some(4)]);
    assert_eq!(read.rows[1][1].text(), "moved");
}

#[test]
fn avf_007_a_row_from_before_a_column_was_added_reads_as_empty_there() {
    let mut table = JetTable::new("Things", COLUMNS);
    table.rows.push(Row {
        cells: row(1, "old", "note"),
        state: State::Short(7),
    });
    table.push(row(2, "new", "note"));
    let read = read(table);
    assert_eq!(read.rows[0][6].text(), "note");
    assert_eq!(read.rows[0][7], Value::Null);
    assert_eq!(read.rows[0][8], Value::Null);
    assert_eq!(read.rows[1][7], Value::Int(-2));
}

#[test]
fn avf_007_many_rows_and_many_columns_are_read() {
    // Enough columns for the definition to run over pages, enough rows
    // for several data pages, the page map on its own page, and the
    // definition listing its columns last to first.
    let names: Vec<String> = (0..150)
        .map(|number| format!("An invented column with a long name, number {number}"))
        .collect();
    let columns: Vec<(&str, u8)> = names
        .iter()
        .enumerate()
        .map(|(number, name)| (name.as_str(), if number % 2 == 0 { LONG } else { TEXT }))
        .collect();
    let mut table = JetTable::new("Wide", &columns);
    table.columns_listed_backwards = true;
    table.map_on_its_own_page = true;
    for row in 0..300 {
        table.push(
            (0..150)
                .map(|column| {
                    if column % 2 == 0 {
                        Cell::Long(row * 1000 + column)
                    } else {
                        text(&format!("r{row}c{column}"))
                    }
                })
                .collect(),
        );
    }
    let read = read(table);
    assert_eq!(read.columns.len(), 150);
    assert_eq!(read.columns[149].name, names[149]);
    assert_eq!(read.rows.len(), 300);
    assert_eq!(read.rows[299][148], Value::Int(299_148));
    assert_eq!(read.rows[299][149].text(), "r299c149");
    assert_eq!(read.rows[17][0], Value::Int(17_000));
}

#[test]
fn avf_007_only_tables_people_made_are_listed() {
    let database = Database::open(jet_file::build(&[
        JetTable::new("Customers", COLUMNS),
        JetTable::new("Orders", COLUMNS),
    ]))
    .unwrap();
    assert_eq!(
        database.table_names().collect::<Vec<_>>(),
        ["Customers", "Orders"]
    );
    assert!(database.table("orders").unwrap().is_some());
    assert!(database.table("Payments").unwrap().is_none());
}

#[test]
fn avf_007_a_file_that_is_not_a_database_is_told_apart() {
    let good = jet_file::build(&[JetTable::new("Things", COLUMNS)]);
    assert_eq!(
        Database::open(b"not a database".to_vec()).err(),
        Some(Error::NotADatabase)
    );
    assert_eq!(Database::open(Vec::new()).err(), Some(Error::NotADatabase));
    let mut older = good.clone();
    older[0x14] = 0;
    assert_eq!(Database::open(older).err(), Some(Error::OlderFormat));
    let mut newer = good.clone();
    newer[0x14] = 2;
    assert_eq!(Database::open(newer).err(), Some(Error::NewerFormat));
}

#[test]
fn avf_007_a_damaged_file_is_refused_and_never_crashes_the_reader() {
    let mut table = JetTable::new("Things", COLUMNS);
    for number in 0..40 {
        table.push(row(number, "a name", &"An invented note. ".repeat(30)));
    }
    let good = jet_file::build(&[table]);
    // Cut short anywhere, the file opens or is refused.
    for pages in 0..good.len() / jet_file::PAGE {
        let cut = good[..pages * jet_file::PAGE + 100].to_vec();
        if let Ok(database) = Database::open(cut) {
            let _ = database.table("Things");
        }
    }
    // With any one byte of a row page or a definition changed, too.
    let mut refused = 0;
    for at in (2 * jet_file::PAGE..good.len()).step_by(37) {
        let mut changed = good.clone();
        changed[at] ^= 0xFF;
        match Database::open(changed).and_then(|database| database.table("Things")) {
            Ok(_) => {}
            Err(_) => refused += 1,
        }
    }
    assert!(refused > 0);
    let mut no_catalog = good;
    no_catalog[2 * jet_file::PAGE] = 0x01;
    assert_eq!(Database::open(no_catalog).err(), Some(Error::Damaged));
}
