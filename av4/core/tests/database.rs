//! A new database: its tables and what it starts with.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use av4_core::Money;
use av4_core::db;
use common::{m, new_database};

fn names(db: &rusqlite::Connection, sql: &str) -> Vec<String> {
    let mut statement = db.prepare(sql).unwrap();
    statement
        .query_map([], |row| row.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

#[test]
fn avf_001_a_new_database_has_every_legacy_table() {
    let db = new_database();
    let tables = names(
        &db,
        "SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name",
    );
    assert_eq!(
        tables,
        [
            "comments",
            "customers",
            "database_version",
            "dates",
            "earnings",
            "exe_history",
            "expenses",
            "helper_percents",
            "inventory",
            "mileage",
            "notes",
            "options",
            "orders",
            "payments",
            "products",
            "totals",
            "translations",
        ]
    );
}

#[test]
fn avf_001_every_legacy_customer_and_order_field_has_a_column() {
    let db = new_database();
    let customers = names(&db, "SELECT name FROM pragma_table_info('customers')");
    for column in [
        "number",
        "first_name",
        "last_name",
        "zip_code",
        "phone_3",
        "discount_percent",
        "business_helper_number",
        "points9",
        "tax_rate_2",
        "since_date",
        "tax_exempt",
    ] {
        assert!(customers.contains(&column.to_owned()), "customers.{column}");
    }
    assert_eq!(
        customers.len(),
        63,
        "the 66 legacy fields less the three card fields, which come back encrypted"
    );
    let orders = names(&db, "SELECT name FROM pragma_table_info('orders')");
    for column in [
        "catalog_number",
        "quantity",
        "price_quantity",
        "unit_total",
        "internal_flag",
        "backorder_flag",
        "bo_message",
        "discount_applied",
        "savings_message",
    ] {
        assert!(orders.contains(&column.to_owned()), "orders.{column}");
    }
}

#[test]
fn avf_002_money_adds_up_exactly() {
    assert_eq!(m("0.10") + m("0.20"), m("0.30"));
    let mut total = Money::ZERO;
    for _ in 0..1000 {
        total += m("0.01");
    }
    assert_eq!(total, m("10"));
    assert_eq!(m("12.3456").raw(), 123_456);
    assert_eq!(
        Money::parse("12.34567"),
        None,
        "a fifth decimal is not money"
    );
    assert_eq!(Money::parse("twelve"), None);
}

#[test]
fn avf_002_money_is_stored_to_four_decimals() {
    let db = new_database();
    db.execute("UPDATE options SET tax_rate_1 = ?1", [m("8.375").raw()])
        .unwrap();
    let stored: i64 = db
        .query_row("SELECT tax_rate_1 FROM options", [], |row| row.get(0))
        .unwrap();
    assert_eq!(Money::from_raw(stored), m("8.375"));
    assert_eq!(Money::from_raw(stored).shortest(), "8.375");
}

#[test]
fn avf_003_a_new_database_starts_with_the_legacy_options() {
    let db = new_database();
    let text = |column: &str| -> String {
        db.query_row(&format!("SELECT {column} FROM options"), [], |row| {
            row.get(0)
        })
        .unwrap()
    };
    let number = |column: &str| -> i64 {
        db.query_row(&format!("SELECT {column} FROM options"), [], |row| {
            row.get(0)
        })
        .unwrap()
    };
    assert_eq!(number("COUNT(*)"), 1, "one options row");
    assert_eq!(number("current_campaign_year"), 2007);
    assert_eq!(number("current_campaign_number"), 1);
    assert_eq!(text("rep_name"), "My Name");
    assert_eq!(Money::from_raw(number("processing_charge")), m("0.75"));
    assert_eq!(number("tax_rate_1"), 0);
    assert_eq!(text("tax_desc_1"), "TAX1");
    assert_eq!(text("tax_desc_2"), "TAX2");
    assert_eq!(
        text("orders_title1"),
        "* * *   C u s t o m e r   O r d e r   * * *"
    );
    assert_eq!(text("orders_print_sequence"), "PAGECAT");
    assert_eq!(text("thank_you_message"), "Thank You");
    assert_eq!(text("backorder_message"), "** Back Ordered **");
    assert_eq!(text("unavailable_message"), "** Unavailable **");
    assert_eq!(text("substitution_message"), "** Substitution **");
    assert_eq!(text("special_charge_description"), "Special Charge");
    assert_eq!(number("number_past_campaigns_for_product_lookup"), 2);
    assert_eq!(text("prompt_for_lower_price"), "Y");
    assert_eq!(text("show_balance"), "N");
    assert_eq!(number("last_campaign_number_of_year"), 30);
    assert_eq!(text("print_invoice_top_margin"), ".75 Inches");
    assert_eq!(text("paper_type"), "U");
}

#[test]
fn avf_004_a_new_database_has_fixed_and_regular_earnings() {
    let db = new_database();
    let row = |code: &str, column: &str| -> i64 {
        db.query_row(
            &format!("SELECT {column} FROM earnings WHERE type_code = ?1"),
            [code],
            |row| row.get(0),
        )
        .unwrap()
    };
    let codes = names(
        &db,
        "SELECT type_code || ' ' || description FROM earnings ORDER BY type_code",
    );
    assert_eq!(codes, ["F Fixed", "R Regular Items"]);
    assert_eq!(Money::from_raw(row("F", "percent_1")), m("20"));
    assert_eq!(Money::from_raw(row("F", "level_1")), m("999999.99"));
    let levels = [
        "24.99",
        "134.99",
        "269.99",
        "399.99",
        "874.99",
        "1499.99",
        "999999.99",
    ];
    let percents = ["0", "20", "30", "35", "40", "45", "50"];
    for (index, (level, percent)) in levels.iter().zip(percents).enumerate() {
        let n = index + 1;
        assert_eq!(
            Money::from_raw(row("R", &format!("level_{n}"))),
            m(level),
            "level {n}"
        );
        assert_eq!(
            Money::from_raw(row("R", &format!("percent_{n}"))),
            m(percent),
            "percent {n}"
        );
    }
    assert_eq!(row("R", "level_8"), 0);
}

#[test]
fn avf_005_a_year_gets_its_thirty_campaigns_once() {
    let mut db = new_database();
    let count = |db: &rusqlite::Connection, year: u16| -> i64 {
        db.query_row(
            "SELECT COUNT(*) FROM totals WHERE campaign_year = ?1",
            [year],
            |row| row.get(0),
        )
        .unwrap()
    };
    assert_eq!(count(&db, 2007), 30, "made with the database");
    db::ensure_year(&mut db, 2007).unwrap();
    assert_eq!(count(&db, 2007), 30, "not made twice");
    assert_eq!(count(&db, 2008), 0);
    db::ensure_year(&mut db, 2008).unwrap();
    assert_eq!(count(&db, 2008), 30);
    let numbers: (i64, i64) = db
        .query_row(
            "SELECT MIN(campaign_number), MAX(campaign_number) FROM totals",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(numbers, (1, 30));
}

#[test]
fn avf_006_the_database_says_which_layout_it_has() {
    let db = new_database();
    assert_eq!(db::layout_version(&db).unwrap(), 18);
    db::check_layout(&db).unwrap();
    db.execute("UPDATE database_version SET version = 19", [])
        .unwrap();
    let error = db::check_layout(&db).unwrap_err();
    assert_eq!(
        error.to_string(),
        "this database has layout 19, and this version of AV4 reads layout 18"
    );
}

#[test]
fn avf_009_no_column_keeps_card_details_in_the_clear() {
    let db = new_database();
    let columns = names(
        &db,
        "SELECT m.name || '.' || p.name FROM sqlite_master m, pragma_table_info(m.name) p
         WHERE m.type = 'table'",
    );
    assert!(columns.len() > 250, "the check looked at every column");
    for column in &columns {
        let name = column.to_lowercase();
        let about_cards = name.contains("cc_") || name.contains("card") || name.contains("cvv");
        assert!(
            !about_cards || name.ends_with("_sealed"),
            "{column} looks like a place for card details in the clear"
        );
    }
}
