//! Selling from stock on hand (AVF-072).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use av4_core::order::Item;
use av4_core::products::lookup::by_catalog_number;
use av4_core::products::stock::{
    amount_typed, put_back, put_back_question, question, status_line, take,
};
use common::{baseline_product, campaign, new_database, product, product_in, stock_catalog};

#[test]
fn avf_072_stock_is_counted_when_a_number_is_typed() {
    let db = new_database();
    stock_catalog(
        &db,
        &[
            product(5, "123-456", "Night Cream", "8.99"),
            baseline_product("123-456", "Night Cream", "12.00", 4),
        ],
    );
    let found = by_catalog_number(&db, campaign(5), "123456")
        .unwrap()
        .unwrap();
    assert_eq!(found.on_hand, 4);
    assert!(!found.from_baseline);
}

#[test]
fn avf_072_the_question_says_how_many_are_on_hand() {
    assert_eq!(
        status_line("123-456", 1),
        "There is 1 product 123-456 in inventory."
    );
    assert_eq!(
        status_line("123-456", 4),
        "There are 4 products 123-456 in inventory."
    );
    let text = question("123-456", 4);
    assert!(text.starts_with("Product 123-456 has 4 on hand.\n\n"));
    assert!(text.contains("Enter an value less than or equal to 4."));
    assert!(text.contains("Enter zero or click CANCEL."));
}

#[test]
fn avf_072_the_answer_is_a_number_up_to_what_is_on_hand() {
    assert_eq!(amount_typed("2", 4), Some(2));
    assert_eq!(amount_typed("4", 4), Some(4));
    assert_eq!(amount_typed("-3", 4), Some(3));
    assert_eq!(amount_typed("", 4), Some(0));
    assert_eq!(amount_typed("two", 4), Some(0));
    assert_eq!(amount_typed("3 boxes", 4), Some(3));
    assert_eq!(amount_typed("2.5", 4), Some(2));
    assert_eq!(amount_typed("3.5", 4), Some(4));
    // Visual Basic's Val: spaces, tabs and line feeds are dropped
    // wherever they are, and a power of ten is read.
    assert_eq!(amount_typed("1 2", 20), Some(12));
    assert_eq!(amount_typed("\t3\n", 4), Some(3));
    assert_eq!(amount_typed("1e2", 150), Some(100));
    assert_eq!(amount_typed("1e2", 4), None);
    assert_eq!(amount_typed("2.5E1", 30), Some(25));
    assert_eq!(amount_typed("25e-1", 4), Some(2));
    assert_eq!(amount_typed("35d-1", 4), Some(4));
    assert_eq!(amount_typed("5e-3", 4), Some(0));
    assert_eq!(amount_typed("3e", 4), Some(3));
    assert_eq!(amount_typed("3e+", 4), Some(3));
    assert_eq!(amount_typed(".5", 4), Some(0));
    assert_eq!(amount_typed("1.5", 4), Some(2));
    // More than is on hand: the question is asked again.
    assert_eq!(amount_typed("5", 4), None);
}

#[test]
fn avf_072_taking_from_stock_lowers_the_baseline_count_at_once() {
    let db = new_database();
    stock_catalog(
        &db,
        &[
            product(5, "123-456", "Night Cream", "8.99"),
            baseline_product("123-456", "Night Cream", "12.00", 4),
        ],
    );
    let mut item = Item {
        catalog_number: "123456".to_owned(),
        from_campaign: 5,
        ..Item::default()
    };

    take(&db, &mut item, "123456", 4, 3).unwrap();

    assert_eq!(product_in(&db, 0, "123-456").unwrap().quantity_on_hand, 1);
    assert_eq!(item.from_campaign, 99);
    assert_eq!(item.used_from_inventory, 3);
    assert_eq!(item.quantity, 3);
    assert_eq!(item.price_quantity, 3);
}

#[test]
fn avf_072_taking_nothing_changes_nothing() {
    let db = new_database();
    stock_catalog(
        &db,
        &[baseline_product("123-456", "Night Cream", "12.00", 4)],
    );
    let mut item = Item {
        from_campaign: 5,
        quantity: 1,
        ..Item::default()
    };
    take(&db, &mut item, "123-456", 4, 0).unwrap();
    assert_eq!(product_in(&db, 0, "123-456").unwrap().quantity_on_hand, 4);
    assert_eq!(item.from_campaign, 5);
    assert_eq!(item.quantity, 1);
    assert_eq!(item.used_from_inventory, 0);
}

#[test]
fn avf_072_deleting_the_line_can_put_the_stock_back() {
    let db = new_database();
    stock_catalog(
        &db,
        &[baseline_product("123-456", "Night Cream", "12.00", 1)],
    );
    let item = Item {
        catalog_number: "123456".to_owned(),
        used_from_inventory: 3,
        ..Item::default()
    };
    assert_eq!(
        put_back_question(&item).unwrap(),
        "Product 123456 was being sold from on hand inventory.\n\n\
         Do you wish to Adjust Quantity On Hand by 3?\n"
    );
    put_back(&db, &item).unwrap();
    assert_eq!(product_in(&db, 0, "123-456").unwrap().quantity_on_hand, 4);
}

#[test]
fn avf_072_a_line_that_took_nothing_is_deleted_without_asking() {
    assert_eq!(put_back_question(&Item::default()), None);
}
