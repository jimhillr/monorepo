//! A business helper's discount rows (AVF-052).
//!
//! Every expected amount is worked by hand from the statement the old
//! `gSaveOrderRS` ran: for each earnings type, the sum over the item
//! rows of the campaign whose helper is this customer of
//! (line total, plus the discount on it when the customer is set that
//! way) x the helper's percent / 100, rounded once to the cent with a
//! half cent going to the even cent, and written as a minus.
//!
//! The people here are made up. Customer 1 is the helper; customers 2
//! and 3 are assigned to them.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use av4_core::Money;
use av4_core::order::{
    BackOrder, Item, OrderInput, OrderRules, Placement, RowKind, build, helper_discounts, save,
};
use common::{campaign, item, m, new_database, placement};
use rusqlite::{Connection, params};

const HELPER: i64 = 1;
const FIRST_CHILD: i64 = 2;
const SECOND_CHILD: i64 = 3;

fn plain() -> OrderRules {
    OrderRules {
        processing_charge: Money::ZERO,
        ..OrderRules::default()
    }
}

/// An item of an earnings type.
fn typed(product: &str, quantity: i64, unit_price: &str, earnings_flag: &str) -> Item {
    Item {
        earnings_flag: earnings_flag.to_owned(),
        ..item(product, quantity, unit_price)
    }
}

/// A database with three customers. Customer 1 is a business helper who
/// gets the discount on the invoice, earning 10% on Regular Items and 5%
/// on Fixed.
fn database_with_a_helper() -> Connection {
    let mut db = new_database();
    for _ in 0..3 {
        av4_core::customer::create(&mut db, "2007-01-02T08:00:00").unwrap();
    }
    db.execute(
        "UPDATE customers
         SET business_helper_flag = 'Y', business_helper_invoice_detail = 'Y',
             business_helper_use_discounted_total = 'N'
         WHERE number = ?1",
        [HELPER],
    )
    .unwrap();
    set_percent(&db, "R", "10");
    set_percent(&db, "F", "5");
    db
}

fn set_percent(db: &Connection, type_code: &str, percent: &str) {
    let changed = db
        .execute(
            "UPDATE helper_percents SET earnings_percent = ?1
             WHERE customer_number = ?2 AND earnings_type_code = ?3",
            params![m(percent).raw(), HELPER, type_code],
        )
        .unwrap();
    assert_eq!(changed, 1, "the helper has a percent for type {type_code}");
}

fn set_helper_setting(db: &Connection, column: &str, value: &str) {
    db.execute(
        &format!("UPDATE customers SET {column} = ?1 WHERE number = ?2"),
        params![value, HELPER],
    )
    .unwrap();
}

/// An order of `customer` in a campaign of 2007, its items carrying
/// `helper_number`.
fn placed(customer: i64, campaign_number: u16, helper_number: i64) -> Placement {
    Placement {
        customer,
        helper_number,
        ..placement(campaign_number)
    }
}

fn save_items(db: &mut Connection, placement: &Placement, items: Vec<Item>) -> i64 {
    let rules = plain();
    let input = OrderInput {
        items,
        ..OrderInput::default()
    };
    save(db, placement, &build(&input, &rules), &rules).unwrap()
}

/// The helper's own order: one bar of soap at 10.00, of no earnings
/// type, so it never counts toward a discount.
fn save_helper_order(db: &mut Connection, campaign_number: u16) -> i64 {
    save_items(
        db,
        &placed(HELPER, campaign_number, 0),
        vec![item("Soap", 1, "10.00")],
    )
}

/// (sequence, flag, product, shade, amount) of each saved row of an
/// order of 2007.
fn saved_rows(
    db: &Connection,
    customer: i64,
    campaign_number: u16,
    order: i64,
) -> Vec<(i64, String, String, String, String)> {
    let mut statement = db
        .prepare(
            "SELECT sequence_number, internal_flag, product, shade, unit_total FROM orders
             WHERE customer_number = ?1 AND campaign_year = 2007 AND campaign_number = ?2
               AND order_number = ?3
             ORDER BY sequence_number",
        )
        .unwrap();
    statement
        .query_map(params![customer, campaign_number, order], |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                Money::from_raw(row.get(4)?).to_string(),
            ))
        })
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

/// (earnings type's name, amount) of each helper discount row.
fn discount_rows(
    db: &Connection,
    customer: i64,
    campaign_number: u16,
    order: i64,
) -> Vec<(String, String)> {
    saved_rows(db, customer, campaign_number, order)
        .into_iter()
        .filter(|row| row.1 == "HELPERDISC")
        .map(|row| (row.3, row.4))
        .collect()
}

fn grand_total(db: &Connection, customer: i64, campaign_number: u16, order: i64) -> String {
    saved_rows(db, customer, campaign_number, order)
        .into_iter()
        .find(|row| row.1 == "TOTAL")
        .unwrap()
        .4
}

fn pair(name: &str, amount: &str) -> (String, String) {
    (name.to_owned(), amount.to_owned())
}

#[test]
fn avf_052_a_helpers_order_gets_a_discount_row_per_earnings_type() {
    let mut db = database_with_a_helper();
    // Lipstick 2 x 7.50 = 15.00 Regular; Gift Set 20.00 Fixed.
    save_items(
        &mut db,
        &placed(FIRST_CHILD, 5, HELPER),
        vec![
            typed("Lipstick", 2, "7.50", "R"),
            typed("Gift Set", 1, "20.00", "F"),
        ],
    );
    let order = save_helper_order(&mut db, 5);

    // Fixed: 5% of 20.00 = 1.00. Regular Items: 10% of 15.00 = 1.50.
    // Grand total: 10.00 - 1.00 - 1.50 = 7.50.
    let rows = saved_rows(&db, HELPER, 5, order);
    let rows: Vec<(i64, &str, &str, &str, &str)> = rows
        .iter()
        .map(|row| {
            (
                row.0,
                row.1.as_str(),
                row.2.as_str(),
                row.3.as_str(),
                row.4.as_str(),
            )
        })
        .collect();
    assert_eq!(
        rows,
        vec![
            (1, "DETAIL", "Soap", "", "10.00"),
            (2, "LINE", "------------------------------", "", "0.00"),
            (3, "SUBTOTAL", "**  Sub Total", "", "10.00"),
            (4, "HELPERDISC", "**  Helper Discount - ", "Fixed", "-1.00"),
            (
                5,
                "HELPERDISC",
                "**  Helper Discount - ",
                "Regular Items",
                "-1.50"
            ),
            (6, "OPTIONS", "", "", "0.00"),
            (7, "TOTAL", "**  Grand Total", "", "7.50"),
        ]
    );
}

#[test]
fn avf_052_the_discount_comes_off_the_grand_total_the_balance_uses() {
    let mut db = database_with_a_helper();
    save_items(
        &mut db,
        &placed(FIRST_CHILD, 5, HELPER),
        vec![typed("Lipstick", 2, "7.50", "R")],
    );
    let order = save_helper_order(&mut db, 5);

    let (unit_total, payment_grand_total): (i64, i64) = db
        .query_row(
            "SELECT unit_total, payment_grand_total FROM orders
             WHERE customer_number = ?1 AND campaign_number = 5 AND order_number = ?2
               AND internal_flag = 'TOTAL'",
            params![HELPER, order],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(Money::from_raw(unit_total), m("8.50"));
    assert_eq!(Money::from_raw(payment_grand_total), m("8.50"));
}

#[test]
fn avf_052_a_discount_row_is_saved_like_the_other_summary_rows() {
    let mut db = database_with_a_helper();
    save_items(
        &mut db,
        &placed(FIRST_CHILD, 5, HELPER),
        vec![typed("Lipstick", 2, "7.50", "R")],
    );
    let order = save_helper_order(&mut db, 5);

    let row: (i64, i64, bool, bool, bool, String, i64, String) = db
        .query_row(
            "SELECT quantity, price_quantity, tax1, tax2, include_on_order, earnings_flag,
                    business_helper_number, modified_date
             FROM orders
             WHERE customer_number = ?1 AND campaign_number = 5 AND order_number = ?2
               AND internal_flag = 'HELPERDISC'",
            params![HELPER, order],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                    row.get(5)?,
                    row.get(6)?,
                    row.get(7)?,
                ))
            },
        )
        .unwrap();
    assert_eq!(
        row,
        (
            0,
            0,
            false,
            false,
            true,
            String::new(),
            0,
            "2007-03-18T09:30:00".to_owned()
        )
    );
}

#[test]
fn avf_052_only_this_campaigns_orders_of_this_helpers_customers_count() {
    let mut db = database_with_a_helper();
    // Counts: campaign 5, helper 1. 10% of 15.00 = 1.50.
    save_items(
        &mut db,
        &placed(FIRST_CHILD, 5, HELPER),
        vec![typed("Lipstick", 2, "7.50", "R")],
    );
    // Another campaign.
    save_items(
        &mut db,
        &placed(FIRST_CHILD, 6, HELPER),
        vec![typed("Lipstick", 4, "7.50", "R")],
    );
    // No helper, and someone else as helper.
    save_items(
        &mut db,
        &placed(SECOND_CHILD, 5, 0),
        vec![typed("Lipstick", 8, "7.50", "R")],
    );
    save_items(
        &mut db,
        &placed(SECOND_CHILD, 5, FIRST_CHILD),
        vec![typed("Lipstick", 16, "7.50", "R")],
    );
    let order = save_helper_order(&mut db, 5);

    assert_eq!(
        discount_rows(&db, HELPER, 5, order),
        vec![pair("Regular Items", "-1.50")]
    );
}

#[test]
fn avf_052_every_order_of_every_assigned_customer_is_added_up() {
    let mut db = database_with_a_helper();
    // Regular: 15.00 + 9.00 + 4.25 = 28.25, 10% = 2.825, to the even
    // cent 2.82. Fixed: 20.00, 5% = 1.00.
    save_items(
        &mut db,
        &placed(FIRST_CHILD, 5, HELPER),
        vec![typed("Lipstick", 2, "7.50", "R")],
    );
    save_items(
        &mut db,
        &placed(FIRST_CHILD, 5, HELPER),
        vec![
            typed("Mascara", 1, "9.00", "R"),
            typed("Gift Set", 1, "20.00", "F"),
        ],
    );
    save_items(
        &mut db,
        &placed(SECOND_CHILD, 5, HELPER),
        vec![typed("Lotion", 1, "4.25", "R")],
    );
    let order = save_helper_order(&mut db, 5);

    assert_eq!(
        discount_rows(&db, HELPER, 5, order),
        vec![pair("Fixed", "-1.00"), pair("Regular Items", "-2.82")]
    );
    assert_eq!(grand_total(&db, HELPER, 5, order), "6.18");
}

#[test]
fn avf_052_the_percent_is_taken_on_line_totals_before_discounts() {
    let mut db = database_with_a_helper();
    let mut lipstick = typed("Lipstick", 2, "7.50", "R");
    lipstick.discount_percent = m("10");
    save_items(&mut db, &placed(FIRST_CHILD, 5, HELPER), vec![lipstick]);
    let order = save_helper_order(&mut db, 5);

    // 10% of 15.00, whatever came off the line.
    assert_eq!(
        discount_rows(&db, HELPER, 5, order),
        vec![pair("Regular Items", "-1.50")]
    );
}

#[test]
fn avf_052_the_percent_is_taken_on_discounted_totals_when_set_that_way() {
    let mut db = database_with_a_helper();
    set_helper_setting(&db, "business_helper_use_discounted_total", "Y");
    // The line discount is 10% of 15.00 = 1.50, so 13.50 counts.
    let mut lipstick = typed("Lipstick", 2, "7.50", "R");
    lipstick.discount_percent = m("10");
    save_items(&mut db, &placed(FIRST_CHILD, 5, HELPER), vec![lipstick]);
    // A whole-order discount is shared out over the lines: 20% of 9.00
    // = 1.80, so 7.20 counts.
    let rules = plain();
    let input = OrderInput {
        items: vec![typed("Mascara", 1, "9.00", "R")],
        this_order_discount_percent: m("20"),
        ..OrderInput::default()
    };
    save(
        &mut db,
        &placed(SECOND_CHILD, 5, HELPER),
        &build(&input, &rules),
        &rules,
    )
    .unwrap();
    let order = save_helper_order(&mut db, 5);

    // 10% of (13.50 + 7.20) = 2.07.
    assert_eq!(
        discount_rows(&db, HELPER, 5, order),
        vec![pair("Regular Items", "-2.07")]
    );
}

#[test]
fn avf_052_the_sum_is_rounded_once_with_a_half_cent_to_the_even_cent() {
    // 10% of 1.25 = 0.125, which goes down to 0.12.
    let mut db = database_with_a_helper();
    save_items(
        &mut db,
        &placed(FIRST_CHILD, 5, HELPER),
        vec![typed("Sample", 1, "1.25", "R")],
    );
    let order = save_helper_order(&mut db, 5);
    assert_eq!(
        discount_rows(&db, HELPER, 5, order),
        vec![pair("Regular Items", "-0.12")]
    );

    // 10% of 1.35 = 0.135, which goes up to 0.14.
    let mut db = database_with_a_helper();
    save_items(
        &mut db,
        &placed(FIRST_CHILD, 5, HELPER),
        vec![typed("Sample", 1, "1.35", "R")],
    );
    let order = save_helper_order(&mut db, 5);
    assert_eq!(
        discount_rows(&db, HELPER, 5, order),
        vec![pair("Regular Items", "-0.14")]
    );

    // Two lines of 0.25: 0.025 + 0.025 = 0.05. Rounding each line first
    // would give 0.02 + 0.02 = 0.04.
    let mut db = database_with_a_helper();
    save_items(
        &mut db,
        &placed(FIRST_CHILD, 5, HELPER),
        vec![
            typed("Sample", 1, "0.25", "R"),
            typed("Sample", 1, "0.25", "R"),
        ],
    );
    let order = save_helper_order(&mut db, 5);
    assert_eq!(
        discount_rows(&db, HELPER, 5, order),
        vec![pair("Regular Items", "-0.05")]
    );
}

#[test]
fn avf_052_a_type_that_comes_to_nothing_has_no_row() {
    let mut db = database_with_a_helper();
    set_percent(&db, "F", "0");
    // Regular: a sale and its return cancel out. Fixed: 0%.
    save_items(
        &mut db,
        &placed(FIRST_CHILD, 5, HELPER),
        vec![
            typed("Lipstick", 1, "7.50", "R"),
            typed("Lipstick", -1, "7.50", "R"),
            typed("Gift Set", 1, "20.00", "F"),
        ],
    );
    let order = save_helper_order(&mut db, 5);

    assert_eq!(discount_rows(&db, HELPER, 5, order), vec![]);
    assert_eq!(grand_total(&db, HELPER, 5, order), "10.00");
}

#[test]
fn avf_052_a_sum_under_half_a_cent_still_has_a_row_of_nothing() {
    // The old program asked whether the sum was 0 before rounding it:
    // 10% of 0.04 = 0.004 is not 0, and rounds to 0.00.
    let mut db = database_with_a_helper();
    save_items(
        &mut db,
        &placed(FIRST_CHILD, 5, HELPER),
        vec![typed("Sample", 1, "0.04", "R")],
    );
    let order = save_helper_order(&mut db, 5);

    assert_eq!(
        discount_rows(&db, HELPER, 5, order),
        vec![pair("Regular Items", "0.00")]
    );
    assert_eq!(grand_total(&db, HELPER, 5, order), "10.00");
}

#[test]
fn avf_052_returns_by_assigned_customers_turn_the_row_into_a_charge() {
    let mut db = database_with_a_helper();
    // A return of 15.00: 10% is -1.50, written with the sign turned.
    save_items(
        &mut db,
        &placed(FIRST_CHILD, 5, HELPER),
        vec![typed("Lipstick", -2, "7.50", "R")],
    );
    let order = save_helper_order(&mut db, 5);

    assert_eq!(
        discount_rows(&db, HELPER, 5, order),
        vec![pair("Regular Items", "1.50")]
    );
    assert_eq!(grand_total(&db, HELPER, 5, order), "11.50");
}

#[test]
fn avf_052_a_customer_who_is_not_a_helper_gets_no_rows() {
    for (column, value) in [
        ("business_helper_flag", "N"),
        ("business_helper_invoice_detail", "N"),
        ("business_helper_invoice_detail", ""),
    ] {
        let mut db = database_with_a_helper();
        set_helper_setting(&db, column, value);
        save_items(
            &mut db,
            &placed(FIRST_CHILD, 5, HELPER),
            vec![typed("Lipstick", 2, "7.50", "R")],
        );
        let order = save_helper_order(&mut db, 5);

        assert_eq!(
            discount_rows(&db, HELPER, 5, order),
            vec![],
            "{column} = {value:?}"
        );
        assert_eq!(grand_total(&db, HELPER, 5, order), "10.00");
    }
}

#[test]
fn avf_052_a_helper_assigned_to_themself_earns_on_the_order_being_saved() {
    let mut db = database_with_a_helper();
    // The helper's own items carry their own number: 10% of 30.00.
    let order = save_items(
        &mut db,
        &placed(HELPER, 5, HELPER),
        vec![typed("Perfume", 1, "30.00", "R")],
    );

    assert_eq!(
        discount_rows(&db, HELPER, 5, order),
        vec![pair("Regular Items", "-3.00")]
    );
    assert_eq!(grand_total(&db, HELPER, 5, order), "27.00");
}

#[test]
fn avf_052_a_helper_with_two_orders_gets_the_same_rows_on_both() {
    let mut db = database_with_a_helper();
    save_items(
        &mut db,
        &placed(FIRST_CHILD, 5, HELPER),
        vec![typed("Lipstick", 2, "7.50", "R")],
    );
    let first = save_helper_order(&mut db, 5);
    let second = save_helper_order(&mut db, 5);

    assert_ne!(first, second);
    for order in [first, second] {
        assert_eq!(
            discount_rows(&db, HELPER, 5, order),
            vec![pair("Regular Items", "-1.50")]
        );
        assert_eq!(grand_total(&db, HELPER, 5, order), "8.50");
    }
}

#[test]
fn avf_052_an_order_saved_before_its_customers_orders_is_not_caught_up() {
    // "The parent helper order must be SAVED after all child orders are
    // entered", the Customers screen said.
    let mut db = database_with_a_helper();
    let early = save_helper_order(&mut db, 5);
    save_items(
        &mut db,
        &placed(FIRST_CHILD, 5, HELPER),
        vec![typed("Lipstick", 2, "7.50", "R")],
    );

    assert_eq!(discount_rows(&db, HELPER, 5, early), vec![]);
    assert_eq!(grand_total(&db, HELPER, 5, early), "10.00");
}

#[test]
fn avf_052_the_rows_carry_the_types_name_trimmed_and_cut_at_30() {
    let mut db = database_with_a_helper();
    db.execute(
        "UPDATE earnings SET description = '  Fragrance and jewelry over $50.00  '
         WHERE type_code = 'R'",
        [],
    )
    .unwrap();
    save_items(
        &mut db,
        &placed(FIRST_CHILD, 5, HELPER),
        vec![typed("Lipstick", 2, "7.50", "R")],
    );
    let order = save_helper_order(&mut db, 5);

    assert_eq!(
        discount_rows(&db, HELPER, 5, order),
        vec![pair("Fragrance and jewelry over $50", "-1.50")]
    );
}

#[test]
fn avf_052_rows_come_in_the_order_of_the_types_names_whatever_the_case() {
    let mut db = database_with_a_helper();
    db.execute(
        "INSERT INTO earnings (type_code, include_in_sales_total, description)
         VALUES ('X', 'Y', 'demo items')",
        [],
    )
    .unwrap();
    db.execute(
        "INSERT INTO helper_percents (customer_number, earnings_type_code, earnings_percent)
         VALUES (?1, 'X', ?2)",
        params![HELPER, m("50").raw()],
    )
    .unwrap();
    // The old database matched text whatever its case, so an item typed
    // with "r" is a Regular item.
    save_items(
        &mut db,
        &placed(FIRST_CHILD, 5, HELPER),
        vec![
            typed("Lipstick", 1, "7.50", "R"),
            typed("Lipstick", 1, "7.50", "r"),
            typed("Tester", 1, "3.00", "X"),
            typed("Gift Set", 1, "20.00", "F"),
        ],
    );
    let order = save_helper_order(&mut db, 5);

    assert_eq!(
        discount_rows(&db, HELPER, 5, order),
        vec![
            pair("demo items", "-1.50"),
            pair("Fixed", "-1.00"),
            pair("Regular Items", "-1.50"),
        ]
    );
}

#[test]
fn avf_052_items_of_a_type_the_helper_has_no_percent_for_are_left_out() {
    let mut db = database_with_a_helper();
    save_items(
        &mut db,
        &placed(FIRST_CHILD, 5, HELPER),
        vec![
            typed("Lipstick", 2, "7.50", "R"),
            typed("Mystery", 1, "99.00", "Q"),
            typed("Untyped", 1, "99.00", ""),
        ],
    );
    let order = save_helper_order(&mut db, 5);

    assert_eq!(
        discount_rows(&db, HELPER, 5, order),
        vec![pair("Regular Items", "-1.50")]
    );
}

#[test]
fn avf_052_the_rows_sit_after_the_surcharges_and_before_the_switches() {
    let mut db = database_with_a_helper();
    save_items(
        &mut db,
        &placed(FIRST_CHILD, 5, HELPER),
        vec![typed("Lipstick", 2, "7.50", "R")],
    );
    // The helper's own order: 10.00 at a regular price of 12.00, a
    // processing charge of 0.75, a 1.00 surcharge, savings shown.
    let rules = OrderRules {
        flat_amount: m("1.00"),
        show_savings: true,
        ..OrderRules::default()
    };
    let mut soap = item("Soap", 1, "10.00");
    soap.reg_price = m("12.00");
    let input = OrderInput {
        items: vec![soap],
        ..OrderInput::default()
    };
    let order = save(
        &mut db,
        &placed(HELPER, 5, 0),
        &build(&input, &rules),
        &rules,
    )
    .unwrap();

    let rows = saved_rows(&db, HELPER, 5, order);
    let flags: Vec<(i64, &str, &str)> = rows
        .iter()
        .map(|row| (row.0, row.1.as_str(), row.4.as_str()))
        .collect();
    // 10.00 + 0.75 + 1.00 - 1.50 = 10.25.
    assert_eq!(
        flags,
        vec![
            (1, "DETAIL", "10.00"),
            (2, "LINE", "0.00"),
            (3, "SUBTOTAL", "10.00"),
            (4, "CHARGE", "0.75"),
            (5, "FLATCHG", "1.00"),
            (6, "HELPERDISC", "-1.50"),
            (7, "OPTIONS", "0.00"),
            (8, "TOTAL", "10.25"),
            (9, "SAVINGS", "0.00"),
        ]
    );
}

#[test]
fn avf_052_the_order_back_orders_join_gets_that_campaigns_rows() {
    let mut db = database_with_a_helper();
    // Campaign 6 has a customer's order: 10% of 15.00 = 1.50. Campaign 5
    // has none.
    save_items(
        &mut db,
        &placed(FIRST_CHILD, 6, HELPER),
        vec![typed("Lipstick", 2, "7.50", "R")],
    );
    let rules = plain();
    let mut late = item("Perfume", 1, "30.00");
    late.back_order = BackOrder::BackOrdered;
    let input = OrderInput {
        items: vec![late, item("Soap", 1, "10.00")],
        process_back_orders: true,
        ..OrderInput::default()
    };
    let order = save(
        &mut db,
        &placed(HELPER, 5, 0),
        &build(&input, &rules),
        &rules,
    )
    .unwrap();

    assert_eq!(discount_rows(&db, HELPER, 5, order), vec![]);
    assert_eq!(grand_total(&db, HELPER, 5, order), "10.00");
    // The perfume starts order 1 of campaign 6: 30.00 - 1.50.
    assert_eq!(
        discount_rows(&db, HELPER, 6, 1),
        vec![pair("Regular Items", "-1.50")]
    );
    assert_eq!(grand_total(&db, HELPER, 6, 1), "28.50");
}

#[test]
fn avf_052_the_discounts_can_be_asked_for_without_saving_an_order() {
    let mut db = database_with_a_helper();
    save_items(
        &mut db,
        &placed(FIRST_CHILD, 5, HELPER),
        vec![
            typed("Lipstick", 2, "7.50", "R"),
            typed("Gift Set", 1, "20.00", "F"),
        ],
    );

    let found: Vec<(String, Money)> = helper_discounts(&db, HELPER, campaign(5))
        .unwrap()
        .into_iter()
        .map(|discount| (discount.earnings_description, discount.amount))
        .collect();
    assert_eq!(
        found,
        vec![
            ("Fixed".to_owned(), m("-1.00")),
            ("Regular Items".to_owned(), m("-1.50")),
        ]
    );
    assert_eq!(
        helper_discounts(&db, FIRST_CHILD, campaign(5)).unwrap(),
        vec![]
    );
    // A customer number nobody has: nothing, and no error.
    assert_eq!(helper_discounts(&db, 99, campaign(5)).unwrap(), vec![]);
}

#[test]
fn avf_052_a_built_order_knows_no_helper_rows_until_it_is_saved() {
    // `build` has no database, so the kind is only ever seen on rows
    // that were saved.
    let rules = plain();
    let input = OrderInput {
        items: vec![item("Soap", 1, "10.00")],
        ..OrderInput::default()
    };
    let built = build(&input, &rules);
    assert!(built.first(RowKind::HelperDiscount).is_none());
    assert_eq!(RowKind::HelperDiscount.flag(), "HELPERDISC");
}
