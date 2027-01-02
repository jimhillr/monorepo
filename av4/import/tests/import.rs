//! AVF-007: a database from the original comes in whole, each older
//! layout getting the changes the original's upgrade made. Every
//! database here is made up.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use av4_import::{Answers, Note};
use common::made_up::{CAMPAIGNS, CUSTOMERS, MadeUp, grand_total, payment};
use common::rows::{Cell, cents, text};
use common::{count, import, import_with, text as one_text};

#[test]
fn avf_007_every_layout_from_2_to_18_is_imported() {
    for layout in 2..=18 {
        let (db, report) = import(&MadeUp::at(layout));
        assert_eq!(report.layout, layout);
        assert_eq!(
            av4_core::db::layout_version(&db).unwrap(),
            av4_core::db::LAYOUT_VERSION
        );
        for (table, rows) in [
            ("customers", 4),
            ("orders", 12),
            ("payments", 6),
            ("earnings", 2),
            ("options", 1),
            ("notes", 1),
            ("mileage", 1),
            ("expenses", 1),
            ("comments", 1),
            ("dates", 1),
        ] {
            let found = count(&db, &format!("SELECT COUNT(*) FROM {table}"));
            assert_eq!(found, rows, "{table} at layout {layout}");
        }
        assert_eq!(
            one_text(&db, "SELECT rep_name FROM options"),
            "Made Up Representative"
        );
        assert_eq!(
            one_text(&db, "SELECT last_name FROM customers WHERE number = 4"),
            "Person 4"
        );
        assert_eq!(
            one_text(&db, "SELECT detail FROM notes"),
            "An invented note."
        );
        assert_eq!(
            one_text(&db, "SELECT date FROM dates"),
            "2006-10-10T00:00:00"
        );
        assert_eq!(
            count(&db, "SELECT due FROM totals WHERE campaign_number = 5"),
            10_000
        );
        // Only the campaign totals the file had: none are made up.
        assert_eq!(count(&db, "SELECT COUNT(*) FROM totals"), 1);
    }
}

#[test]
fn avf_007_grand_totals_and_balances_are_the_same_before_and_after() {
    for layout in 2..=18 {
        let (db, report) = import(&MadeUp::at(layout));
        assert_eq!(report.orders_checked, 6);
        assert_eq!(report.customers_checked, 3);
        for customer in CUSTOMERS {
            let mut balance = 0;
            for campaign in CAMPAIGNS {
                let total = count(
                    &db,
                    &format!(
                        "SELECT unit_total FROM orders WHERE internal_flag = 'TOTAL'
                         AND customer_number = {customer} AND campaign_number = {campaign}"
                    ),
                );
                assert_eq!(total, grand_total(customer, campaign) * 100);
                balance += grand_total(customer, campaign) + payment(customer);
            }
            let key = av4_core::payments::OrderKey {
                customer: i64::from(customer),
                campaign: av4_core::campaign::Campaign {
                    year: 2006,
                    number: 5,
                },
                order: 1,
            };
            let sums = av4_core::payments::sums(&db, key).unwrap();
            assert_eq!(
                sums.combined_balance().raw(),
                balance * 100,
                "layout {layout}"
            );
        }
    }
}

#[test]
fn avf_007_payments_move_out_of_the_orders_table_before_layout_13() {
    for layout in 2..=12 {
        let (db, report) = import(&MadeUp::at(layout));
        let old_rows = "SELECT COUNT(*) FROM orders
             WHERE internal_flag IN ('PAYMENT', 'PAYMENTNET', 'BALANCE', 'BALANCENET')";
        assert_eq!(count(&db, old_rows), 0);
        // The row the unused Payments table held is gone.
        assert_eq!(
            count(
                &db,
                "SELECT COUNT(*) FROM payments WHERE customer_number = 99"
            ),
            0
        );
        let payment_of = |customer: i64, column: &str| {
            one_text(
                &db,
                &format!(
                    "SELECT CAST({column} AS TEXT) FROM payments
                     WHERE customer_number = {customer} AND campaign_number = 5"
                ),
            )
        };
        assert_eq!(payment_of(1, "amount"), "-50100");
        assert_eq!(payment_of(1, "sequence"), "1");
        assert_eq!(payment_of(1, "order_number"), "1");
        assert_eq!(payment_of(1, "deposited"), "Y");
        assert_eq!(payment_of(2, "deposited"), "N");
        assert_eq!(payment_of(2, "type"), "Check");
        assert_eq!(payment_of(2, "check_number"), "1001");
        assert_eq!(payment_of(2, "date"), "2006-10-12T00:00:00");
        assert_eq!(report.payments_renumbered, 0);
        let orders = report
            .tables
            .iter()
            .find(|table| table.table == "Orders")
            .unwrap();
        assert_eq!((orders.read, orders.written), (24, 12));
    }
}

#[test]
fn avf_007_payments_are_numbered_within_a_customers_campaign() {
    let mut database = MadeUp::at(12);
    let payment_row = |sequence: i32, order: i32| {
        vec![
            ("Orders Customer Number", Cell::Long(1)),
            ("Orders Campaign Year", Cell::Long(2006)),
            ("Orders Campaign Number", Cell::Long(5)),
            ("Orders Order Number", Cell::Long(order)),
            ("Orders Sequence Number", Cell::Long(sequence)),
            ("Orders Internal Flag", text("PAYMENT")),
            ("Orders Payment Amount", cents(-100)),
        ]
    };
    // Keep only customer 1's order in campaign 4, then add a payment
    // for campaign 5.
    database.table("Orders").rows.truncate(4);
    database.add("Orders", &payment_row(5, 1));
    // One for another customer, then one more for the first: the
    // original's count started again, and gave a number already used.
    database.add(
        "Orders",
        &[
            ("Orders Customer Number", Cell::Long(2)),
            ("Orders Campaign Year", Cell::Long(2006)),
            ("Orders Campaign Number", Cell::Long(5)),
            ("Orders Sequence Number", Cell::Long(9)),
            ("Orders Internal Flag", text("PAYMENT")),
            ("Orders Payment Amount", cents(-100)),
        ],
    );
    database.add("Orders", &payment_row(6, 1));
    let (db, report) = import(&database);
    let sequences: Vec<i64> = db
        .prepare("SELECT sequence FROM payments WHERE customer_number = 1 ORDER BY rowid")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    // Customer 1's first payment was for campaign 4, so the count for
    // campaign 5 starts again at 1. The last would have been 1 again,
    // and takes the next free number.
    assert_eq!(sequences, [1, 1, 2]);
    assert_eq!(report.payments_renumbered, 1);
    assert_eq!(
        count(
            &db,
            "SELECT SUM(amount) FROM payments WHERE customer_number = 1"
        ),
        -70_100
    );
}

#[test]
fn avf_007_layout_13_keeps_its_payments_and_order_rows_as_they_are() {
    let (db, report) = import(&MadeUp::at(13));
    assert_eq!(count(&db, "SELECT MIN(row_index) FROM orders"), 101);
    assert_eq!(
        count(&db, "SELECT COUNT(*) FROM payments WHERE deposited = 'Y'"),
        4
    );
    assert_eq!(
        one_text(&db, "SELECT entered_date FROM orders LIMIT 1"),
        "2006-10-10T06:00:00"
    );
    assert_eq!(
        count(
            &db,
            "SELECT reg_price FROM orders WHERE product <> '' LIMIT 1"
        ),
        59_900
    );
    assert_eq!(
        count(&db, "SELECT COUNT(*) FROM customers WHERE delivered = ''"),
        4
    );
    assert_eq!(count(&db, "SELECT COUNT(*) FROM helper_percents"), 0);
    assert!(report.notes.iter().all(|note| matches!(
        note,
        Note::CardDetailsLeftOut(_) | Note::OrdersMarkedDelivered
    )));
}

#[test]
fn avf_007_older_order_rows_get_what_the_upgrade_gave_them() {
    let (db, report) = import(&MadeUp::at(2));
    // Rows are numbered from 1 as they are copied (24 of them, the
    // last two a payment and a balance, which then go).
    assert_eq!(count(&db, "SELECT MIN(row_index) FROM orders"), 1);
    assert_eq!(count(&db, "SELECT MAX(row_index) FROM orders"), 22);
    // Layout 4: entered and changed on the first of January of the
    // campaign year. Layout 6: the regular price is the unit price.
    let dated = "SELECT COUNT(*) FROM orders WHERE entered_date = '2006-01-01T00:00:00'
         AND modified_date = '2006-01-01T00:00:00'";
    assert_eq!(count(&db, dated), 12);
    assert_eq!(
        count(
            &db,
            "SELECT COUNT(*) FROM orders WHERE reg_price <> unit_price"
        ),
        0
    );
    assert_eq!(
        count(&db, "SELECT COUNT(*) FROM orders WHERE unit_price = 49900"),
        6
    );
    assert_eq!(report.duplicate_order_rows, 0);

    let (db, _) = import(&MadeUp::at(6));
    assert_eq!(
        one_text(&db, "SELECT entered_date FROM orders LIMIT 1"),
        "2006-10-10T06:00:00"
    );
    assert_eq!(
        count(
            &db,
            "SELECT reg_price FROM orders WHERE product <> '' LIMIT 1"
        ),
        59_900
    );
}

#[test]
fn avf_007_a_second_order_row_with_the_same_key_is_left_out() {
    let mut database = MadeUp::at(5);
    let first = database.table("Orders").rows[0].clone();
    database.table("Orders").rows.push(first);
    let (db, report) = import(&database);
    assert_eq!(report.duplicate_order_rows, 1);
    assert_eq!(count(&db, "SELECT COUNT(*) FROM orders"), 12);
}

#[test]
fn avf_007_a_second_product_with_the_same_number_is_left_out() {
    let mut database = MadeUp::at(5);
    let rows = database.table("Products").rows.len();
    let first = database.table("Products").rows[0].clone();
    database.table("Products").rows.push(first);
    let (_, plain) = import(&MadeUp::at(5));
    let (db, report) = import(&database);
    assert_eq!(report.duplicate_product_rows, 1);
    assert_eq!(plain.duplicate_product_rows, 0);
    let written = |report: &av4_import::Report| {
        report
            .tables
            .iter()
            .find(|table| table.table == "Products")
            .map(|table| (table.read, table.written))
            .unwrap()
    };
    assert_eq!(written(&report).0, rows + 1);
    assert_eq!(written(&report).1, written(&plain).1);
    assert_eq!(
        count(&db, "SELECT COUNT(*) FROM products"),
        i64::try_from(written(&plain).1).unwrap()
    );
}

#[test]
fn avf_007_a_delivery_date_in_the_old_column_is_kept() {
    use common::jet_file::DATE;
    let mut database = MadeUp::at(2);
    let customers = database.table("Customers");
    customers
        .columns
        .push(("Customers Delivery Date Time".to_owned(), DATE));
    // 2006-03-04 12:00, as days since 1899-12-30.
    for row in &mut customers.rows {
        row.cells.push(Cell::Date(38_780.5));
    }
    let (db, _) = import(&database);
    assert_eq!(
        count(
            &db,
            "SELECT COUNT(*) FROM customers WHERE delivery_date = '2006-03-04T12:00:00'"
        ),
        4
    );
}

#[test]
fn avf_007_older_customers_get_what_the_upgrade_gave_them() {
    let (db, _) = import(&MadeUp::at(2));
    let customers = |condition: &str| {
        count(
            &db,
            &format!("SELECT COUNT(*) FROM customers WHERE {condition}"),
        )
    };
    assert_eq!(
        customers("label_flag_2 = 'Y' AND country_1 = '' AND country_2 = ''"),
        4
    );
    assert_eq!(customers("delivery_pickup_message = ''"), 4);
    assert_eq!(customers("business_helper_invoice_detail = 'Y'"), 1);
    assert_eq!(customers("business_helper_invoice_detail = 'N'"), 3);
    assert_eq!(customers("business_helper_use_discounted_total = 'N'"), 4);
    assert_eq!(customers("delivered = 'Y'"), 4);
    // Empty text and numbers are filled, as the original filled them.
    assert_eq!(
        customers("address = '' AND business_helper_percent = 100000"),
        1
    );

    // Layout 9: every customer gets a helper percent for every
    // earnings type, from the one percent the customer had.
    assert_eq!(count(&db, "SELECT COUNT(*) FROM helper_percents"), 8);
    let helper = "SELECT COUNT(*) FROM helper_percents
         WHERE customer_number = 2 AND earnings_percent = 100000";
    assert_eq!(count(&db, helper), 2);
    let (db, _) = import(&MadeUp::at(9));
    assert_eq!(count(&db, "SELECT COUNT(*) FROM helper_percents"), 0);
    assert_eq!(
        count(&db, "SELECT COUNT(*) FROM customers WHERE delivered = 'Y'"),
        4
    );
}

#[test]
fn avf_007_older_options_get_what_the_upgrade_gave_them() {
    let (db, report) = import(&MadeUp::at(2));
    let option =
        |column: &str| one_text(&db, &format!("SELECT CAST({column} AS TEXT) FROM options"));
    assert_eq!(option("last_campaign_number_of_year"), "30");
    assert!(report.notes.contains(&Note::SetLastCampaignOfYear));
    for (column, value) in [
        ("print_invoice_show_customer_number", "Y"),
        ("print_invoice_show_reporting_area", "Y"),
        ("print_invoice_use_second_address", "Y"),
        ("print_invoice_show_helper_name", "N"),
        ("print_invoice_show_brochure_count", "Y"),
        ("print_invoice_top_margin", ".75 Inches"),
        ("print_invoice_bottom_margin", ".75 Inches"),
        ("order_entry_dash", "N"),
        ("print_invoice_show_item_count", "Y"),
        (
            "email_subject",
            "Customize Your Default Subject at Main Menu/Options",
        ),
        (
            "email_body",
            "Customize Your Default Message Body at Main Menu/Options",
        ),
        ("use_baseline_price", "N"),
        ("print_invoice_show_delivery_info", "N"),
        ("print_invoice_show_savings", "N"),
        ("paper_type", "U"),
        ("current_campaign_number", "5"),
    ] {
        assert_eq!(option(column), value, "{column}");
    }
    let mut answers = Answers::default();
    answers.print_options.customer_number = false;
    answers.print_options.top_margin = "1 Inch".to_owned();
    let (db, _) = import_with(&MadeUp::at(3), &answers);
    let option = |column: &str| one_text(&db, &format!("SELECT {column} FROM options"));
    assert_eq!(option("print_invoice_show_customer_number"), "N");
    assert_eq!(option("print_invoice_top_margin"), "1 Inch");
    // A layout that already had a column keeps what it holds.
    let mut newer = MadeUp::at(4);
    newer.table("Options").rows.clear();
    newer.add(
        "Options",
        &[("Options Print Invoice Top Margin", text("2 Inches"))],
    );
    let (db, report) = import(&newer);
    assert_eq!(
        one_text(&db, "SELECT print_invoice_top_margin FROM options"),
        "2 Inches"
    );
    assert!(!report.notes.contains(&Note::SetLastCampaignOfYear));
}

#[test]
fn avf_007_older_products_get_what_the_upgrade_gave_them() {
    let product = |db: &rusqlite::Connection, year: i32, catalog: &str, column: &str| {
        count(
            db,
            &format!(
                "SELECT {column} FROM products
                 WHERE campaign_year = {year} AND catalog_number = '{catalog}'"
            ),
        )
    };
    // Before layout 6 the original asked whether baseline prices
    // should start at zero. No: the regular price is the last price.
    let (db, report) = import(&MadeUp::at(5));
    assert!(report.notes.contains(&Note::BaselinePricesKept));
    assert_eq!(product(&db, 0, "11111", "reg_price"), 30_000);
    assert_eq!(product(&db, 0, "11111", "last_price"), 30_000);
    let yes = Answers {
        zero_baseline_prices: true,
        ..Answers::default()
    };
    let (db, report) = import_with(&MadeUp::at(5), &yes);
    assert!(report.notes.contains(&Note::BaselinePricesZeroed));
    assert_eq!(product(&db, 0, "11111", "reg_price"), 0);
    assert_eq!(product(&db, 0, "11111", "last_price"), 0);

    // From layout 6 on, a campaign product marked for it brings the
    // baseline up to date: its price, and everything on hand.
    for layout in [6, 13, 16] {
        let (db, report) = import(&MadeUp::at(layout));
        assert_eq!(product(&db, 0, "11111", "reg_price"), 40_000);
        assert_eq!(product(&db, 0, "11111", "last_price"), 40_000);
        // Layout 16 had moved the stock into Inventory before that.
        let on_hand = if layout < 16 { 0 } else { 2 };
        assert_eq!(product(&db, 0, "11111", "quantity_on_hand"), on_hand);
        assert_eq!(product(&db, 2006, "11111", "quantity_on_hand"), 0);
        // A marked product with no baseline gets one.
        assert_eq!(product(&db, 0, "22222", "reg_price"), 45_000);
        assert_eq!(
            count(
                &db,
                "SELECT COUNT(*) FROM products WHERE baseline_update <> 'N'"
            ),
            0
        );
        // The product with nothing in it is gone, and the price kept
        // to four decimals is rounded to the cent.
        assert_eq!(count(&db, "SELECT COUNT(*) FROM products"), 4);
        assert_eq!(product(&db, 2006, "22222", "last_price"), 12_300);
        assert_eq!(report.values_rounded, 1);
    }
}

#[test]
fn avf_007_the_old_file_is_not_changed() {
    let bytes = MadeUp::at(7).bytes();
    let path = std::env::temp_dir().join(format!("av4-import-test-{}.AV4DB", std::process::id()));
    #[expect(
        clippy::disallowed_methods,
        reason = "a test writes its own made-up file"
    )]
    std::fs::write(&path, &bytes).unwrap();
    let mut db = rusqlite::Connection::open_in_memory().unwrap();
    let report = av4_import::import_file(&path, &mut db, &Answers::default()).unwrap();
    #[expect(
        clippy::disallowed_methods,
        reason = "a test reads its own made-up file back"
    )]
    let after = std::fs::read(&path).unwrap();
    #[expect(
        clippy::disallowed_methods,
        reason = "a test removes its own made-up file"
    )]
    std::fs::remove_file(&path).unwrap();
    assert_eq!(report.layout, 7);
    assert!(after == bytes);
}
