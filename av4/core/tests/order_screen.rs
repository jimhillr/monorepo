//! AVF-055: saving an order from the order screen also brings the
//! product list and the customer's points up to date.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use av4_core::campaign::Campaign;
use av4_core::order::{BackOrder, ChangeError, Item, OrderInput, OrderRules, Screen, change, open};
use av4_core::products::lookup::LineMarks;
use av4_core::products::{BASELINE, get};
use common::{campaign, item, m, new_database, placement};
use rusqlite::Connection;

fn order(items: Vec<Item>) -> OrderInput {
    OrderInput {
        items,
        ..OrderInput::default()
    }
}

/// An item with a catalog number and page, ordered in campaign 5.
fn listed(catalog_number: &str, product: &str, page: &str, price: &str) -> Item {
    let mut item = item(product, 1, price);
    item.catalog_number = catalog_number.to_owned();
    item.page = page.to_owned();
    item.reg_price = m(price);
    item.from_campaign = 5;
    item
}

fn points(db: &Connection) -> Vec<i64> {
    db.query_row(
        "SELECT points1, points2, points3, points4, points5, points6, points7, points8, points9
         FROM customers WHERE number = 1",
        [],
        |row| (0..9).map(|index| row.get(index)).collect(),
    )
    .unwrap()
}

fn with_customer() -> Connection {
    let db = new_database();
    db.execute("INSERT INTO customers (number) VALUES (1)", [])
        .unwrap();
    db
}

fn catalog(db: &Connection, campaign: Campaign, number: &str) -> Option<(String, String)> {
    get(db, campaign, number)
        .unwrap()
        .map(|product| (product.page, product.last_price.to_string()))
}

#[test]
fn avf_055_a_saved_order_puts_its_lines_in_the_product_list() {
    let mut db = with_customer();
    let mut short = listed("333-333", "Soap", "30", "3.00");
    short.back_order = BackOrder::BackOrdered;
    let mut past = listed("444-444", "Balm", "40", "4.00");
    past.from_campaign = 4;
    let input = order(vec![
        listed("111-111", "Perfume", "10", "40.00"),
        item("No number", 1, "1.00"),
        short,
        past,
    ]);
    let rules = OrderRules::default();
    let number = change(
        &mut db,
        0,
        &placement(5),
        &input,
        &rules,
        &Screen::default(),
    )
    .unwrap();
    assert_eq!(number, 1);

    let found = catalog(&db, campaign(5), "111-111").unwrap();
    assert_eq!(found, ("10".to_owned(), m("40.00").to_string()));
    assert!(catalog(&db, BASELINE, "111-111").is_some());
    // A flagged line changes nothing, and a line priced from a past
    // campaign only reaches the baseline.
    assert!(catalog(&db, campaign(5), "333-333").is_none());
    assert!(catalog(&db, BASELINE, "333-333").is_none());
    assert!(catalog(&db, campaign(5), "444-444").is_none());
    assert!(catalog(&db, BASELINE, "444-444").is_some());
}

#[test]
fn avf_055_a_lower_price_keeps_the_page_that_was_typed_out_of_the_list() {
    // Each mark belongs to its own line, by where the line was typed,
    // whatever order the saved rows are sorted in.
    let mut db = with_customer();
    let mut place = placement(5);
    place.print_sequence = av4_core::order::PrintSequence::PageThenCatalogNumber;
    let input = order(vec![
        listed("222-222", "Lotion", "C#03-77", "9.99"),
        listed("111-111", "Perfume", "10", "40.00"),
    ]);
    let screen = Screen {
        marks: vec![LineMarks {
            entered_unit_price: m("12.00"),
            entered_page: "88".to_owned(),
            entered_used_lower_price: true,
            ..LineMarks::default()
        }],
        ..Screen::default()
    };
    change(&mut db, 0, &place, &input, &OrderRules::default(), &screen).unwrap();
    assert_eq!(catalog(&db, campaign(5), "222-222").unwrap().0, "88");
    assert_eq!(catalog(&db, campaign(5), "111-111").unwrap().0, "10");
}

#[test]
fn avf_055_the_price_in_the_list_changes_only_with_the_option_on() {
    let mut db = with_customer();
    let rules = OrderRules::default();
    let price = |db: &Connection| catalog(db, campaign(5), "111-111").unwrap().1;
    for (typed, override_product_price, kept) in [
        ("40.00", false, "40.00"),
        ("35.00", false, "40.00"),
        ("35.00", true, "35.00"),
    ] {
        let screen = Screen {
            override_product_price,
            ..Screen::default()
        };
        let input = order(vec![listed("111-111", "Perfume", "10", typed)]);
        change(&mut db, 1, &placement(5), &input, &rules, &screen).unwrap();
        assert_eq!(price(&db), m(kept).to_string());
    }
}

#[test]
fn avf_055_a_saved_order_does_not_keep_the_lookup_marks() {
    // The old program wrote "N" for the one mark it saved and left the
    // rest empty, so an opened order starts with no marks.
    let mut db = with_customer();
    let marks = LineMarks {
        baseline_price_used: true,
        entered_unit_price: m("12.00"),
        entered_page: "88".to_owned(),
        entered_used_lower_price: true,
    };
    let screen = Screen {
        marks: vec![marks],
        ..Screen::default()
    };
    let input = order(vec![listed("111-111", "Perfume", "10", "40.00")]);
    change(
        &mut db,
        0,
        &placement(5),
        &input,
        &OrderRules::default(),
        &screen,
    )
    .unwrap();
    let unmarked = "SELECT COUNT(*) FROM orders WHERE baseline_price_used_flag = 'N'
         AND entered_unit_price = 0 AND entered_page = '' AND entered_used_lower_price = ''
         AND internal_flag = 'DETAIL'";
    let found: i64 = db.query_row(unmarked, [], |row| row.get(0)).unwrap();
    assert_eq!(found, 1);
}

#[test]
fn avf_055_the_points_boxes_are_saved_to_the_customer() {
    let mut db = with_customer();
    db.execute("INSERT INTO customers (number, points1) VALUES (2, 7)", [])
        .unwrap();
    let rules = OrderRules::default();
    let screen = Screen {
        points: [1, 2, 3, 4, 5, 6, 7, 8, 9],
        ..Screen::default()
    };
    let input = order(vec![listed("111-111", "Perfume", "10", "40.00")]);
    change(&mut db, 0, &placement(5), &input, &rules, &screen).unwrap();
    assert_eq!(points(&db), [1, 2, 3, 4, 5, 6, 7, 8, 9]);
    let other: i64 = db
        .query_row(
            "SELECT points1 FROM customers WHERE number = 2",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(other, 7);

    // They are saved before the back order campaign is checked, so a
    // save that stops there has still saved them.
    let mut short = listed("333-333", "Soap", "30", "3.00");
    short.back_order = BackOrder::BackOrdered;
    let mut place = placement(5);
    place.back_order_campaign = campaign(5);
    let screen = Screen {
        points: [9; 9],
        ..Screen::default()
    };
    let stopped = change(&mut db, 1, &place, &order(vec![short]), &rules, &screen).unwrap_err();
    assert!(matches!(stopped, ChangeError::BackOrderCampaign));
    assert_eq!(points(&db), [9; 9]);
    assert!(catalog(&db, BASELINE, "333-333").is_none());
}

#[test]
fn avf_126_an_imported_order_shows_the_delivered_mark_of_layout_18() {
    let mut db = with_customer();
    let input = order(vec![item("Perfume", 1, "40.00")]);
    let rules = OrderRules::default();
    change(
        &mut db,
        0,
        &placement(5),
        &input,
        &rules,
        &Screen::default(),
    )
    .unwrap();
    let delivered = |db: &Connection| {
        open(
            db,
            1,
            campaign(5),
            1,
            &av4_core::order::OpenSettings::default(),
        )
        .unwrap()
        .delivered
    };
    assert!(!delivered(&db));
    // The import can mark an order delivered whose older mark is clear.
    db.execute(
        "UPDATE orders SET delivered = 'Y', payment_delivered = 0",
        [],
    )
    .unwrap();
    assert!(delivered(&db));
}
