//! Payments and balances.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use av4_core::Money;
use av4_core::order::{OrderInput, OrderRules, build, save};
use av4_core::payments::{self, OrderKey, Payment, Sums, balance_label, balance_lines};
use common::{campaign, item, m, new_database, placement};
use rusqlite::Connection;

fn pay(amount: &str) -> Payment {
    Payment {
        amount: m(amount),
        auto_negative: true,
        date: "2007-03-20T12:00:00".to_owned(),
        kind: "Check".to_owned(),
        check_number: "1041".to_owned(),
        delivered: true,
        banked: false,
    }
}

/// Saves an order of one item for customer 1 and returns its key. With
/// the default 0.75 processing charge the total is the price plus 0.75.
fn order_of(db: &mut Connection, campaign_number: u16, price: &str) -> OrderKey {
    let built = build(
        &OrderInput {
            items: vec![item("Perfume", 1, price)],
            ..OrderInput::default()
        },
        &OrderRules::default(),
    );
    let order = save(
        db,
        &placement(campaign_number),
        &built,
        &OrderRules::default(),
    )
    .unwrap();
    OrderKey {
        customer: 1,
        campaign: campaign(campaign_number),
        order,
    }
}

#[test]
fn avf_060_a_payment_comes_off_what_the_order_owes() {
    let mut db = new_database();
    let key = order_of(&mut db, 5, "30.00");
    assert_eq!(payments::sums(&db, key).unwrap().balance(), m("30.75"));

    payments::record(&db, key, &pay("20.00")).unwrap();
    let stored: (i64, String, String) = db
        .query_row(
            "SELECT amount, type, check_number FROM payments",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    assert_eq!(
        stored,
        (m("-20.00").raw(), "Check".to_owned(), "1041".to_owned())
    );

    let sums = payments::sums(&db, key).unwrap();
    assert_eq!(sums.order_total, m("30.75"));
    assert_eq!(sums.order_payments, m("-20.00"));
    assert_eq!(sums.balance(), m("10.75"));

    payments::record(&db, key, &pay("10.75")).unwrap();
    assert_eq!(payments::sums(&db, key).unwrap().balance(), m("0"));
}

#[test]
fn avf_060_a_payment_counts_only_for_its_own_order() {
    let mut db = new_database();
    let first = order_of(&mut db, 5, "30.00");
    let second = order_of(&mut db, 5, "10.00");
    payments::record(&db, first, &pay("30.75")).unwrap();
    assert_eq!(payments::sums(&db, first).unwrap().balance(), m("0"));
    assert_eq!(payments::sums(&db, second).unwrap().balance(), m("10.75"));
}

#[test]
fn avf_061_a_balance_is_named_paid_in_full_credit_due_or_balance_due() {
    assert_eq!(balance_label(m("0")), "**  Paid In Full");
    assert_eq!(balance_label(m("-0.01")), "**  Credit Due");
    assert_eq!(balance_label(m("0.01")), "**  Balance Due ");

    let sums = Sums {
        order_total: m("30.75"),
        order_payments: m("-40.00"),
        ..Sums::default()
    };
    assert_eq!(
        balance_lines(sums, false),
        [
            ("**  Payment".to_owned(), m("-40.00")),
            ("**  Credit Due".to_owned(), m("-9.25"))
        ]
    );
}

#[test]
fn avf_062_what_is_owed_from_earlier_campaigns_can_be_shown() {
    let mut db = new_database();
    let last_year = OrderKey {
        customer: 1,
        campaign: av4_core::campaign::Campaign {
            year: 2006,
            number: 26,
        },
        order: 1,
    };
    let mut place = placement(26);
    place.campaign = last_year.campaign;
    let built = build(
        &OrderInput {
            items: vec![item("Perfume", 1, "9.25")],
            ..OrderInput::default()
        },
        &OrderRules::default(),
    );
    save(&mut db, &place, &built, &OrderRules::default()).unwrap();
    let earlier = order_of(&mut db, 4, "50.00");
    payments::record(&db, earlier, &pay("10.00")).unwrap();
    let current = order_of(&mut db, 5, "30.00");
    payments::record(&db, current, &pay("30.75")).unwrap();
    let later = order_of(&mut db, 6, "99.00");
    payments::record(&db, later, &pay("1.00")).unwrap();

    let sums = payments::sums(&db, current).unwrap();
    assert_eq!(
        sums.previous_orders,
        m("60.75"),
        "10.00 from 2006 and 50.75 from campaign 4"
    );
    assert_eq!(sums.previous_payments, m("-10.00"));
    assert_eq!(sums.previous_balance(), m("50.75"));
    assert_eq!(
        sums.combined_balance(),
        m("50.75"),
        "campaign 6 is not counted yet"
    );

    let lines = balance_lines(sums, true);
    let shown: Vec<(&str, Money)> = lines
        .iter()
        .map(|(label, amount)| (label.as_str(), *amount))
        .collect();
    assert_eq!(
        shown,
        [
            ("**  Payment", m("-30.75")),
            ("**  Paid In Full", m("0")),
            ("------------------------------", m("0")),
            ("**  Previous Campaign Balance", m("50.75")),
            ("**  Combined Campaign Balance", m("50.75")),
        ]
    );
    assert_eq!(
        balance_lines(sums, false).len(),
        2,
        "hidden unless Options says to show balances"
    );
}

#[test]
fn avf_062_no_earlier_balance_lines_when_nothing_is_owed_anywhere() {
    let sums = Sums {
        order_total: m("30.75"),
        order_payments: m("-30.75"),
        ..Sums::default()
    };
    assert_eq!(balance_lines(sums, true).len(), 2);
    let owing = Sums {
        order_total: m("30.75"),
        ..Sums::default()
    };
    assert_eq!(
        balance_lines(owing, true).len(),
        5,
        "this order's own balance is enough to show them"
    );
}

#[test]
fn avf_063_payments_are_numbered_within_a_customers_campaign() {
    let mut db = new_database();
    let first = order_of(&mut db, 5, "30.00");
    let second = order_of(&mut db, 5, "10.00");
    let other_campaign = order_of(&mut db, 6, "10.00");
    assert_eq!(payments::record(&db, first, &pay("1.00")).unwrap(), 1);
    assert_eq!(payments::record(&db, second, &pay("1.00")).unwrap(), 2);
    assert_eq!(payments::record(&db, first, &pay("1.00")).unwrap(), 3);
    assert_eq!(
        payments::record(&db, other_campaign, &pay("1.00")).unwrap(),
        1
    );
    assert_eq!(payments::next_sequence(&db, 1, campaign(5)).unwrap(), 4);
}

#[test]
fn avf_064_a_payment_is_kept_as_a_negative_amount() {
    let mut db = new_database();
    let key = order_of(&mut db, 5, "30.00");
    // Ticked: negative whatever sign was typed.
    payments::record(&db, key, &pay("20.00")).unwrap();
    payments::record(&db, key, &pay("-5.00")).unwrap();
    let stored: Vec<i64> = db
        .prepare("SELECT amount FROM payments ORDER BY sequence")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(stored, [m("-20.00").raw(), m("-5.00").raw()]);
    assert_eq!(payments::sums(&db, key).unwrap().balance(), m("5.75"));
    assert_eq!(payments::stored_amount(m("0"), true), m("0"));
}

#[test]
fn avf_064_a_refund_is_typed_with_the_negative_sign_box_unticked() {
    let mut db = new_database();
    let key = order_of(&mut db, 5, "30.00");
    let refund = Payment {
        auto_negative: false,
        ..pay("4.00")
    };
    payments::record(&db, key, &refund).unwrap();
    assert_eq!(payments::sums(&db, key).unwrap().order_payments, m("4.00"));
    assert_eq!(payments::stored_amount(m("-4.00"), false), m("-4.00"));
}

#[test]
fn avf_060_the_customers_screen_adds_a_campaigns_orders_together() {
    let mut db = new_database();
    let none = payments::campaign_sums(&db, 1, campaign(5)).unwrap();
    assert_eq!(none.total_caption(), "Order Total");
    assert_eq!(none.net_due(), m("0"));

    let earlier = order_of(&mut db, 4, "50.00");
    payments::record(&db, earlier, &pay("10.00")).unwrap();
    let first = order_of(&mut db, 5, "30.00");
    assert_eq!(
        payments::campaign_sums(&db, 1, campaign(5))
            .unwrap()
            .total_caption(),
        "Order Total"
    );
    let second = order_of(&mut db, 5, "10.00");
    payments::record(&db, first, &pay("30.75")).unwrap();
    payments::record(&db, second, &pay("5.00")).unwrap();
    order_of(&mut db, 6, "99.00");

    let sums = payments::campaign_sums(&db, 1, campaign(5)).unwrap();
    assert_eq!(sums.order_count, 2);
    assert_eq!(sums.total_caption(), "2 Orders Total");
    assert_eq!(sums.orders_total, m("41.50"));
    assert_eq!(sums.payments_total, m("-35.75"));
    assert_eq!(sums.previous_balance(), m("40.75"));
    assert_eq!(sums.net_due(), m("46.50"));
}
