//! Saving an order keeps the product list up to date (AVF-055).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use av4_core::order::{BackOrder, Item};
use av4_core::products::lookup::LineMarks;
use av4_core::products::save::{Rules, record_line};
use common::{baseline_product, campaign, m, new_database, product, product_in, stock_catalog};

fn rules() -> Rules {
    Rules {
        current: campaign(5),
        override_product_price: false,
        tax_exempt: false,
    }
}

/// A typed line for campaign 5: catalog number 123-456 at 8.99, regular
/// price 12.00.
fn line() -> Item {
    Item {
        page: "012".to_owned(),
        catalog_number: "123-456".to_owned(),
        from_campaign: 5,
        product: "Night Cream".to_owned(),
        shade: "Rose".to_owned(),
        size: "1 oz".to_owned(),
        quantity: 1,
        price_quantity: 1,
        unit_price: m("8.99"),
        reg_price: m("12.00"),
        earnings_flag: "R".to_owned(),
        ..Item::default()
    }
}

#[test]
fn avf_055_a_new_product_joins_the_campaign_and_the_baseline() {
    let db = new_database();
    record_line(&db, &rules(), &line(), &LineMarks::default()).unwrap();

    let in_campaign = product_in(&db, 5, "123-456").unwrap();
    assert_eq!(in_campaign.page, "012");
    assert_eq!(in_campaign.description, "Night Cream");
    assert_eq!(in_campaign.last_price, m("8.99"));
    assert_eq!(in_campaign.reg_price, m("12.00"));
    assert!(in_campaign.tax1 && in_campaign.tax2);

    let baseline = product_in(&db, 0, "123-456").unwrap();
    assert_eq!(baseline.page, "");
    assert_eq!(baseline.description, "Night Cream");
    assert_eq!(baseline.last_price, m("12.00"));
    assert_eq!(baseline.reg_price, m("12.00"));
}

#[test]
fn avf_055_a_known_products_price_stays_unless_override_is_on() {
    let db = new_database();
    stock_catalog(&db, &[product(5, "123-456", "Night Creme", "9.99")]);

    record_line(&db, &rules(), &line(), &LineMarks::default()).unwrap();
    let kept = product_in(&db, 5, "123-456").unwrap();
    assert_eq!(kept.last_price, m("9.99"));
    assert_eq!(kept.description, "Night Cream");
    assert_eq!(kept.reg_price, m("12.00"));

    let overriding = Rules {
        override_product_price: true,
        ..rules()
    };
    record_line(&db, &overriding, &line(), &LineMarks::default()).unwrap();
    assert_eq!(product_in(&db, 5, "123-456").unwrap().last_price, m("8.99"));
}

#[test]
fn avf_055_lines_with_no_number_no_words_or_a_flag_are_skipped() {
    let db = new_database();
    let no_number = Item {
        catalog_number: "  ".to_owned(),
        ..line()
    };
    let no_words = Item {
        product: String::new(),
        shade: String::new(),
        size: String::new(),
        ..line()
    };
    let back_ordered = Item {
        back_order: BackOrder::BackOrdered,
        ..line()
    };
    for item in [no_number, no_words, back_ordered] {
        record_line(&db, &rules(), &item, &LineMarks::default()).unwrap();
    }
    let products: i64 = db
        .query_row("SELECT COUNT(*) FROM products", [], |row| row.get(0))
        .unwrap();
    assert_eq!(products, 0);
}

#[test]
fn avf_055_a_line_from_another_campaign_only_reaches_the_baseline() {
    let db = new_database();
    let from_stock = Item {
        from_campaign: 99,
        ..line()
    };
    record_line(&db, &rules(), &from_stock, &LineMarks::default()).unwrap();
    assert_eq!(product_in(&db, 5, "123-456"), None);
    assert_eq!(product_in(&db, 0, "123-456").unwrap().reg_price, m("12.00"));
}

#[test]
fn avf_055_a_lower_price_line_is_saved_under_its_own_page() {
    let db = new_database();
    let item = Item {
        page: "C#04-045".to_owned(),
        unit_price: m("6.99"),
        ..line()
    };
    let marks = LineMarks {
        entered_unit_price: m("8.99"),
        entered_page: "012".to_owned(),
        entered_used_lower_price: true,
        ..LineMarks::default()
    };
    record_line(&db, &rules(), &item, &marks).unwrap();
    let saved = product_in(&db, 5, "123-456").unwrap();
    assert_eq!(saved.page, "012");
    assert_eq!(saved.last_price, m("6.99"));

    // Saved again, the product is known and its page follows the line.
    record_line(&db, &rules(), &item, &marks).unwrap();
    assert_eq!(product_in(&db, 5, "123-456").unwrap().page, "045");
}

#[test]
fn avf_055_a_baseline_product_keeps_its_prices() {
    let db = new_database();
    stock_catalog(
        &db,
        &[baseline_product("123-456", "Night Creme", "15.00", 0)],
    );
    record_line(&db, &rules(), &line(), &LineMarks::default()).unwrap();
    let baseline = product_in(&db, 0, "123-456").unwrap();
    assert_eq!(baseline.reg_price, m("15.00"));
    assert_eq!(baseline.last_price, m("15.00"));
    assert_eq!(baseline.description, "Night Cream");
}

#[test]
fn avf_055_a_baseline_product_with_stock_keeps_its_words() {
    let db = new_database();
    stock_catalog(
        &db,
        &[baseline_product("123-456", "Night Creme", "15.00", 2)],
    );
    record_line(&db, &rules(), &line(), &LineMarks::default()).unwrap();
    let baseline = product_in(&db, 0, "123-456").unwrap();
    assert_eq!(baseline.description, "Night Creme");
    assert_eq!(baseline.quantity_on_hand, 2);
}

#[test]
fn avf_055_stock_entered_under_a_campaign_moves_to_the_baseline() {
    let db = new_database();
    let mut stocked = product(5, "123-456", "Night Cream", "9.99");
    stocked.quantity_on_hand = 3;
    stock_catalog(&db, &[stocked]);
    record_line(&db, &rules(), &line(), &LineMarks::default()).unwrap();
    assert_eq!(product_in(&db, 5, "123-456").unwrap().quantity_on_hand, 0);
    assert_eq!(product_in(&db, 0, "123-456").unwrap().quantity_on_hand, 3);
}

#[test]
fn avf_055_a_tax_exempt_customer_does_not_untax_the_product() {
    let db = new_database();
    let exempt = Rules {
        tax_exempt: true,
        ..rules()
    };
    let untaxed_line = Item {
        tax1: false,
        tax2: false,
        ..line()
    };
    record_line(&db, &exempt, &untaxed_line, &LineMarks::default()).unwrap();
    let new = product_in(&db, 5, "123-456").unwrap();
    assert!(new.tax1 && new.tax2);

    record_line(&db, &exempt, &untaxed_line, &LineMarks::default()).unwrap();
    let known = product_in(&db, 5, "123-456").unwrap();
    assert!(known.tax1 && known.tax2);
}
