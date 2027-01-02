//! AVF-126: a database older than layout 18 gets the changes release
//! 5.12.8 made when it upgraded one, each at the layout it belongs to
//! (docs/legacy/layout-18.md). Every database here is made up.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use av4_import::Note;
use common::made_up::MadeUp;
use common::rows::{Cell, cents, text};
use common::{count, import, text as one_text};
use rusqlite::Connection;

/// Empties the orders and adds one row of its own for each set of
/// values, numbered from 1, all in order 1 of customer 1.
fn with_order_rows(layout: i64, rows: &[&[(&str, Cell)]]) -> MadeUp {
    let mut database = MadeUp::at(layout);
    database.table("Orders").rows.clear();
    for (sequence, values) in (1..).zip(rows) {
        let mut row = vec![
            ("Orders Customer Number", Cell::Long(1)),
            ("Orders Campaign Year", Cell::Long(2006)),
            ("Orders Campaign Number", Cell::Long(5)),
            ("Orders Order Number", Cell::Long(1)),
            ("Orders Sequence Number", Cell::Long(sequence)),
            ("Orders Internal Flag", text("DETAIL")),
        ];
        // A value of its own takes the place of the one above.
        row.retain(|(name, _)| values.iter().all(|(own, _)| own != name));
        row.extend_from_slice(values);
        database.add("Orders", &row);
    }
    database
}

/// One column of every order row, in order.
fn order_column(db: &Connection, column: &str) -> Vec<String> {
    db.prepare(&format!(
        "SELECT CAST({column} AS TEXT) FROM orders ORDER BY order_number, sequence_number"
    ))
    .unwrap()
    .query_map([], |row| row.get(0))
    .unwrap()
    .map(Result::unwrap)
    .collect()
}

const PAID: &str = "Orders Payment Delivered";

#[test]
fn avf_126_an_order_is_delivered_where_its_payment_mark_was_set() {
    let rows: [&[(&str, Cell)]; 4] = [
        &[(PAID, Cell::Long(1))],
        &[(PAID, Cell::Long(0))],
        // The clean-up reads an empty number as 0.
        &[(PAID, Cell::Null)],
        // Neither set nor clear.
        &[(PAID, Cell::Long(-1))],
    ];
    for layout in [2, 12] {
        let (db, report) = import(&with_order_rows(layout, &rows));
        assert_eq!(order_column(&db, "delivered"), ["Y", "N", "N", "Y"]);
        assert!(report.notes.contains(&Note::OrdersMarkedDelivered));
        let (db, report) = import(&with_order_rows(layout, &rows[..3]));
        assert_eq!(order_column(&db, "delivered"), ["Y", "N", "N"]);
        assert!(!report.notes.contains(&Note::OrdersMarkedDelivered));
    }
    assert_eq!(
        Note::OrdersMarkedDelivered.to_string(),
        "Due to upgrade requirements some or all delivery flags have been set to DELIVERED."
    );
}

#[test]
fn avf_126_every_order_of_a_layout_13_database_becomes_delivered() {
    // The step that reads the payment mark belongs to layout 13, so a
    // database already there only gets the one after it.
    let rows: [&[(&str, Cell)]; 2] = [&[(PAID, Cell::Long(1))], &[(PAID, Cell::Long(0))]];
    let (db, report) = import(&with_order_rows(13, &rows));
    assert_eq!(order_column(&db, "delivered"), ["Y", "Y"]);
    assert!(report.notes.contains(&Note::OrdersMarkedDelivered));
}

#[test]
fn avf_126_a_delivered_mark_from_layout_14_on_is_kept() {
    for layout in 14..=18 {
        let (db, report) = import(&with_order_rows(
            layout,
            &[
                &[("Orders Delivered", text("Y")), (PAID, Cell::Long(0))],
                &[("Orders Delivered", text("N")), (PAID, Cell::Long(1))],
            ],
        ));
        assert_eq!(order_column(&db, "delivered"), ["Y", "N"]);
        assert!(!report.notes.contains(&Note::OrdersMarkedDelivered));
    }
}

#[test]
fn avf_126_the_summary_mark_covers_the_whole_order_before_layout_15() {
    const PRINTED: &str = "Orders Summary Printed";
    let rows: [&[(&str, Cell)]; 5] = [
        &[(PRINTED, Cell::Long(-1))],
        &[(PRINTED, Cell::Long(0))],
        &[("Orders Internal Flag", text("TOTAL"))],
        // Another order, marked only on its total row.
        &[("Orders Order Number", Cell::Long(2))],
        &[
            ("Orders Order Number", Cell::Long(2)),
            ("Orders Internal Flag", text("TOTAL")),
            (PRINTED, Cell::Long(-1)),
        ],
    ];
    for layout in [5, 13, 14] {
        let (db, _) = import(&with_order_rows(layout, &rows));
        assert_eq!(
            order_column(&db, "summary_printed"),
            ["-1", "-1", "-1", "0", "0"]
        );
    }
    let (db, _) = import(&with_order_rows(15, &rows));
    assert_eq!(
        order_column(&db, "summary_printed"),
        ["-1", "0", "0", "0", "-1"]
    );
}

#[test]
fn avf_126_the_back_order_message_is_kept_twice() {
    for layout in [2, 13, 17] {
        let (db, _) = import(&with_order_rows(
            layout,
            &[&[("Orders BO Message", text("Invented message"))], &[]],
        ));
        assert_eq!(
            order_column(&db, "bo_message_original"),
            ["Invented message", ""]
        );
    }
    let (db, _) = import(&with_order_rows(
        18,
        &[&[
            ("Orders BO Message", text("Invented message")),
            ("Orders BO Message Original", text("The first one")),
        ]],
    ));
    assert_eq!(order_column(&db, "bo_message_original"), ["The first one"]);
}

#[test]
fn avf_126_stock_on_hand_moves_into_inventory() {
    for layout in [2, 13, 15] {
        let mut database = MadeUp::at(layout);
        database.table("Products").rows.clear();
        for (campaign, catalog, on_hand) in [
            (5, "33333", 4),
            (4, "33333", 1),
            (5, "44444", 0),
            (5, "55555", -2),
        ] {
            database.add(
                "Products",
                &[
                    ("Products Campaign Year", Cell::Long(2006)),
                    ("Products Campaign Number", Cell::Long(campaign)),
                    ("Products Catalog Number", text(catalog)),
                    ("Products Description", text("Invented cream")),
                    ("Products Shade Color Fragrance", text("Blue")),
                    ("Products Size", text("2 oz")),
                    ("Products Last Price", cents(725)),
                    ("Products Reg Price", cents(900)),
                    ("Products Quanity On Hand", Cell::Long(on_hand)),
                    ("Products Baseline Update", text("Y")),
                ],
            );
        }
        let (db, _) = import(&database);
        let stock = "SELECT COUNT(*) FROM inventory WHERE catalog_number = '33333'
             AND description = 'Invented cream' AND shade_color_fragrance = 'Blue'
             AND size = '2 oz' AND price = 72500 AND sold_to_qty = 0 AND delete_flag = 0
             AND notes = '' AND category = '' AND storage_location = '' AND sold_to_name = ''";
        assert_eq!(count(&db, stock), 2);
        assert_eq!(count(&db, "SELECT COUNT(*) FROM inventory"), 2);
        assert_eq!(count(&db, "SELECT SUM(qty) FROM inventory"), 5);
        assert_eq!(
            count(
                &db,
                "SELECT COUNT(*) FROM products WHERE quantity_on_hand <> 0"
            ),
            0
        );
    }
    // From layout 16 on the stock had moved already.
    let (db, _) = import(&MadeUp::at(16));
    assert_eq!(count(&db, "SELECT COUNT(*) FROM inventory"), 0);
    assert_eq!(count(&db, "SELECT SUM(quantity_on_hand) FROM products"), 2);
}

#[test]
fn avf_126_customers_and_options_get_their_starting_values() {
    for layout in [2, 13, 16] {
        let (db, _) = import(&MadeUp::at(layout));
        let customers = "SELECT COUNT(*) FROM customers WHERE gender = 'F'
             AND language = 'English' AND picture_url = 'NO Picture'";
        assert_eq!(count(&db, customers), 4);
        for number in 1..=9 {
            assert_eq!(
                one_text(&db, &format!("SELECT points_title{number} FROM options")),
                format!("Points {number}")
            );
        }
        let empty = "SELECT COUNT(*) FROM options
             WHERE rep_state = '' AND rep_zip = '' AND rep_country = ''";
        assert_eq!(count(&db, empty), 1);
    }
    let (db, _) = import(&MadeUp::at(2));
    assert_eq!(
        one_text(&db, "SELECT baseline_price_update_flag FROM options"),
        "N"
    );
}

/// What layout 18 added, filled in and read back.
#[test]
fn avf_007_a_layout_18_database_keeps_what_it_holds() {
    let mut database = MadeUp::at(18);
    for table in ["Customers", "Orders", "Products", "Options"] {
        database.table(table).rows.clear();
    }
    database.add(
        "Customers",
        &[
            ("Customers Number", Cell::Long(1)),
            ("Customers Gender", text("M")),
            ("Customers Language", text("French")),
            ("Customers Picture URL", text("invented.jpg")),
        ],
    );
    database.add(
        "Orders",
        &[
            ("Orders Customer Number", Cell::Long(1)),
            ("Orders Notes", text("Gift wrap")),
            ("Orders Special Price", cents(0)),
            ("Orders Delivered", text("N")),
        ],
    );
    database.add(
        "Products",
        &[
            ("Products Catalog Number", text("66666")),
            ("Products Description", text("Invented soap")),
            ("Products Notes", text("Smells nice")),
            ("Products Special Price", cents(250)),
        ],
    );
    database.add(
        "Options",
        &[
            ("Options Points Title1", text("Stars")),
            ("Options Rep State", text("Nowhere")),
            ("Options Baseline Price Update Flag", text("Y")),
        ],
    );
    database.add(
        "Inventory",
        &[
            ("Inventory Catalog Number", text("66666")),
            ("Inventory Sold To Name", text("Invented Person")),
            ("Inventory Sold To Qty", Cell::Long(3)),
            ("Inventory Sold to Campaign Number", Cell::Long(7)),
        ],
    );
    database.add(
        "Translations",
        &[
            ("Translations Language", text("Custom")),
            ("Translations Key", Cell::Long(20)),
            ("Translations Female", text("Friend")),
        ],
    );
    database.add(
        "ExeHistory",
        &[
            ("RunDate", Cell::Date(39_000.0)),
            ("ExeVersion", text("5.12.8")),
            ("DbVersion", text("18")),
        ],
    );
    let (db, report) = import(&database);
    assert_eq!(report.layout, 18);
    for (sql, expected) in [
        (
            "SELECT gender || language || picture_url FROM customers",
            "MFrenchinvented.jpg",
        ),
        ("SELECT notes || delivered FROM orders", "Gift wrapN"),
        (
            "SELECT notes || special_price FROM products",
            "Smells nice25000",
        ),
        (
            "SELECT points_title1 || rep_state || baseline_price_update_flag FROM options",
            "StarsNowhereY",
        ),
        (
            "SELECT sold_to_name || sold_to_qty || sold_to_campaign_number FROM inventory",
            "Invented Person37",
        ),
        (
            "SELECT language || key || female FROM translations",
            "Custom20Friend",
        ),
        (
            "SELECT run_date || exe_version || db_version FROM exe_history",
            "2006-10-10T00:00:005.12.818",
        ),
    ] {
        assert_eq!(one_text(&db, sql), expected, "{sql}");
    }
}

#[test]
fn avf_126_an_older_database_gets_the_invoice_words_of_a_new_one() {
    let (db, _) = import(&MadeUp::at(13));
    assert_eq!(count(&db, "SELECT COUNT(*) FROM translations"), 165);
}
