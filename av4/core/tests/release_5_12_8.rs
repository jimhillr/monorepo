//! What release 5.12.8 added to the database over the v5.8.30 source:
//! its tables, its columns, what they start as, and the invoice words.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use common::new_database;
use rusqlite::Connection;

fn columns(db: &Connection, table: &str) -> Vec<String> {
    let mut statement = db
        .prepare("SELECT name FROM pragma_table_info(?1)")
        .unwrap();
    statement
        .query_map([table], |row| row.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

fn text(db: &Connection, sql: &str) -> String {
    db.query_row(sql, [], |row| row.get(0)).unwrap()
}

fn number(db: &Connection, sql: &str) -> i64 {
    db.query_row(sql, [], |row| row.get(0)).unwrap()
}

#[test]
fn avf_120_inventory_has_the_fourteen_fields_of_5_12_8() {
    let db = new_database();
    assert_eq!(
        columns(&db, "inventory"),
        [
            "catalog_number",
            "description",
            "shade_color_fragrance",
            "size",
            "notes",
            "category",
            "price",
            "qty",
            "storage_location",
            "sold_to_name",
            "sold_to_qty",
            "sold_to_campaign_year",
            "sold_to_campaign_number",
            "delete_flag",
        ]
    );
    assert_eq!(number(&db, "SELECT COUNT(*) FROM inventory"), 0);
}

#[test]
fn avf_120_the_same_item_can_be_in_stock_and_sold() {
    let db = new_database();
    db.execute(
        "INSERT INTO inventory (catalog_number, description, price, qty)
         VALUES ('12345', 'Made-up Hand Cream', 49900, 3)",
        [],
    )
    .unwrap();
    db.execute(
        "INSERT INTO inventory (catalog_number, description, price, sold_to_name,
             sold_to_qty, sold_to_campaign_year, sold_to_campaign_number)
         VALUES ('12345', 'Made-up Hand Cream', 49900, 'Pat Example', 1, 2013, 2)",
        [],
    )
    .unwrap();
    assert_eq!(
        number(
            &db,
            "SELECT SUM(qty) FROM inventory WHERE catalog_number = '12345'"
        ),
        3,
        "the original's inventory table has no key, so one catalog number has many rows"
    );
}

#[test]
fn avf_121_translations_and_run_history_have_their_fields() {
    let db = new_database();
    assert_eq!(
        columns(&db, "translations"),
        ["language", "key", "description", "female", "male"]
    );
    assert_eq!(
        columns(&db, "exe_history"),
        ["run_date", "exe_version", "db_version", "comments"]
    );
    assert_eq!(number(&db, "SELECT COUNT(*) FROM exe_history"), 0);
}

#[test]
fn avf_122_a_new_database_has_the_invoice_words_in_three_languages() {
    let db = new_database();
    let mut statement = db
        .prepare(
            "SELECT language, COUNT(*), MIN(key), MAX(key) FROM translations
             GROUP BY language ORDER BY language",
        )
        .unwrap();
    let languages: Vec<(String, i64, i64, i64)> = statement
        .query_map([], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
        })
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(
        languages,
        [
            ("Custom".to_owned(), 55, 1, 59),
            ("French".to_owned(), 55, 1, 59),
            ("Spanish".to_owned(), 55, 1, 59),
        ]
    );
    assert_eq!(
        number(
            &db,
            "SELECT COUNT(*) FROM translations WHERE key BETWEEN 47 AND 50"
        ),
        0,
        "the original skips keys 47 to 50"
    );
}

#[test]
fn avf_122_the_words_are_the_originals() {
    let db = new_database();
    let word = |language: &str, key: i64| -> (String, String, String) {
        db.query_row(
            "SELECT description, female, male FROM translations
             WHERE language = ?1 AND key = ?2",
            (language, key),
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap()
    };
    let owned = |a: &str, b: &str, c: &str| (a.to_owned(), b.to_owned(), c.to_owned());
    assert_eq!(
        word("Spanish", 44),
        owned("Balance Due", "saldo debido", "")
    );
    assert_eq!(word("Spanish", 1), owned("DateFormat", "mm/dd/yyyy", ""));
    assert_eq!(
        word("French", 45),
        owned("Paid In Full", "Payé en Totalité", "")
    );
    assert_eq!(word("French", 1), owned("DateFormat", "yyyy/mm/dd", ""));
    assert_eq!(
        word("French", 20),
        owned("Customer", "Numéro de la cliente", "Numéro du client"), // spellchecker:disable-line
        "French has a second wording for a man"
    );
    assert_eq!(
        word("Custom", 46),
        owned("Credit Due", "Credit Due", ""),
        "Custom starts as the English words"
    );
    assert_eq!(
        number(
            &db,
            "SELECT COUNT(*) FROM translations
             WHERE language = 'Custom' AND female <> description AND key <> 1"
        ),
        0
    );
}

#[test]
fn avf_123_a_customer_starts_as_f_english_with_no_picture() {
    let db = new_database();
    db.execute(
        "INSERT INTO customers (number, first_name, last_name) VALUES (1, 'Pat', 'Example')",
        [],
    )
    .unwrap();
    assert_eq!(text(&db, "SELECT gender FROM customers"), "F");
    assert_eq!(text(&db, "SELECT language FROM customers"), "English");
    assert_eq!(text(&db, "SELECT picture_url FROM customers"), "No Picture");
}

#[test]
fn avf_124_order_rows_and_products_have_notes_and_a_special_price() {
    let db = new_database();
    for table in ["orders", "products"] {
        let names = columns(&db, table);
        for column in ["notes", "special_price"] {
            assert!(names.contains(&column.to_owned()), "{table}.{column}");
        }
    }
    let orders = columns(&db, "orders");
    for column in ["bo_message_original", "delivered"] {
        assert!(orders.contains(&column.to_owned()), "orders.{column}");
    }
    db.execute(
        "INSERT INTO products (campaign_year, campaign_number, catalog_number)
         VALUES (2013, 2, '12345')",
        [],
    )
    .unwrap();
    assert_eq!(text(&db, "SELECT notes FROM products"), "");
    assert_eq!(number(&db, "SELECT special_price FROM products"), 0);
}

#[test]
fn avf_125_options_start_with_the_points_titles_of_5_12_8() {
    let db = new_database();
    for box_number in 1..=9 {
        assert_eq!(
            text(
                &db,
                &format!("SELECT points_title{box_number} FROM options")
            ),
            format!("Points {box_number}")
        );
    }
    assert_eq!(text(&db, "SELECT rep_state FROM options"), "");
    assert_eq!(text(&db, "SELECT rep_zip FROM options"), "");
    assert_eq!(text(&db, "SELECT rep_country FROM options"), "");
    assert_eq!(
        text(&db, "SELECT baseline_price_update_flag FROM options"),
        "N"
    );
}
