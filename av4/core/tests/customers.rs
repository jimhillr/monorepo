//! Customers: numbers, starting values, removal and typed text.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use av4_core::customer::{self, Deleted};
use av4_core::order::{self, OrderInput, OrderRules};
use av4_core::payments::{self, OrderKey, Payment};
use av4_core::text;
use common::{campaign, item, m, new_database, placement};

const NOW: &str = "2007-03-17T09:30:00";

#[test]
fn avf_020_a_new_customer_gets_the_lowest_unused_number() {
    let mut db = new_database();
    assert_eq!(customer::next_number(&db).unwrap(), 1);
    for expected in 1..=4 {
        assert_eq!(customer::create(&mut db, NOW).unwrap(), expected);
    }
    customer::delete(&mut db, 2).unwrap();
    customer::delete(&mut db, 3).unwrap();
    assert_eq!(
        customer::create(&mut db, NOW).unwrap(),
        2,
        "the gap is filled first"
    );
    assert_eq!(customer::create(&mut db, NOW).unwrap(), 3);
    assert_eq!(customer::create(&mut db, NOW).unwrap(), 5);
}

#[test]
fn avf_021_a_new_customer_starts_with_the_legacy_values() {
    let mut db = new_database();
    let number = customer::create(&mut db, NOW).unwrap();
    let row: (String, String, i64, String, String, String, String, i64) = db
        .query_row(
            "SELECT first_name, last_name, number_of_books, status, label_flag,
                    processing_charge, since_date, discount_percent
             FROM customers WHERE number = ?1",
            [number],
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
            "New Customer".to_owned(),
            String::new(),
            1,
            "Active".to_owned(),
            "Y".to_owned(),
            "Y".to_owned(),
            NOW.to_owned(),
            0
        )
    );
    let mut statement = db
        .prepare(
            "SELECT earnings_type_code, earnings_percent FROM helper_percents
             WHERE customer_number = ?1 ORDER BY earnings_type_code",
        )
        .unwrap();
    let helper: Vec<(String, i64)> = statement
        .query_map([number], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(helper, [("F".to_owned(), 0), ("R".to_owned(), 0)]);
}

#[test]
fn avf_022_deleting_a_customer_removes_everything_about_them() {
    let mut db = new_database();
    let keep = customer::create(&mut db, NOW).unwrap();
    let gone = customer::create(&mut db, NOW).unwrap();
    for number in [keep, gone] {
        let built = order::build(
            &OrderInput {
                items: vec![item("Lipstick", 1, "10.00")],
                ..OrderInput::default()
            },
            &OrderRules::default(),
        );
        let mut place = placement(5);
        place.customer = number;
        let order_number = order::save(&mut db, &place, &built, &OrderRules::default()).unwrap();
        let key = OrderKey {
            customer: number,
            campaign: campaign(5),
            order: order_number,
        };
        let payment = Payment {
            amount: m("5"),
            auto_negative: true,
            date: NOW.to_owned(),
            kind: "Cash".to_owned(),
            check_number: String::new(),
            delivered: false,
            banked: false,
        };
        payments::record(&db, key, &payment).unwrap();
        db.execute(
            "INSERT INTO notes (customer_number, detail) VALUES (?1, 'Likes pink')",
            [number],
        )
        .unwrap();
        db.execute(
            "INSERT INTO comments (customer_number, campaign_year, campaign_number, type, line0)
             VALUES (?1, 2007, 5, 'ORDER', 'Leave at the side door')",
            [number],
        )
        .unwrap();
        db.execute(
            "INSERT INTO dates (customer_number, date, description) VALUES (?1, '2007-06-01', 'Birthday')",
            [number],
        )
        .unwrap();
    }

    let deleted = customer::delete(&mut db, gone).unwrap();
    assert_eq!(
        deleted,
        Deleted {
            customers: 1,
            order_rows: 6,
            payments: 1,
            notes: 1,
            comments: 1,
            dates: 1,
            helper_percents: 2
        }
    );
    for table in [
        "orders",
        "payments",
        "notes",
        "comments",
        "dates",
        "helper_percents",
    ] {
        let (theirs, others): (i64, i64) = db
            .query_row(
                &format!(
                    "SELECT COALESCE(SUM(customer_number = ?1), 0), COALESCE(SUM(customer_number = ?2), 0)
                     FROM {table}"
                ),
                [gone, keep],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert_eq!(theirs, 0, "{table} still holds the deleted customer");
        assert!(others > 0, "{table} lost the other customer's rows");
    }
    assert_eq!(
        customer::delete(&mut db, gone).unwrap(),
        Deleted::default(),
        "nothing left to delete"
    );
}

#[test]
fn avf_023_names_keep_their_apostrophes_and_quotes() {
    let mut db = new_database();
    let number = customer::create(&mut db, NOW).unwrap();
    let typed = "Mary \"Mae\" O'Brien; DROP TABLE customers";
    db.execute(
        "UPDATE customers SET last_name = ?1 WHERE number = ?2",
        rusqlite::params![typed, number],
    )
    .unwrap();
    let stored: String = db
        .query_row(
            "SELECT last_name FROM customers WHERE number = ?1",
            [number],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(stored, typed);
}

#[test]
fn avf_024_number_boxes_keep_only_the_number() {
    assert_eq!(text::digits_and_points("(555) 123-4567"), "5551234567");
    assert_eq!(text::digits_and_points("$1,234.50"), "1234.50");
    assert_eq!(text::digits_and_points("abc"), "");
    assert_eq!(text::signed_digits_and_points("12"), "+12");
    assert_eq!(text::signed_digits_and_points("12-"), "-12");
    assert_eq!(text::signed_digits_and_points("- 3.5 pts"), "-3.5");
    assert_eq!(text::typed_money("$1,234.50"), Some(m("1234.50")));
    assert_eq!(text::typed_money("-5"), Some(m("-5")));
    assert_eq!(text::typed_money("5-"), Some(m("-5")), "a minus after it");
    assert_eq!(text::typed_money(" 7 "), Some(m("7")));
    assert_eq!(
        text::typed_money("free"),
        None,
        "the original showed an error"
    );
    assert_eq!(text::typed_money("1-2"), None);
    assert_eq!(text::typed_money("1.23456"), Some(m("1.2346")));
    assert_eq!(text::typed_money("1.23445"), Some(m("1.2344")));
}

#[test]
fn avf_113_an_evaluation_copy_is_over_its_limit_past_ten_customers() {
    let mut db = new_database();
    for _ in 0..10 {
        customer::create(&mut db, NOW).unwrap();
    }
    assert!(
        !customer::evaluation_limit_reached(&db).unwrap(),
        "ten is allowed"
    );
    customer::create(&mut db, NOW).unwrap();
    assert!(
        customer::evaluation_limit_reached(&db).unwrap(),
        "eleven is over"
    );
}
