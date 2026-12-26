//! Finding a product for an order line (AVF-070).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use av4_core::Money;
use av4_core::order::Item;
use av4_core::products::catalog_number::{add_dash, as_typed, spellings};
use av4_core::products::lookup::{LineMarks, by_catalog_number, by_description, fill};
use common::{baseline_product, campaign, m, new_database, product, stock_catalog};

#[test]
fn avf_070_six_digits_get_a_dash_when_the_option_is_on() {
    assert_eq!(as_typed("123456", true), "123-456");
    assert_eq!(as_typed("123456", false), "123456");
    assert_eq!(as_typed("12345", true), "12345");
    assert_eq!(as_typed("1234567", true), "1234567");
    assert_eq!(as_typed("12A456", true), "12A456");
    assert_eq!(as_typed("123-45", true), "123-45");
    // The original asked Visual Basic whether the six characters were a
    // number, and it says yes to more than digits.
    assert_eq!(as_typed("12.345", true), "12.-345");
    assert_eq!(as_typed("$12345", true), "$12-345");
    assert_eq!(as_typed("-12345", true), "-12345");
    assert_eq!(as_typed("12 345", true), "12 345");
    assert_eq!(as_typed("12.345", false), "12.345");
}

#[test]
fn avf_070_a_number_is_tried_three_ways() {
    assert_eq!(spellings("123-456"), ["123-456", "123456", "123-456"]);
    assert_eq!(spellings("123456"), ["123456", "123456", "123-456"]);
    assert_eq!(spellings("12-34"), ["12-34", "1234", "1234"]);
    assert_eq!(add_dash("ABCDEF"), "ABC-DEF");
    assert_eq!(add_dash("12345"), "12345");
    assert_eq!(add_dash("12-456"), "12-456");
}

#[test]
fn avf_070_the_current_campaign_is_looked_in_first() {
    let db = new_database();
    stock_catalog(
        &db,
        &[
            product(5, "123-456", "Night Cream", "8.99"),
            baseline_product("123-456", "Night Cream", "12.00", 0),
        ],
    );
    let found = by_catalog_number(&db, campaign(5), "123-456")
        .unwrap()
        .unwrap();
    assert!(!found.from_baseline);
    assert_eq!(found.product.last_price, m("8.99"));
    assert_eq!(found.on_hand, 0);
}

#[test]
fn avf_070_the_baseline_catalog_is_looked_in_next() {
    let db = new_database();
    stock_catalog(
        &db,
        &[
            product(4, "123-456", "Night Cream", "8.99"),
            baseline_product("123-456", "Night Cream", "12.00", 0),
        ],
    );
    let found = by_catalog_number(&db, campaign(5), "123-456")
        .unwrap()
        .unwrap();
    assert!(found.from_baseline);
    assert_eq!(found.product.last_price, m("12.00"));
}

#[test]
fn avf_070_a_number_nobody_has_finds_nothing() {
    let db = new_database();
    stock_catalog(&db, &[product(5, "123-456", "Night Cream", "8.99")]);
    assert_eq!(
        by_catalog_number(&db, campaign(5), "999-999").unwrap(),
        None
    );
}

#[test]
fn avf_070_the_dash_does_not_matter() {
    let db = new_database();
    stock_catalog(
        &db,
        &[
            product(5, "123-456", "Night Cream", "8.99"),
            product(5, "654321", "Day Cream", "7.49"),
        ],
    );
    let typed_without = by_catalog_number(&db, campaign(5), "123456")
        .unwrap()
        .unwrap();
    assert_eq!(typed_without.product.catalog_number, "123-456");
    let typed_with = by_catalog_number(&db, campaign(5), "654-321")
        .unwrap()
        .unwrap();
    assert_eq!(typed_with.product.catalog_number, "654321");
}

#[test]
fn avf_070_capitals_do_not_matter() {
    let db = new_database();
    stock_catalog(&db, &[product(5, "AB-12", "Gift Bag", "3.00")]);
    let by_number = by_catalog_number(&db, campaign(5), "ab-12")
        .unwrap()
        .unwrap();
    assert_eq!(by_number.product.catalog_number, "AB-12");
    let by_name = by_description(&db, campaign(5), "gift bag")
        .unwrap()
        .unwrap();
    assert_eq!(by_name.product.catalog_number, "AB-12");
}

#[test]
fn avf_070_a_description_finds_the_product_too() {
    let db = new_database();
    stock_catalog(
        &db,
        &[
            product(4, "111-111", "Hand Lotion", "4.00"),
            baseline_product("111-111", "Hand Lotion", "5.00", 2),
            product(5, "222-222", "Lip Balm", "1.99"),
        ],
    );
    let current = by_description(&db, campaign(5), "Lip Balm")
        .unwrap()
        .unwrap();
    assert!(!current.from_baseline);
    assert_eq!(current.product.catalog_number, "222-222");
    let baseline = by_description(&db, campaign(5), "Hand Lotion")
        .unwrap()
        .unwrap();
    assert!(baseline.from_baseline);
    assert_eq!(baseline.on_hand, 2);
    assert_eq!(by_description(&db, campaign(5), "Bath Oil").unwrap(), None);
}

#[test]
fn avf_070_an_empty_line_is_filled_in() {
    let db = new_database();
    let mut cream = product(5, "123-456", "Night Cream", "8.99");
    cream.reg_price = m("12.00");
    cream.tax2 = false;
    cream.earnings_flag = "F".to_owned();
    stock_catalog(&db, &[cream]);
    let found = by_catalog_number(&db, campaign(5), "123456")
        .unwrap()
        .unwrap();
    let mut item = Item {
        catalog_number: "123456".to_owned(),
        ..Item::default()
    };
    let mut marks = LineMarks::default();

    assert!(fill(&mut item, &mut marks, &found, false));

    assert_eq!(item.catalog_number, "123-456");
    assert_eq!(item.page, "012");
    assert_eq!(item.product, "Night Cream");
    assert_eq!(item.shade, "Rose");
    assert_eq!(item.size, "1 oz");
    assert_eq!(item.unit_price, m("8.99"));
    assert_eq!(item.reg_price, m("12.00"));
    assert!(item.tax1);
    assert!(!item.tax2);
    assert_eq!(item.earnings_flag, "F");
    assert_eq!(
        marks,
        LineMarks {
            baseline_price_used: false,
            entered_unit_price: m("8.99"),
            entered_page: "012".to_owned(),
            entered_used_lower_price: false,
        }
    );
}

#[test]
fn avf_070_only_empty_cells_are_filled() {
    let db = new_database();
    let mut cream = product(5, "123-456", "Night Cream", "8.99");
    cream.tax1 = false;
    cream.earnings_flag = "F".to_owned();
    stock_catalog(&db, &[cream]);
    let found = by_catalog_number(&db, campaign(5), "123-456")
        .unwrap()
        .unwrap();
    let mut item = Item {
        catalog_number: "123-456".to_owned(),
        product: "Cream, gift wrapped".to_owned(),
        unit_price: m("7.00"),
        earnings_flag: "R".to_owned(),
        ..Item::default()
    };
    let mut marks = LineMarks::default();

    assert!(!fill(&mut item, &mut marks, &found, false));

    assert_eq!(item.product, "Cream, gift wrapped");
    assert_eq!(item.unit_price, m("7.00"));
    assert_eq!(item.page, "012");
    assert_eq!(item.shade, "Rose");
    assert_eq!(item.reg_price, m("8.99"));
    // Something was typed, so taxes and earnings stay as the line had them.
    assert!(item.tax1);
    assert_eq!(item.earnings_flag, "R");
    assert_eq!(marks.entered_unit_price, Money::ZERO);
}

#[test]
fn avf_070_a_product_with_no_regular_price_uses_its_price() {
    let db = new_database();
    let mut balm = product(5, "222-222", "Lip Balm", "1.99");
    balm.reg_price = Money::ZERO;
    stock_catalog(&db, &[balm]);
    let found = by_catalog_number(&db, campaign(5), "222-222")
        .unwrap()
        .unwrap();
    let mut item = Item::default();
    fill(&mut item, &mut LineMarks::default(), &found, false);
    assert_eq!(item.reg_price, m("1.99"));
}

#[test]
fn avf_070_a_tax_exempt_customers_line_is_not_taxed() {
    let db = new_database();
    stock_catalog(&db, &[product(5, "123-456", "Night Cream", "8.99")]);
    let found = by_catalog_number(&db, campaign(5), "123-456")
        .unwrap()
        .unwrap();
    let mut item = Item::default();
    fill(&mut item, &mut LineMarks::default(), &found, true);
    assert!(!item.tax1);
    assert!(!item.tax2);
}

#[test]
fn avf_070_a_baseline_price_is_marked_on_the_line() {
    let db = new_database();
    stock_catalog(
        &db,
        &[baseline_product("123-456", "Night Cream", "12.00", 0)],
    );
    let found = by_catalog_number(&db, campaign(5), "123-456")
        .unwrap()
        .unwrap();
    let mut item = Item::default();
    let mut marks = LineMarks::default();
    fill(&mut item, &mut marks, &found, false);
    assert!(marks.baseline_price_used);
    assert_eq!(item.unit_price, m("12.00"));
}
