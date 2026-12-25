//! Earnings for a campaign (the original's Earnings report).
//!
//! Every order line here is made up. The expected figures are worked out
//! by hand from `Ms_Earnings` in `Av4_ActiveReports.frm`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use av4_core::earnings::{self, Earnings, Helpers, Line, Selection};
use common::{m, new_database};
use rusqlite::{Connection, params};

/// One saved row of an order, with only what the earnings sums read.
struct Sold {
    year: u16,
    campaign: u16,
    customer: i64,
    kind: &'static str,
    earnings_type: &'static str,
    total: &'static str,
    back_order: &'static str,
    helper: i64,
}

impl Default for Sold {
    fn default() -> Sold {
        Sold {
            year: 2007,
            campaign: 5,
            customer: 1,
            kind: "DETAIL",
            earnings_type: "R",
            total: "0",
            back_order: "",
            helper: 0,
        }
    }
}

/// An item of an earnings type, sold in campaign 5 of 2007.
fn sold(earnings_type: &'static str, total: &'static str) -> Sold {
    Sold {
        earnings_type,
        total,
        ..Sold::default()
    }
}

fn add(db: &Connection, row: &Sold) {
    let next: i64 = db
        .query_row(
            "SELECT COALESCE(MAX(sequence_number), 0) + 1 FROM orders",
            [],
            |r| r.get(0),
        )
        .unwrap();
    db.execute(
        "INSERT INTO orders (customer_number, campaign_year, campaign_number,
             order_number, sequence_number, internal_flag, earnings_flag,
             unit_total, backorder_flag, business_helper_number)
         VALUES (?1, ?2, ?3, 1, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            row.customer,
            row.year,
            row.campaign,
            next,
            row.kind,
            row.earnings_type,
            m(row.total).raw(),
            row.back_order,
            row.helper,
        ],
    )
    .unwrap();
}

/// A new database with these rows in it.
fn database_with(rows: &[Sold]) -> Connection {
    let db = new_database();
    for row in rows {
        add(&db, row);
    }
    db
}

/// Adds an earnings type with one or two levels.
fn add_type(db: &Connection, code: &str, in_sales_total: &str, levels: &[(&str, &str)]) {
    db.execute(
        "INSERT INTO earnings (type_code, include_in_sales_total, description)
         VALUES (?1, ?2, ?3)",
        params![code, in_sales_total, format!("Type {code}")],
    )
    .unwrap();
    for (index, (level, percent)) in levels.iter().enumerate() {
        db.execute(
            &format!(
                "UPDATE earnings SET level_{0} = ?1, percent_{0} = ?2 WHERE type_code = ?3",
                index + 1
            ),
            params![m(level).raw(), m(percent).raw(), code],
        )
        .unwrap();
    }
}

/// Campaign 5 of 2007, returns left out, every customer.
fn campaign_5() -> Selection {
    Selection {
        year: Some(2007),
        campaign: Some(5),
        include_returns: false,
        helpers: Helpers::All,
    }
}

fn worked_out(db: &Connection) -> Earnings {
    earnings::earnings(db, &campaign_5()).unwrap()
}

fn line<'a>(result: &'a Earnings, code: &str) -> &'a Line {
    result
        .lines
        .iter()
        .find(|line| line.type_code == code)
        .expect("a line for the earnings type")
}

#[test]
fn avf_091_total_sales_add_the_types_marked_for_the_sales_total() {
    let db = database_with(&[
        sold("R", "60.00"),
        sold("R", "40.00"),
        sold("F", "50.00"),
        sold("X", "30.00"),
    ]);
    add_type(&db, "X", "N", &[("100.00", "10"), ("200.00", "15")]);

    let result = worked_out(&db);

    // 100.00 of Regular Items and 50.00 of Fixed; type X is not marked.
    assert_eq!(result.sales_total, m("150.00"));
    assert_eq!(line(&result, "R").sales, m("100.00"));
    assert_eq!(line(&result, "F").sales, m("50.00"));
    assert_eq!(line(&result, "X").sales, m("30.00"));
}

#[test]
fn avf_091_the_one_sales_total_picks_the_level_in_each_types_own_table() {
    let db = database_with(&[sold("R", "100.00"), sold("F", "50.00"), sold("X", "30.00")]);
    add_type(&db, "X", "N", &[("100.00", "10"), ("200.00", "15")]);

    let result = worked_out(&db);

    // 150.00 is over Regular Items' 134.99 and within its 269.99: 30%.
    let regular = line(&result, "R");
    assert_eq!(regular.description, "Regular Items");
    assert_eq!(regular.percent, m("30"));
    assert_eq!(regular.earnings, m("30.00"));
    // Fixed pays 20% whatever the sales.
    let fixed = line(&result, "F");
    assert_eq!(fixed.description, "Fixed");
    assert_eq!(fixed.percent, m("20"));
    assert_eq!(fixed.earnings, m("10.00"));
    // Type X is read at 150.00 too, not at its own 30.00: 15% of 30.00.
    let other = line(&result, "X");
    assert_eq!(other.percent, m("15"));
    assert_eq!(other.earnings, m("4.50"));
}

#[test]
fn avf_091_a_level_is_reached_up_to_and_including_its_amount() {
    for (sales, percent, earned) in [
        ("24.99", "0", "0.00"),
        ("25.00", "20", "5.00"),
        ("134.99", "20", "27.00"),
        ("135.00", "30", "40.50"),
        ("1500.00", "50", "750.00"),
    ] {
        let db = database_with(&[sold("R", sales)]);
        let result = worked_out(&db);
        let regular = line(&result, "R");
        assert_eq!(regular.percent, m(percent), "percent at {sales}");
        assert_eq!(regular.earnings, m(earned), "earnings at {sales}");
    }
}

#[test]
fn avf_091_sales_over_a_types_last_level_earn_nothing() {
    let db = database_with(&[sold("R", "150.00"), sold("X", "30.00")]);
    add_type(&db, "X", "N", &[("100.00", "10")]);

    let other_line = worked_out(&db);
    let other = line(&other_line, "X");

    assert_eq!(other.percent, m("0"));
    assert_eq!(other.earnings, m("0.00"));
}

#[test]
fn avf_091_earnings_round_to_the_cent_as_the_original_did() {
    // The original worked the percent out in binary, so a half cent on
    // paper can sit a hair to either side: 43.155 and 1.035 come out just
    // under, where rounding the decimal would give 43.16 and 1.04.
    for (percent, sales, earned) in [
        ("35", "12.30", "4.30"),
        ("45", "12.30", "5.54"),
        ("35", "123.30", "43.15"),
        ("45", "2.30", "1.03"),
        ("45", "0.10", "0.05"),
    ] {
        let db = database_with(&[sold("Y", sales)]);
        add_type(&db, "Y", "Y", &[("999999.99", percent)]);

        let result = worked_out(&db);

        assert_eq!(
            line(&result, "Y").earnings,
            m(earned),
            "{percent}% of {sales}"
        );
    }
}

#[test]
fn avf_091_lines_flagged_p_are_left_out() {
    let db = database_with(&[
        sold("R", "100.00"),
        Sold {
            back_order: "P",
            ..sold("R", "40.00")
        },
        Sold {
            back_order: "B",
            ..sold("R", "10.00")
        },
    ]);

    let result = worked_out(&db);

    assert_eq!(result.sales_total, m("110.00"));
    assert_eq!(line(&result, "R").sales, m("110.00"));
}

#[test]
fn avf_091_returns_count_only_when_asked_for() {
    let db = database_with(&[
        sold("R", "100.00"),
        sold("R", "-30.00"),
        sold("F", "50.00"),
        sold("F", "-50.00"),
    ]);

    let without = worked_out(&db);
    assert_eq!(without.sales_total, m("150.00"));
    assert_eq!(line(&without, "R").sales, m("100.00"));
    assert_eq!(line(&without, "R").earnings, m("30.00"));

    let with = earnings::earnings(
        &db,
        &Selection {
            include_returns: true,
            ..campaign_5()
        },
    )
    .unwrap();
    // 70.00 of Regular Items and nothing of Fixed: 20% at 70.00.
    assert_eq!(with.sales_total, m("70.00"));
    assert_eq!(line(&with, "R").sales, m("70.00"));
    assert_eq!(line(&with, "R").earnings, m("14.00"));
    assert_eq!(line(&with, "F").sales, m("0.00"));
    assert_eq!(line(&with, "F").earnings, m("0.00"));
}

#[test]
fn avf_091_only_item_rows_are_sales() {
    let db = database_with(&[
        sold("R", "100.00"),
        Sold {
            kind: "SUBTOTAL",
            ..sold("R", "100.00")
        },
        Sold {
            kind: "TOTAL",
            ..sold("R", "108.00")
        },
    ]);

    let result = worked_out(&db);

    assert_eq!(result.sales_total, m("100.00"));
    assert_eq!(result.lines.len(), 1);
}

#[test]
fn avf_091_an_unknown_earnings_type_is_listed_and_earns_nothing() {
    let db = database_with(&[sold("R", "100.00"), sold("Q", "20.00")]);

    let result = worked_out(&db);

    assert_eq!(result.sales_total, m("100.00"), "Q is not in the total");
    let unknown = line(&result, "Q");
    assert_eq!(unknown.description, "Missing Description");
    assert_eq!(unknown.sales, m("20.00"));
    assert_eq!(unknown.percent, m("0"));
    assert_eq!(unknown.earnings, m("0.00"));
}

#[test]
fn avf_091_earnings_are_for_the_chosen_campaign_year_or_all_of_them() {
    let db = database_with(&[
        sold("R", "100.00"),
        Sold {
            campaign: 6,
            ..sold("R", "40.00")
        },
        Sold {
            year: 2006,
            ..sold("R", "500.00")
        },
    ]);

    assert_eq!(worked_out(&db).sales_total, m("100.00"));

    let whole_year = Selection {
        campaign: None,
        ..campaign_5()
    };
    assert_eq!(
        earnings::earnings(&db, &whole_year).unwrap().sales_total,
        m("140.00")
    );

    let campaign_5_of_every_year = Selection {
        year: None,
        ..campaign_5()
    };
    assert_eq!(
        earnings::earnings(&db, &campaign_5_of_every_year)
            .unwrap()
            .sales_total,
        m("600.00")
    );

    let everything = Selection {
        year: None,
        campaign: None,
        ..campaign_5()
    };
    let all = earnings::earnings(&db, &everything).unwrap();
    assert_eq!(all.sales_total, m("640.00"));
    // 640.00 is within Regular Items' 874.99: 40%.
    assert_eq!(line(&all, "R").earnings, m("256.00"));
}

#[test]
fn avf_091_earnings_can_be_for_customers_with_or_without_a_helper() {
    let db = database_with(&[
        sold("R", "100.00"),
        Sold {
            customer: 2,
            helper: 7,
            ..sold("R", "40.00")
        },
        Sold {
            customer: 3,
            helper: 9,
            ..sold("R", "10.00")
        },
    ]);
    let sales_for = |helpers| {
        earnings::earnings(
            &db,
            &Selection {
                helpers,
                ..campaign_5()
            },
        )
        .unwrap()
        .sales_total
    };

    assert_eq!(sales_for(Helpers::All), m("150.00"));
    assert_eq!(sales_for(Helpers::WithoutHelper), m("100.00"));
    assert_eq!(sales_for(Helpers::WithHelper), m("50.00"));
    assert_eq!(sales_for(Helpers::Helper(7)), m("40.00"));
    assert_eq!(sales_for(Helpers::Helper(8)), m("0.00"));
}

#[test]
fn avf_091_the_lines_are_in_type_order_and_add_up() {
    let db = database_with(&[sold("R", "100.00"), sold("X", "30.00"), sold("F", "50.00")]);
    add_type(&db, "X", "N", &[("100.00", "10"), ("200.00", "15")]);

    let result = worked_out(&db);

    let codes: Vec<&str> = result
        .lines
        .iter()
        .map(|line| line.type_code.as_str())
        .collect();
    assert_eq!(codes, ["F", "R", "X"]);
    // The report's last line: every type's sales, and every type's earnings.
    assert_eq!(result.total_sales(), m("180.00"));
    assert_eq!(result.total_earnings(), m("44.50"));
}

#[test]
fn avf_091_a_campaign_with_no_orders_has_no_earnings() {
    let db = new_database();

    let result = worked_out(&db);

    assert_eq!(result.sales_total, m("0"));
    assert!(result.lines.is_empty());
    assert_eq!(result.total_earnings(), m("0"));
}

#[test]
fn avf_091_the_report_says_which_campaign_and_which_total_it_used() {
    let db = database_with(&[sold("R", "1100.00"), sold("F", "134.50")]);

    assert_eq!(campaign_5().title(), "Campaign 5 - Year 2007");
    assert_eq!(
        Selection {
            year: None,
            campaign: None,
            ..campaign_5()
        }
        .title(),
        "Campaign All - Year All"
    );
    assert_eq!(
        worked_out(&db).range_message(),
        "The Unit Total of all orders is  $1,234.50.  This amount was used to \
         retrieve the correct percentage for each Earnings Type."
    );
}
