//! The payments part of the Customers screen, with made-up customers.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use av4_core::campaign::Campaign;
use av4_core::payments::{campaign_sums, stored_amount};
use av4_core::payments_tab::{PaidInFull, new_row, order_exists, pay_in_full, previous_balances};
use common::{campaign, m, new_database};
use rusqlite::{Connection, params};

const TODAY: &str = "2007-03-20T00:00:00";

/// An order as it is kept: an item line and the grand total.
fn order(db: &Connection, campaign: Campaign, number: i64, total: &str) {
    for (sequence, flag, amount) in [(1, "ITEM", "1.00"), (2, "TOTAL", total)] {
        db.execute(
            "INSERT INTO orders (customer_number, campaign_year, campaign_number, order_number,
                                 sequence_number, internal_flag, unit_total)
             VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                campaign.year,
                campaign.number,
                number,
                sequence,
                flag,
                m(amount).raw()
            ],
        )
        .unwrap();
    }
}

fn payment(db: &Connection, campaign: Campaign, order: i64, sequence: i64, amount: &str) {
    db.execute(
        "INSERT INTO payments (customer_number, campaign_year, campaign_number, order_number,
                               sequence, amount, type)
         VALUES (1, ?1, ?2, ?3, ?4, ?5, 'Cash')",
        params![
            campaign.year,
            campaign.number,
            order,
            sequence,
            m(amount).raw()
        ],
    )
    .unwrap();
}

/// Every payment: order, sequence, amount, date and kind.
fn payments(db: &Connection) -> Vec<(i64, i64, i64, Option<String>, String)> {
    db.prepare(
        "SELECT order_number, sequence, amount, date, type FROM payments
         ORDER BY campaign_number, sequence, order_number",
    )
    .unwrap()
    .query_map([], |row| {
        Ok((
            row.get(0)?,
            row.get(1)?,
            row.get(2)?,
            row.get(3)?,
            row.get(4)?,
        ))
    })
    .unwrap()
    .map(Result::unwrap)
    .collect()
}

#[test]
fn avf_064_paid_in_full_pays_each_order_of_the_campaign_its_total() {
    let mut db = new_database();
    order(&db, campaign(5), 1, "30.75");
    order(&db, campaign(5), 3, "12.50");
    order(&db, campaign(4), 1, "99.00");

    let done = pay_in_full(&mut db, 1, campaign(5), TODAY).unwrap();

    assert_eq!(done.paid, [1, 3]);
    let full = |order, sequence, amount| {
        (
            order,
            sequence,
            m(amount).raw(),
            Some(TODAY.to_owned()),
            "PAID IN FULL".to_owned(),
        )
    };
    assert_eq!(payments(&db), [full(1, 1, "-30.75"), full(3, 2, "-12.50")]);
    let sums = campaign_sums(&db, 1, campaign(5)).unwrap();
    assert!((sums.orders_total + sums.payments_total).is_zero());
}

#[test]
fn avf_064_paid_in_full_twice_pays_once() {
    let mut db = new_database();
    order(&db, campaign(5), 1, "30.75");
    pay_in_full(&mut db, 1, campaign(5), TODAY).unwrap();

    let again = pay_in_full(&mut db, 1, campaign(5), TODAY).unwrap();

    assert_eq!(
        again,
        PaidInFull {
            paid: vec![],
            number_taken: vec![1]
        }
    );
    assert_eq!(payments(&db).len(), 1);
}

#[test]
fn avf_064_paid_in_full_leaves_out_an_order_whose_number_is_taken() {
    let mut db = new_database();
    order(&db, campaign(5), 1, "30.00");
    order(&db, campaign(5), 2, "20.00");
    payment(&db, campaign(5), 1, 1, "-10.00");

    let done = pay_in_full(&mut db, 1, campaign(5), TODAY).unwrap();

    assert_eq!((done.paid, done.number_taken), (vec![2], vec![1]));
    let kept: Vec<_> = payments(&db).iter().map(|p| (p.0, p.1, p.2)).collect();
    assert_eq!(kept, [(1, 1, m("-10.00").raw()), (2, 2, m("-20.00").raw())]);
}

#[test]
fn avf_062_previous_balances_list_each_campaign_that_left_one() {
    let db = new_database();
    let last_year = Campaign {
        year: 2006,
        number: 26,
    };
    order(&db, last_year, 1, "1234.50");
    order(&db, campaign(2), 1, "20.00");
    payment(&db, campaign(2), 1, 1, "-20.00");
    order(&db, campaign(3), 1, "10.00");
    payment(&db, campaign(3), 1, 1, "-15.25");
    order(&db, campaign(5), 1, "40.00");
    order(&db, campaign(6), 1, "50.00");

    assert_eq!(
        previous_balances(&db, 1, campaign(5)).unwrap(),
        "Year:2006 / C#:26 / $1,234.50\r\nYear:2007 / C#:3 / ($5.25)\r\n"
    );
}

#[test]
fn avf_062_previous_balances_say_when_there_are_none() {
    let db = new_database();
    assert_eq!(
        previous_balances(&db, 1, campaign(5)).unwrap(),
        "No Previous Balances"
    );
    payment(&db, campaign(3), 1, 1, "-15.25");
    assert_eq!(
        previous_balances(&db, 1, campaign(5)).unwrap(),
        "No Previous Orders"
    );
    // What one campaign owes and another is owed comes to nothing, and
    // the original looked only at the sum.
    order(&db, campaign(2), 1, "15.25");
    assert_eq!(
        previous_balances(&db, 1, campaign(5)).unwrap(),
        "No Previous Balances"
    );
}

#[test]
fn avf_060_a_payment_is_only_for_one_of_the_customers_orders() {
    let db = new_database();
    order(&db, campaign(5), 2, "30.00");
    assert!(order_exists(&db, 1, campaign(5), 2).unwrap());
    assert!(!order_exists(&db, 1, campaign(5), 1).unwrap());
    assert!(!order_exists(&db, 1, campaign(4), 2).unwrap());
    assert!(!order_exists(&db, 2, campaign(5), 2).unwrap());
}

#[test]
fn avf_063_a_new_row_starts_with_today_and_the_next_number() {
    let db = new_database();
    payment(&db, campaign(5), 1, 4, "-1.00");

    let mut row = new_row(&db, 1, campaign(5), TODAY).unwrap();
    assert_eq!((row.order, row.sequence), (None, 5));
    assert!(row.amount.is_zero());
    assert_eq!(row.date, TODAY);
    assert_eq!((row.kind.as_str(), row.check_number.as_str()), ("", ""));

    row.choose_order(2, m("30.75"));
    assert_eq!((row.order, row.amount), (Some(2), m("30.75")));
    assert_eq!(row.kind, "PAID IN FULL");
    assert_eq!(stored_amount(row.amount, true), m("-30.75"));
}
