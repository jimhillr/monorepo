//! A year's campaign totals and the amount due to the company (the
//! original's Totals screen and Campaign Totals report).
//!
//! Every row here is made up. The expected figures are worked out by
//! hand from `Ms_CampaignTotals` in `Av4_ActiveReports.frm`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use av4_core::totals::{self, Figures};
use common::{campaign, m, new_database};
use rusqlite::{Connection, params};

/// Adds one saved row of an order: `kind` is the row's internal flag.
fn row(db: &Connection, campaign_number: u16, order: i64, kind: &str, total: &str) {
    row_in(db, 2007, campaign_number, order, kind, total, false);
}

fn row_in(
    db: &Connection,
    year: u16,
    campaign_number: u16,
    order: i64,
    kind: &str,
    total: &str,
    supplies: bool,
) {
    let next: i64 = db
        .query_row(
            "SELECT COALESCE(MAX(sequence_number), 0) + 1 FROM orders",
            [],
            |r| r.get(0),
        )
        .unwrap();
    db.execute(
        "INSERT INTO orders (customer_number, campaign_year, campaign_number,
             order_number, sequence_number, internal_flag, unit_total, supplies)
         VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            year,
            campaign_number,
            order,
            next,
            kind,
            m(total).raw(),
            supplies
        ],
    )
    .unwrap();
}

fn expense(db: &Connection, campaign_number: u16, counter: i64, amount: &str, included: bool) {
    db.execute(
        "INSERT INTO expenses (campaign_year, campaign_number, counter, description,
             amount, include_flag)
         VALUES (2007, ?1, ?2, 'Sample bags', ?3, ?4)",
        params![campaign_number, counter, m(amount).raw(), included],
    )
    .unwrap();
}

/// Two made-up orders in campaign 5 and one in campaign 6.
fn database_with_orders() -> Connection {
    let db = new_database();
    // Campaign 5, order 1.
    row(&db, 5, 1, "DETAIL", "60.00");
    row(&db, 5, 1, "DETAIL", "40.00");
    row(&db, 5, 1, "SUBTOTAL", "100.00");
    row(&db, 5, 1, "LDISCOUNT2", "-4.00");
    row(&db, 5, 1, "DISCOUNT", "-10.00");
    row(&db, 5, 1, "CHARGE", "0.75");
    row(&db, 5, 1, "TAX", "6.00");
    row(&db, 5, 1, "TAX2", "1.00");
    row(&db, 5, 1, "SPECIALCHG", "2.00");
    row(&db, 5, 1, "FLATCHG", "1.50");
    row(&db, 5, 1, "TOTAL", "97.25");
    // Campaign 5, order 2.
    row(&db, 5, 2, "DETAIL", "20.00");
    row(&db, 5, 2, "SUBTOTAL", "20.00");
    row(&db, 5, 2, "CHARGE", "0.75");
    row(&db, 5, 2, "TAX", "1.20");
    row(&db, 5, 2, "TOTAL", "21.95");
    // Campaign 6, order 1.
    row(&db, 6, 1, "DETAIL", "10.00");
    row(&db, 6, 1, "SUBTOTAL", "10.00");
    row(&db, 6, 1, "TOTAL", "10.00");
    db
}

fn figures_for(db: &Connection, number: u16) -> Figures {
    totals::campaign_totals(db, 2007)
        .unwrap()
        .into_iter()
        .find(|row| row.number == number)
        .expect("a row for the campaign")
        .figures
}

#[test]
fn avf_091_a_year_lists_its_thirty_campaigns_in_order() {
    let db = new_database();

    let rows = totals::campaign_totals(&db, 2007).unwrap();

    let numbers: Vec<u16> = rows.iter().map(|row| row.number).collect();
    assert_eq!(numbers, (1..=30).collect::<Vec<u16>>());
    assert!(rows.iter().all(|row| row.figures == Figures::default()));
}

#[test]
fn avf_091_a_campaign_adds_up_each_kind_of_order_row() {
    let db = database_with_orders();

    assert_eq!(
        figures_for(&db, 5),
        Figures {
            order_count: 2,
            sub_total: m("120.00"),
            order_discounts: m("-10.00"),
            line_item_discounts: m("-4.00"),
            processing_charge: m("1.50"),
            special_charge: m("3.50"),
            tax_1: m("7.20"),
            tax_2: m("1.00"),
            order_total: m("119.20"),
            expenses: m("0"),
            due: m("0"),
        }
    );
    assert_eq!(
        figures_for(&db, 6),
        Figures {
            order_count: 1,
            sub_total: m("10.00"),
            order_total: m("10.00"),
            ..Figures::default()
        }
    );
    assert_eq!(figures_for(&db, 7), Figures::default());
}

#[test]
fn avf_091_supplies_orders_are_left_out_of_campaign_totals() {
    let db = database_with_orders();
    row_in(&db, 2007, 5, 3, "SUBTOTAL", "15.00", true);
    row_in(&db, 2007, 5, 3, "TAX", "0.90", true);
    row_in(&db, 2007, 5, 3, "TOTAL", "15.90", true);

    let figures = figures_for(&db, 5);

    assert_eq!(figures.order_count, 2);
    assert_eq!(figures.sub_total, m("120.00"));
    assert_eq!(figures.tax_1, m("7.20"));
    assert_eq!(figures.order_total, m("119.20"));
}

#[test]
fn avf_091_campaign_totals_are_for_one_year() {
    let db = database_with_orders();
    row_in(&db, 2006, 5, 1, "SUBTOTAL", "500.00", false);
    row_in(&db, 2006, 5, 1, "TOTAL", "500.00", false);

    assert_eq!(figures_for(&db, 5).order_total, m("119.20"));
    // 2006 was never opened in this database, so it has no rows to list.
    assert!(totals::campaign_totals(&db, 2006).unwrap().is_empty());
}

#[test]
fn avf_091_only_expenses_marked_for_the_report_come_off() {
    let db = database_with_orders();
    expense(&db, 5, 1, "12.00", true);
    expense(&db, 5, 2, "3.25", true);
    expense(&db, 5, 3, "40.00", false);
    expense(&db, 6, 1, "1.00", true);

    assert_eq!(figures_for(&db, 5).expenses, m("15.25"));
    assert_eq!(figures_for(&db, 6).expenses, m("1.00"));
}

#[test]
fn avf_091_the_amount_due_is_kept_for_each_campaign() {
    let db = new_database();
    assert_eq!(totals::amount_due(&db, campaign(5)).unwrap(), m("0"));

    assert!(totals::set_amount_due(&db, campaign(5), m("61.40")).unwrap());

    assert_eq!(totals::amount_due(&db, campaign(5)).unwrap(), m("61.40"));
    assert_eq!(totals::amount_due(&db, campaign(6)).unwrap(), m("0"));
    assert_eq!(figures_for(&db, 5).due, m("61.40"));

    let listed = totals::amounts_due(&db, 2007).unwrap();
    assert_eq!(listed.len(), 30);
    assert_eq!(listed[3], (4, m("0")));
    assert_eq!(listed[4], (5, m("61.40")));
}

#[test]
fn avf_091_an_amount_due_needs_its_campaigns_row() {
    let db = new_database();
    let unopened_year = av4_core::campaign::Campaign {
        year: 1999,
        number: 5,
    };

    assert!(!totals::set_amount_due(&db, unopened_year, m("5.00")).unwrap());
    assert_eq!(totals::amount_due(&db, unopened_year).unwrap(), m("0"));
    assert!(totals::amounts_due(&db, 1999).unwrap().is_empty());
}

#[test]
fn avf_091_a_typed_amount_due_must_be_a_number() {
    assert_eq!(totals::typed_amount_due("61.4"), Some(m("61.40")));
    assert_eq!(totals::typed_amount_due(" $1,234.50 "), Some(m("1234.50")));
    assert_eq!(totals::typed_amount_due("-5"), Some(m("-5")));
    assert_eq!(totals::typed_amount_due("0"), Some(m("0")));
    // The original beeped and kept the old amount.
    assert_eq!(totals::typed_amount_due(""), None);
    assert_eq!(totals::typed_amount_due("about 60"), None);
    assert_eq!(totals::typed_amount_due("12.3.4"), None);
}

#[test]
fn avf_091_profit_is_the_order_total_less_expenses_and_the_amount_due() {
    let db = database_with_orders();
    expense(&db, 5, 1, "15.25", true);
    totals::set_amount_due(&db, campaign(5), m("61.40")).unwrap();

    // 119.20 - 15.25 - 61.40
    assert_eq!(figures_for(&db, 5).profit(), m("42.55"));
    // Nothing sold and an amount due: a loss.
    totals::set_amount_due(&db, campaign(7), m("8.00")).unwrap();
    assert_eq!(figures_for(&db, 7).profit(), m("-8.00"));
}

#[test]
fn avf_091_the_last_line_adds_up_the_year() {
    let db = database_with_orders();
    expense(&db, 5, 1, "15.25", true);
    expense(&db, 6, 1, "1.00", true);
    totals::set_amount_due(&db, campaign(5), m("61.40")).unwrap();
    totals::set_amount_due(&db, campaign(6), m("4.00")).unwrap();

    let rows = totals::campaign_totals(&db, 2007).unwrap();
    let year = totals::year_total(&rows);

    assert_eq!(
        year,
        Figures {
            order_count: 3,
            sub_total: m("130.00"),
            order_discounts: m("-10.00"),
            line_item_discounts: m("-4.00"),
            processing_charge: m("1.50"),
            special_charge: m("3.50"),
            tax_1: m("7.20"),
            tax_2: m("1.00"),
            order_total: m("129.20"),
            expenses: m("16.25"),
            due: m("65.40"),
        }
    );
    // 129.20 - 16.25 - 65.40
    assert_eq!(year.profit(), m("47.55"));
}

#[test]
fn avf_091_the_report_is_headed_with_its_year() {
    assert_eq!(totals::report_title(2007), "Campaign Totals - 2007");
}
