//! Shared by the test files: a new database and short ways to write
//! money and items.
#![allow(dead_code, clippy::unwrap_used, clippy::expect_used)]

use av4_core::Money;
use av4_core::campaign::Campaign;
use av4_core::order::{ChargePolicy, Item, Placement, PrintSequence};
use rusqlite::Connection;

/// A new, empty AV4 database in memory, set up for 2007.
pub fn new_database() -> Connection {
    let mut db = Connection::open_in_memory().unwrap();
    av4_core::db::create(&mut db, 2007).unwrap();
    db
}

/// Money from text: `m("12.34")`.
pub fn m(text: &str) -> Money {
    Money::parse(text).unwrap()
}

/// An item with a name, a quantity and a price, taxed by both taxes.
pub fn item(product: &str, quantity: i64, unit_price: &str) -> Item {
    Item {
        product: product.to_owned(),
        quantity,
        price_quantity: quantity,
        unit_price: m(unit_price),
        ..Item::default()
    }
}

/// Campaign `number` of 2007.
pub fn campaign(number: u16) -> Campaign {
    Campaign { year: 2007, number }
}

/// Customer 1's order in a campaign of 2007, back orders going to the
/// campaign after it.
pub fn placement(number: u16) -> Placement {
    Placement {
        customer: 1,
        campaign: campaign(number),
        entered: "2007-03-17T10:00:00".to_owned(),
        modified: "2007-03-18T09:30:00".to_owned(),
        delivered: false,
        summarized: false,
        helper_number: 0,
        back_order_campaign: campaign(number + 1),
        print_sequence: PrintSequence::Entered,
        back_order_charge_policy: ChargePolicy::default(),
    }
}

/// A made-up product in a campaign of 2007 (campaign 0 with
/// `baseline_product` is the baseline catalog), taxed by both taxes.
pub fn product(
    number: u16,
    catalog_number: &str,
    description: &str,
    price: &str,
) -> av4_core::products::Product {
    av4_core::products::Product {
        campaign: campaign(number),
        catalog_number: catalog_number.to_owned(),
        page: "012".to_owned(),
        description: description.to_owned(),
        shade: "Rose".to_owned(),
        size: "1 oz".to_owned(),
        tax1: true,
        tax2: true,
        quantity_on_hand: 0,
        last_price: m(price),
        reg_price: m(price),
        earnings_flag: "R".to_owned(),
    }
}

/// A made-up product in the baseline catalog with stock on hand.
pub fn baseline_product(
    catalog_number: &str,
    description: &str,
    price: &str,
    on_hand: i64,
) -> av4_core::products::Product {
    av4_core::products::Product {
        campaign: av4_core::products::BASELINE,
        quantity_on_hand: on_hand,
        ..product(1, catalog_number, description, price)
    }
}

/// Adds products to the database.
pub fn stock_catalog(db: &Connection, products: &[av4_core::products::Product]) {
    for product in products {
        assert!(av4_core::products::add(db, product, "N").unwrap());
    }
}

/// The product with this number in a campaign of 2007 (0 for the
/// baseline catalog).
pub fn product_in(
    db: &Connection,
    number: u16,
    catalog_number: &str,
) -> Option<av4_core::products::Product> {
    let campaign = if number == 0 {
        av4_core::products::BASELINE
    } else {
        campaign(number)
    };
    av4_core::products::get(db, campaign, catalog_number).unwrap()
}
