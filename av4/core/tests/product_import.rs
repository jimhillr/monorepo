//! Importing a product file (AVF-073).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use av4_core::Money;
use av4_core::order::{OrderInput, OrderRules, build, save};
use av4_core::products::BASELINE;
use av4_core::products::catalog_number::{with_dash, without_dash};
use av4_core::products::import::{
    Counts, Dash, FileProduct, Refused, assigned_campaign, import, respell,
};
use common::{
    baseline_product, campaign, item, m, new_database, placement, product, product_in,
    stock_catalog,
};

/// A made-up product file row with a regular price above its price.
fn row(number: u16, catalog_number: &str, description: &str, price: &str) -> FileProduct {
    FileProduct {
        product: product(number, catalog_number, description, price),
        reg_price: Some(m(price) + m("2.00")),
        notes: None,
        special_price: None,
    }
}

fn count(db: &rusqlite::Connection, table: &str) -> i64 {
    db.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
        row.get(0)
    })
    .unwrap()
}

#[test]
fn avf_073_a_number_is_spelled_with_or_without_its_dash() {
    assert_eq!(with_dash("123456"), "123-456");
    assert_eq!(with_dash(" 123-456 "), "123-456");
    assert_eq!(with_dash("12-34"), "1234");
    assert_eq!(with_dash("12'34\"56"), "123-456");
    assert_eq!(without_dash("123-456"), "123456");
    assert_eq!(without_dash(" 12-34 "), "1234");
}

#[test]
fn avf_073_new_products_are_added_to_their_campaign() {
    let db = new_database();
    let file = [
        row(6, "123456", "Night Cream", "8.99"),
        row(6, "222-222", "Lip Balm", "1.99"),
        row(7, "123456", "Night Cream", "7.99"),
    ];

    let counts = import(&db, &file, Dash::Keep, None).unwrap();

    assert_eq!(
        counts,
        Counts {
            processed: 3,
            added: 3,
            updated: 0
        }
    );
    let cream = product_in(&db, 6, "123-456").unwrap();
    assert_eq!(cream.description, "Night Cream");
    assert_eq!(cream.last_price, m("8.99"));
    assert_eq!(cream.reg_price, m("10.99"));
    assert_eq!(product_in(&db, 7, "123-456").unwrap().last_price, m("7.99"));
    assert_eq!(product_in(&db, 6, "222-222").unwrap().page, "012");
}

#[test]
fn avf_073_numbers_can_be_kept_without_dashes() {
    let db = new_database();
    import(
        &db,
        &[row(6, "123-456", "Night Cream", "8.99")],
        Dash::Remove,
        None,
    )
    .unwrap();
    assert_eq!(
        product_in(&db, 6, "123456").unwrap().catalog_number,
        "123456"
    );
    assert_eq!(product_in(&db, 6, "123-456"), None);
}

#[test]
fn avf_073_a_known_product_is_updated_and_keeps_its_stock() {
    let db = new_database();
    let mut known = product(6, "123-456", "Night Creme", "9.49");
    known.quantity_on_hand = 2;
    stock_catalog(&db, &[known]);
    let mut from_file = row(6, "123456", "Night Cream", "8.99");
    from_file.product.quantity_on_hand = 50;

    let counts = import(&db, &[from_file], Dash::Keep, None).unwrap();

    assert_eq!(
        counts,
        Counts {
            processed: 1,
            added: 0,
            updated: 1
        }
    );
    let updated = product_in(&db, 6, "123-456").unwrap();
    assert_eq!(updated.description, "Night Cream");
    assert_eq!(updated.last_price, m("8.99"));
    // The stock was the representative's own count, now on the baseline.
    let stock: i64 = db
        .query_row("SELECT SUM(quantity_on_hand) FROM products", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(stock, 2);
    assert_eq!(product_in(&db, 0, "123-456").unwrap().quantity_on_hand, 2);
}

#[test]
fn avf_073_the_files_baseline_products_are_left_out() {
    let db = new_database();
    let mut baseline_row = row(6, "999-999", "Sample", "1.00");
    baseline_row.product.campaign = BASELINE;
    let counts = import(
        &db,
        &[baseline_row, row(6, "123-456", "Night Cream", "8.99")],
        Dash::Keep,
        None,
    )
    .unwrap();
    assert_eq!(counts.processed, 1);
    assert_eq!(product_in(&db, 0, "999-999"), None);
}

#[test]
fn avf_073_the_baseline_catalog_follows_the_import() {
    let db = new_database();
    stock_catalog(&db, &[baseline_product("222-222", "Lip Balm", "3.00", 0)]);
    let file = [
        row(6, "123-456", "Night Cream", "8.99"),
        row(7, "123-456", "Night Cream Plus", "9.99"),
        row(6, "222-222", "Lip Balm, tinted", "1.99"),
    ];

    import(&db, &file, Dash::Keep, None).unwrap();

    // New to the baseline: added at the regular price of the first
    // campaign that has it, then the newest campaign has the last word.
    let cream = product_in(&db, 0, "123-456").unwrap();
    assert_eq!(cream.reg_price, m("11.99"));
    assert_eq!(cream.last_price, m("11.99"));
    assert_eq!(cream.description, "Night Cream Plus");
    // Already in the baseline: takes the regular price and the words.
    let balm = product_in(&db, 0, "222-222").unwrap();
    assert_eq!(balm.reg_price, m("3.99"));
    assert_eq!(balm.last_price, m("3.99"));
    assert_eq!(balm.description, "Lip Balm, tinted");
    let marked: i64 = db
        .query_row(
            "SELECT COUNT(*) FROM products WHERE baseline_update <> 'N'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(marked, 0);
}

#[test]
fn avf_073_a_baseline_product_with_stock_keeps_its_words() {
    let db = new_database();
    stock_catalog(
        &db,
        &[baseline_product("123-456", "Night Creme", "3.00", 5)],
    );
    import(
        &db,
        &[row(6, "123-456", "Night Cream", "8.99")],
        Dash::Keep,
        None,
    )
    .unwrap();
    let baseline = product_in(&db, 0, "123-456").unwrap();
    assert_eq!(baseline.description, "Night Creme");
    assert_eq!(baseline.quantity_on_hand, 5);
    assert_eq!(baseline.reg_price, m("10.99"));
}

#[test]
fn avf_073_an_old_file_without_campaigns_goes_into_the_one_typed() {
    let db = new_database();
    let mut old = row(1, "123456", "Night Cream", "8.99");
    old.product.campaign = BASELINE;
    old.reg_price = None;
    let into = assigned_campaign(2007, 9).unwrap();

    let counts = import(&db, &[old], Dash::Keep, Some(into)).unwrap();

    assert_eq!(counts.added, 1);
    let added = product_in(&db, 9, "123-456").unwrap();
    assert_eq!(added.last_price, m("8.99"));
    assert_eq!(added.reg_price, Money::ZERO);
}

#[test]
fn avf_073_the_campaign_typed_for_an_old_file_is_checked() {
    assert_eq!(assigned_campaign(2007, 9), Ok(campaign(9)));
    assert_eq!(assigned_campaign(1999, 9), Err(Refused::Year));
    assert_eq!(assigned_campaign(2100, 9), Err(Refused::Year));
    assert_eq!(assigned_campaign(2007, 0), Err(Refused::Number));
    assert_eq!(assigned_campaign(2007, 31), Err(Refused::Number));
    assert_eq!(
        Refused::Year.to_string(),
        "Invalid Campaign Year, Import Cancelled."
    );
}

#[test]
fn avf_073_the_whole_product_list_takes_the_chosen_spelling() {
    let db = new_database();
    stock_catalog(
        &db,
        &[
            product(5, "123456", "Night Cream", "8.99"),
            product(5, "222-222", "Lip Balm", "1.99"),
            product(5, "222222", "Lip Balm, old", "1.49"),
            product(5, "AB-12", "Gift Bag", "3.00"),
        ],
    );

    respell(&db, Dash::Keep).unwrap();

    let respelled = product_in(&db, 5, "123-456").unwrap();
    assert_eq!(respelled.catalog_number, "123-456");
    // The original rewrote the row without its regular price.
    assert_eq!(respelled.reg_price, Money::ZERO);
    // Two products came to one number: the one already spelled so stays.
    assert_eq!(
        product_in(&db, 5, "222-222").unwrap().description,
        "Lip Balm"
    );
    assert_eq!(product_in(&db, 5, "AB12").unwrap().description, "Gift Bag");
    assert_eq!(count(&db, "products"), 3);
}

#[test]
fn avf_073_customers_and_orders_are_not_changed() {
    let mut db = new_database();
    let rules = OrderRules::default();
    let built = build(
        &OrderInput {
            items: vec![av4_core::order::Item {
                catalog_number: "123456".to_owned(),
                ..item("Night Cream", 1, "8.99")
            }],
            ..OrderInput::default()
        },
        &rules,
    );
    save(&mut db, &placement(5), &built, &rules).unwrap();
    let customers = count(&db, "customers");
    let order_rows = count(&db, "orders");
    let totals: i64 = db
        .query_row("SELECT SUM(unit_total) FROM orders", [], |row| row.get(0))
        .unwrap();

    import(
        &db,
        &[row(6, "123-456", "Night Cream", "8.99")],
        Dash::Keep,
        None,
    )
    .unwrap();

    assert_eq!(count(&db, "customers"), customers);
    assert_eq!(count(&db, "orders"), order_rows);
    let totals_after: i64 = db
        .query_row("SELECT SUM(unit_total) FROM orders", [], |row| row.get(0))
        .unwrap();
    assert_eq!(totals_after, totals);
    // Only the spelling of the saved line's catalog number follows.
    let saved: String = db
        .query_row(
            "SELECT catalog_number FROM orders WHERE internal_flag = 'DETAIL'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(saved, "123-456");
}
