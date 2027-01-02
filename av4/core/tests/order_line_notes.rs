//! What release 5.12.8 saves with every order row beyond v5.8.30: a
//! note, a special price, the first back order message and a delivered
//! mark (docs/legacy/saved-orders.md, "What release 5.12.8 keeps with a
//! line").
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use av4_core::order::{
    BackOrder, Item, OpenSettings, OrderInput, OrderRules, RowKind, Screen, build, change,
    copy_items, open, save,
};
use common::{campaign, item, m, new_database, placement};
use rusqlite::Connection;

fn order(items: Vec<Item>) -> OrderInput {
    OrderInput {
        items,
        ..OrderInput::default()
    }
}

fn save_order(db: &mut Connection, number: u16, input: &OrderInput) -> i64 {
    let rules = OrderRules::default();
    save(db, &placement(number), &build(input, &rules), &rules).unwrap()
}

fn items(db: &Connection, number: u16, order_number: i64) -> Vec<Item> {
    open(
        db,
        1,
        campaign(number),
        order_number,
        &OpenSettings::default(),
    )
    .unwrap()
    .items
}

/// A made-up line with a note and a special price.
fn noted() -> Item {
    Item {
        notes: "Leave with the neighbor at number 12".to_owned(),
        special_price: m("7.5"),
        ..item("Hand Cream", 2, "12.99")
    }
}

#[test]
fn avf_124_a_lines_note_and_special_price_come_back_as_typed() {
    let mut db = new_database();
    let input = order(vec![noted(), item("Lotion", 1, "9.99")]);
    let number = save_order(&mut db, 5, &input);

    let opened = items(&db, 5, number);
    assert_eq!(opened[0].notes, "Leave with the neighbor at number 12");
    assert_eq!(opened[0].special_price, m("7.50"));
    assert_eq!(opened[0], noted());
    assert_eq!(opened[1].notes, "");
    assert_eq!(opened[1].special_price, m("0"));

    // Saving what was opened changes nothing.
    let rules = OrderRules::default();
    let again = change(
        &mut db,
        number,
        &placement(5),
        &order(opened.clone()),
        &rules,
        &Screen::default(),
    )
    .unwrap();
    assert_eq!(items(&db, 5, again), opened);
}

#[test]
fn avf_124_a_special_price_changes_no_sum() {
    let rules = OrderRules {
        tax_rate_1: m("8.25"),
        ..OrderRules::default()
    };
    let plain = build(&order(vec![item("Hand Cream", 2, "12.99")]), &rules);
    let special = build(&order(vec![noted()]), &rules);
    assert_eq!(special.grand_total, plain.grand_total);
    for (with, without) in special.rows.iter().zip(&plain.rows) {
        assert_eq!(with.unit_total, without.unit_total, "{:?}", with.kind);
        assert_eq!(with.tax_message, without.tax_message);
    }
}

#[test]
fn avf_124_a_note_is_cut_to_what_the_field_held() {
    let mut db = new_database();
    let mut line = item("Hand Cream", 1, "12.99");
    line.notes = "é".repeat(300);
    let number = save_order(&mut db, 5, &order(vec![line]));
    assert_eq!(items(&db, 5, number)[0].notes, "é".repeat(255));
}

#[test]
fn avf_124_only_item_rows_carry_a_note_or_a_special_price() {
    let mut db = new_database();
    save_order(&mut db, 5, &order(vec![noted()]));
    let others: i64 = db
        .query_row(
            "SELECT COUNT(*) FROM orders
             WHERE internal_flag <> 'DETAIL'
               AND (notes <> '' OR special_price <> 0 OR bo_message_original <> '')",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(others, 0);
}

#[test]
fn avf_124_a_line_keeps_its_first_back_order_message() {
    let mut db = new_database();
    let mut cream = noted();
    cream.back_order = BackOrder::BackOrdered;
    let input = OrderInput {
        process_back_orders: true,
        ..order(vec![cream, item("Lotion", 1, "9.99")])
    };
    let number = save_order(&mut db, 5, &input);

    let mut opened = items(&db, 5, number);
    let first = opened[0].bo_message.clone();
    assert!(first.starts_with("** Back Ordered **"), "{first}");
    assert_eq!(opened[0].bo_message_original, first);
    // A line that was never given a message has no first message.
    assert_eq!(opened[1].bo_message_original, "");

    // The message on a processed line can be typed over; the first one
    // stays beside it.
    opened[0].bo_message = "Came with campaign 6".to_owned();
    let rules = OrderRules::default();
    let again = change(
        &mut db,
        number,
        &placement(5),
        &order(opened),
        &rules,
        &Screen::default(),
    )
    .unwrap();
    let reopened = items(&db, 5, again);
    assert_eq!(reopened[0].bo_message, "Came with campaign 6");
    assert_eq!(reopened[0].bo_message_original, first);
}

#[test]
fn avf_124_a_moved_back_order_takes_its_note_and_special_price_along() {
    let mut db = new_database();
    let mut cream = noted();
    cream.back_order = BackOrder::BackOrdered;
    let input = OrderInput {
        process_back_orders: true,
        ..order(vec![cream])
    };
    let number = save_order(&mut db, 5, &input);

    // The row left behind keeps them too.
    let left_behind = items(&db, 5, number);
    assert_eq!(left_behind[0].notes, noted().notes);
    assert_eq!(left_behind[0].special_price, noted().special_price);

    let moved = items(&db, 6, 1);
    assert_eq!(moved.len(), 1);
    assert_eq!(moved[0].back_order, BackOrder::Processed);
    assert_eq!(moved[0].notes, noted().notes);
    assert_eq!(moved[0].special_price, noted().special_price);
    assert_eq!(moved[0].quantity, 2);

    // A second back order joins the first; the line already there keeps
    // its note.
    let mut lotion = item("Lotion", 1, "9.99");
    lotion.back_order = BackOrder::BackOrdered;
    lotion.notes = "Gift wrap".to_owned();
    let input = OrderInput {
        process_back_orders: true,
        ..order(vec![lotion])
    };
    save_order(&mut db, 5, &input);
    let joined = items(&db, 6, 1);
    let notes: Vec<&str> = joined.iter().map(|item| item.notes.as_str()).collect();
    assert_eq!(notes, ["Gift wrap", "Leave with the neighbor at number 12"]);
}

#[test]
fn avf_124_a_copied_line_brings_its_note_and_special_price() {
    let mut db = new_database();
    let number = save_order(&mut db, 5, &order(vec![noted()]));
    let copied = copy_items(&db, 1, campaign(5), number, campaign(6)).unwrap();
    assert_eq!(copied[0].notes, noted().notes);
    assert_eq!(copied[0].special_price, noted().special_price);
}

fn delivered_marks(db: &Connection, number: u16) -> Vec<String> {
    let mut statement = db
        .prepare(
            "SELECT DISTINCT delivered FROM orders
             WHERE campaign_number = ?1 ORDER BY delivered",
        )
        .unwrap();
    statement
        .query_map([number], |row| row.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

#[test]
fn avf_130_every_row_of_an_order_says_whether_it_was_delivered() {
    let mut db = new_database();
    let rules = OrderRules::default();
    let mut cream = item("Hand Cream", 2, "12.99");
    cream.back_order = BackOrder::BackOrdered;
    let input = OrderInput {
        process_back_orders: true,
        ..order(vec![cream, item("Lotion", 1, "9.99")])
    };
    let built = build(&input, &rules);
    assert!(built.first(RowKind::Total).is_some());

    let mut place = placement(5);
    place.delivered = true;
    let number = save(&mut db, &place, &built, &rules).unwrap();
    assert_eq!(delivered_marks(&db, 5), ["Y"]);
    assert!(
        open(&db, 1, campaign(5), number, &OpenSettings::default())
            .unwrap()
            .delivered
    );
    // The order the back order moved to has not been delivered.
    assert_eq!(delivered_marks(&db, 6), ["N"]);

    place.delivered = false;
    let opened = items(&db, 5, number);
    change(
        &mut db,
        number,
        &place,
        &order(opened),
        &rules,
        &Screen::default(),
    )
    .unwrap();
    assert_eq!(delivered_marks(&db, 5), ["N"]);
}
