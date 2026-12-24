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
