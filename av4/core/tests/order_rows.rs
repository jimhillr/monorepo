//! The rows an order is saved as: their order, their words and what
//! happens to back orders.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use av4_core::Money;
use av4_core::order::{
    BackOrder, Item, OrderInput, OrderRules, PrintSequence, RowKind, Switches, build,
    next_order_number, save,
};
use common::{campaign, item, m, new_database, placement};

fn plain() -> OrderRules {
    OrderRules {
        processing_charge: Money::ZERO,
        ..OrderRules::default()
    }
}

fn order(items: Vec<Item>) -> OrderInput {
    OrderInput {
        items,
        ..OrderInput::default()
    }
}

fn everything() -> (OrderInput, OrderRules) {
    let mut cream = item("Hand Cream", 2, "12.99");
    cream.discount_percent = m("10");
    let mut card = item("Gift Card", 3, "4.50");
    card.tax1 = false;
    let mut input = order(vec![cream, item("Perfume", 1, "40.00"), card]);
    input.special_charge_amount = m("3.00");
    input.special_charge_description = "Shipping".to_owned();
    let rules = OrderRules {
        tax_rate_1: m("7.5"),
        customer_discount_percent: m("5"),
        flat_amount: m("1.00"),
        flat_percent: m("2"),
        ..OrderRules::default()
    };
    (input, rules)
}

#[test]
fn avf_044_rows_are_saved_in_the_legacy_order_with_the_legacy_words() {
    let (input, rules) = everything();
    let built = build(&input, &rules);
    let rows: Vec<(i64, &str, &str, String)> = built
        .rows
        .iter()
        .map(|row| {
            (
                row.sequence,
                row.kind.flag(),
                row.product.as_str(),
                row.unit_total.to_string(),
            )
        })
        .collect();
    let expected = [
        (1, "DETAIL", "Hand Cream", "25.98"),
        (2, "DETAIL", "Perfume", "40.00"),
        (3, "DETAIL", "Gift Card", "13.50"),
        (4, "LINE", "------------------------------", "0.00"),
        (5, "SUBTOTAL", "**  Sub Total", "79.48"),
        (6, "LDISCOUNT2", "**  Line Item Discounts", "-2.60"),
        (7, "DISCOUNT", "**  Special Discount 5%", "-2.68"),
        (8, "CHARGE", "**  Processing Charge", "0.75"),
        (9, "TAX", "**  TAX1  7.5%", "4.95"),
        (10, "SPECIALCHG", "**  Shipping", "3.00"),
        (11, "FLATCHG", "**  Surcharge Amount", "1.00"),
        (12, "FLATCHG", "**  Surcharge Percent 2%", "1.59"),
        (13, "OPTIONS", "", "0.00"),
        (14, "TOTAL", "**  Grand Total", "85.49"),
    ];
    assert_eq!(rows.len(), expected.len());
    for (row, want) in rows.iter().zip(expected) {
        assert_eq!((row.0, row.1, row.2, row.3.as_str()), want);
    }
}

#[test]
fn avf_044_saved_rows_can_be_read_back_from_the_database() {
    let mut db = new_database();
    let (input, rules) = everything();
    let number = save(&mut db, &placement(5), &build(&input, &rules), &rules).unwrap();
    assert_eq!(number, 1);
    let mut statement = db
        .prepare(
            "SELECT sequence_number, internal_flag, product, unit_total FROM orders
             WHERE customer_number = 1 AND campaign_year = 2007 AND campaign_number = 5
               AND order_number = 1 ORDER BY sequence_number",
        )
        .unwrap();
    let rows: Vec<(i64, String, String, i64)> = statement
        .query_map([], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
        })
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(rows.len(), 14);
    assert_eq!(
        rows[0],
        (
            1,
            "DETAIL".to_owned(),
            "Hand Cream".to_owned(),
            m("25.98").raw()
        )
    );
    assert_eq!(
        rows[13],
        (
            14,
            "TOTAL".to_owned(),
            "**  Grand Total".to_owned(),
            m("85.49").raw()
        )
    );
    let (quantity, price, percent, entered): (i64, i64, i64, String) = db
        .query_row(
            "SELECT quantity, unit_price, discount_percent, entered_date FROM orders
             WHERE sequence_number = 1",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .unwrap();
    assert_eq!(
        (quantity, price, percent),
        (2, m("12.99").raw(), m("10").raw())
    );
    assert_eq!(entered, "2007-03-17T10:00:00");
}

#[test]
fn avf_044_amounts_and_long_labels_are_written_the_legacy_way() {
    assert_eq!(m("1234.5").to_string(), "1,234.50");
    assert_eq!(m("-0.75").to_string(), "-0.75");
    assert_eq!(m("1234567.89").dollars(), "$1,234,567.89");
    assert_eq!(m("-0.75").dollars(), "($0.75)");
    assert_eq!(m("0.5").shortest(), "0.5");
    assert_eq!(m("0.5").shortest_no_leading_zero(), ".5");
    assert_eq!(m("0.5").grouped_no_leading_zero(), ".50");

    let rules = OrderRules {
        tax_rate_1: m("8.375"),
        tax_desc_1: "Provincial Sales Tax (PST)".to_owned(),
        ..plain()
    };
    let built = build(&order(vec![item("Perfume", 1, "10.00")]), &rules);
    let label = &built.first(RowKind::Tax1).unwrap().product;
    assert_eq!(
        label, "**  Provincial Sales Tax (PST)",
        "cut at 30 characters"
    );
    assert_eq!(label.chars().count(), 30);
}

#[test]
fn avf_045_an_order_remembers_its_switches() {
    let switches = Switches {
        charge: true,
        discount: false,
        tax: true,
        flat_amount: false,
        flat_percent: true,
    };
    assert_eq!(switches.letters(), "YNYNY");
    assert_eq!(Switches::from_letters("YNYNY"), switches);
    assert_eq!(Switches::default().letters(), "YYYYY");
    assert_eq!(
        Switches::from_letters(""),
        Switches::default(),
        "an old order with no letters"
    );

    let mut input = order(vec![item("Perfume", 1, "30.00")]);
    input.switches = switches;
    input.this_order_discount_percent = m("5");
    let built = build(&input, &plain());
    let row = built.first(RowKind::Options).unwrap();
    assert_eq!(row.switch_letters, "YNYNY");
    assert_eq!(row.this_order_discount_percent, m("5"));
    assert_eq!(row.unit_total, m("0"));

    let mut db = new_database();
    save(&mut db, &placement(5), &built, &OrderRules::default()).unwrap();
    let stored: (String, i64) = db
        .query_row(
            "SELECT catalog_number, unit_price FROM orders WHERE internal_flag = 'OPTIONS'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(
        stored,
        ("YNYNY".to_owned(), m("5").raw()),
        "kept where the old program kept them"
    );
}

#[test]
fn avf_046_a_back_ordered_item_leaves_nothing_to_charge_on_this_order() {
    let mut late = item("Perfume", 2, "4.99");
    late.back_order = BackOrder::BackOrdered;
    late.discount_percent = m("10");
    late.bo_message = "typed by hand".to_owned();
    let mut input = order(vec![late, item("Soap", 1, "2.00")]);
    input.process_back_orders = true;
    let built = build(&input, &plain());

    let row = built.details().next().unwrap();
    assert_eq!(row.back_order(), BackOrder::Processed);
    assert_eq!(row.unit_total, m("0"), "it costs nothing on this order");
    let left = row.item.as_ref().unwrap();
    assert_eq!(left.bo_message, "** Back Ordered ** 2@4.99");
    assert_eq!(
        (
            left.quantity,
            left.price_quantity,
            left.unit_price,
            left.discount_percent
        ),
        (0, 0, m("0"), m("0")),
        "so saving the order again cannot charge it again"
    );
    assert_eq!(built.grand_total, m("2.00"));

    assert_eq!(built.moved_to_next_order.len(), 1);
    let moved = &built.moved_to_next_order[0];
    assert_eq!(moved.item.product, "Perfume");
    assert_eq!(
        moved.item.back_order,
        BackOrder::Processed,
        "so it is not moved twice"
    );
    assert_eq!((moved.item.quantity, moved.unit_total), (2, m("9.98")));
    assert_eq!(moved.item.discount_percent, m("10"));
    assert_eq!(moved.item.bo_message, "", "a typed message is not carried");
}

/// The saved rows of an order: (sequence, kind, product, amount).
fn saved_rows(
    db: &rusqlite::Connection,
    campaign_number: i64,
    order_number: i64,
) -> Vec<(i64, String, String, String)> {
    let mut statement = db
        .prepare(
            "SELECT sequence_number, internal_flag, product, unit_total FROM orders
             WHERE customer_number = 1 AND campaign_number = ?1 AND order_number = ?2
             ORDER BY sequence_number",
        )
        .unwrap();
    statement
        .query_map([campaign_number, order_number], |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                Money::from_raw(row.get(3)?).to_string(),
            ))
        })
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

#[test]
fn avf_046_a_back_ordered_item_starts_order_1_of_the_chosen_campaign() {
    let mut late = item("Perfume", 2, "4.99");
    late.back_order = BackOrder::BackOrdered;
    let mut input = order(vec![late, item("Soap", 1, "2.00")]);
    input.process_back_orders = true;
    let rules = OrderRules {
        tax_rate_1: m("10"),
        ..plain()
    };
    let mut db = new_database();
    save(&mut db, &placement(5), &build(&input, &rules), &rules).unwrap();

    let rows = saved_rows(&db, 6, 1);
    let want = [
        (1, "DETAIL", "Perfume", "9.98"),
        (2, "LINE", "------------------------------", "0.00"),
        (3, "SUBTOTAL", "**  Sub Total", "9.98"),
        (4, "TAX", "**  TAX1  10%", "1.00"),
        (5, "OPTIONS", "", "0.00"),
        (6, "TOTAL", "**  Grand Total", "10.98"),
    ];
    assert_eq!(rows.len(), want.len(), "a whole order, with its totals");
    for (row, want) in rows.iter().zip(want) {
        assert_eq!(
            (row.0, row.1.as_str(), row.2.as_str(), row.3.as_str()),
            want
        );
    }
    let (flag, entered): (String, String) = db
        .query_row(
            "SELECT backorder_flag, entered_date FROM orders
             WHERE campaign_number = 6 AND sequence_number = 1",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!(flag, "P");
    assert_eq!(entered, "2007-03-18T09:30:00", "dated when it was made");
}

#[test]
fn avf_046_a_back_ordered_item_joins_the_customers_latest_order_there() {
    let mut db = new_database();
    let rules = OrderRules {
        tax_rate_1: m("10"),
        ..plain()
    };
    // Campaign 6 already has orders 1 and 2. Order 2 has its tax
    // switched off, a one-time discount and a special charge.
    let first = build(&order(vec![item("Comb", 1, "3.00")]), &rules);
    save(&mut db, &placement(6), &first, &rules).unwrap();
    let mut brush = item("Brush", 1, "20.00");
    brush.page = "020".to_owned();
    let mut second = order(vec![brush]);
    second.switches.tax = false;
    second.this_order_discount_percent = m("10");
    second.special_charge_amount = m("1.50");
    second.special_charge_description = "Bag".to_owned();
    let mut place = placement(6);
    place.summarized = true;
    save(&mut db, &place, &build(&second, &rules), &rules).unwrap();

    let mut late = item("Perfume", 1, "10.00");
    late.page = "010".to_owned();
    late.back_order = BackOrder::BackOrdered;
    let mut input = order(vec![late]);
    input.process_back_orders = true;
    let mut place = placement(5);
    place.print_sequence = PrintSequence::PageThenCatalogNumber;
    save(&mut db, &place, &build(&input, &rules), &rules).unwrap();

    assert_eq!(saved_rows(&db, 6, 1).len(), 6, "order 1 is left alone");
    let rows = saved_rows(&db, 6, 2);
    let want = [
        (1, "DETAIL", "Perfume", "10.00"),
        (2, "DETAIL", "Brush", "20.00"),
        (3, "LINE", "------------------------------", "0.00"),
        (4, "SUBTOTAL", "**  Sub Total", "30.00"),
        (5, "DISCOUNT", "**  Special Discount 10%", "-3.00"),
        (6, "SPECIALCHG", "**  Bag", "1.50"),
        (7, "OPTIONS", "", "0.00"),
        (8, "TOTAL", "**  Grand Total", "28.50"),
    ];
    assert_eq!(rows.len(), want.len());
    for (row, want) in rows.iter().zip(want) {
        assert_eq!(
            (row.0, row.1.as_str(), row.2.as_str(), row.3.as_str()),
            want
        );
    }
    let summarized: bool = db
        .query_row(
            "SELECT summary_printed FROM orders
             WHERE campaign_number = 6 AND order_number = 2 AND internal_flag = 'TOTAL'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert!(summarized, "the order keeps its summarized mark");
    assert_eq!(next_order_number(&db, 1, campaign(6)).unwrap(), 3);
}

#[test]
fn avf_044_items_are_sorted_by_page_then_catalog_number_unless_entered() {
    let line = |page: &str, number: &str, product: &str| Item {
        page: page.to_owned(),
        catalog_number: number.to_owned(),
        ..item(product, 1, "1.00")
    };
    let typed = vec![
        line("020", "111-222", "Third"),
        line("010", "b00-001", "Second"),
        line("010", "A00-001", "First"),
        line("020", "111-222", "Fourth"),
    ];
    let names =
        |items: &[Item]| -> Vec<String> { items.iter().map(|item| item.product.clone()).collect() };

    let mut sorted = typed.clone();
    PrintSequence::from_option("PAGECAT").sort(&mut sorted);
    assert_eq!(names(&sorted), ["First", "Second", "Third", "Fourth"]);

    let mut entered = typed.clone();
    PrintSequence::from_option("ENTERED").sort(&mut entered);
    assert_eq!(names(&entered), names(&typed));
    assert_eq!(
        PrintSequence::default(),
        PrintSequence::PageThenCatalogNumber
    );
}

#[test]
fn avf_044_every_saved_row_carries_the_marks_reports_read() {
    let mut db = new_database();
    let (input, rules) = everything();
    let mut place = placement(5);
    place.summarized = true;
    place.helper_number = 7;
    save(&mut db, &place, &build(&input, &rules), &rules).unwrap();
    let mut statement = db
        .prepare(
            "SELECT internal_flag, include_on_order, summary_printed, business_helper_number,
                    modified_date
             FROM orders ORDER BY sequence_number",
        )
        .unwrap();
    let rows: Vec<(String, bool, bool, i64, String)> = statement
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
        .collect();
    assert_eq!(rows.len(), 14);
    for (kind, on_order, summarized, helper, modified) in rows {
        assert_eq!(on_order, kind != "OPTIONS", "{kind} prints on the invoice");
        assert!(summarized, "{kind}");
        assert_eq!(helper, if kind == "DETAIL" { 7 } else { 0 }, "{kind}");
        assert_eq!(modified, "2007-03-18T09:30:00", "{kind}");
    }
}

#[test]
fn avf_046_the_back_order_message_always_keeps_quantity_and_price() {
    let mut late = item("Perfume", 12, "104.50");
    late.back_order = BackOrder::BackOrdered;
    let mut input = order(vec![late]);
    input.process_back_orders = true;
    let rules = OrderRules {
        back_order_message: "Sorry, this item was not in my delivery this time!!".to_owned(),
        ..plain()
    };
    let built = build(&input, &rules);
    let message = &built
        .details()
        .next()
        .unwrap()
        .item
        .as_ref()
        .unwrap()
        .bo_message;
    assert_eq!(
        message,
        "Sorry, this item was not in my delivery  12@104.50"
    );
    assert_eq!(message.chars().count(), 50);
}

#[test]
fn avf_047_a_processed_items_message_is_kept_as_typed() {
    // The original trimmed the message, then put the untrimmed text back
    // on a line already marked P, whether or not this save processes
    // back orders.
    let mut already = item("Comb", 1, "3.00");
    already.back_order = BackOrder::Processed;
    already.bo_message = "  Coming next campaign ".to_owned();
    let mut input = order(vec![already]);
    for process in [false, true] {
        input.process_back_orders = process;
        let built = build(&input, &plain());
        let saved = built.details().next().unwrap().item.as_ref().unwrap();
        assert_eq!(saved.bo_message, "  Coming next campaign ");
    }
}

#[test]
fn avf_047_unavailable_and_substituted_items_get_their_messages() {
    let mut gone = item("Perfume", 1, "30.00");
    gone.back_order = BackOrder::Unavailable;
    let mut swapped = item("Soap", 1, "2.00");
    swapped.back_order = BackOrder::Substituted;
    let mut already = item("Comb", 1, "3.00");
    already.back_order = BackOrder::Processed;
    already.bo_message = "** Back Ordered ** 1@3.00".to_owned();
    let mut input = order(vec![gone, swapped, already]);

    input.process_back_orders = true;
    let built = build(&input, &plain());
    let rows: Vec<(BackOrder, Money, &str, i64, Money)> = built
        .details()
        .map(|row| {
            let item = row.item.as_ref().unwrap();
            (
                row.back_order(),
                row.unit_total,
                item.bo_message.as_str(),
                item.quantity,
                item.unit_price,
            )
        })
        .collect();
    assert_eq!(
        rows,
        [
            (BackOrder::Processed, m("0"), "** Unavailable **", 0, m("0")),
            (
                BackOrder::Substituted,
                m("2.00"),
                "** Substitution **",
                1,
                m("2.00")
            ),
            (
                BackOrder::Processed,
                m("3.00"),
                "** Back Ordered ** 1@3.00",
                1,
                m("3.00"),
            ),
        ]
    );
    assert!(built.moved_to_next_order.is_empty());
    assert_eq!(built.grand_total, m("5.00"));

    input.process_back_orders = false;
    let built = build(&input, &plain());
    let first = built.details().next().unwrap();
    assert_eq!(
        first.back_order(),
        BackOrder::Unavailable,
        "saved as typed until processed"
    );
    assert_eq!(first.unit_total, m("30.00"));
}

#[test]
fn avf_048_blank_lines_are_not_saved() {
    let input = order(vec![
        Item::default(),
        item("Perfume", 1, "30.00"),
        Item::default(),
        Item::default(),
    ]);
    let built = build(&input, &plain());
    assert_eq!(built.details().count(), 1);
    let sequences: Vec<i64> = built.rows.iter().map(|row| row.sequence).collect();
    assert_eq!(
        sequences,
        [2, 5, 6, 7, 8],
        "a blank line still uses up its position"
    );

    let note_only = Item {
        shade: "Rose".to_owned(),
        ..Item::default()
    };
    assert!(
        !note_only.is_blank(),
        "anything typed makes a line worth saving"
    );
}

#[test]
fn avf_049_an_order_gets_the_customers_lowest_unused_number() {
    let mut db = new_database();
    let built = build(&order(vec![item("Perfume", 1, "30.00")]), &plain());
    assert_eq!(next_order_number(&db, 1, campaign(5)).unwrap(), 1);
    assert_eq!(
        save(&mut db, &placement(5), &built, &OrderRules::default()).unwrap(),
        1
    );
    assert_eq!(
        save(&mut db, &placement(5), &built, &OrderRules::default()).unwrap(),
        2
    );
    assert_eq!(
        save(&mut db, &placement(5), &built, &OrderRules::default()).unwrap(),
        3
    );
    assert_eq!(
        save(&mut db, &placement(6), &built, &OrderRules::default()).unwrap(),
        1,
        "each campaign counts from 1"
    );
    let mut other = placement(5);
    other.customer = 2;
    assert_eq!(
        save(&mut db, &other, &built, &OrderRules::default()).unwrap(),
        1,
        "each customer counts from 1"
    );

    db.execute(
        "DELETE FROM orders WHERE customer_number = 1 AND campaign_number = 5 AND order_number = 2",
        [],
    )
    .unwrap();
    assert_eq!(
        save(&mut db, &placement(5), &built, &OrderRules::default()).unwrap(),
        2,
        "a deleted order's number is used again"
    );
    assert_eq!(next_order_number(&db, 1, campaign(5)).unwrap(), 4);
}

#[test]
fn avf_050_savings_against_regular_prices_can_be_shown() {
    let mut deal = item("Perfume", 2, "8.00");
    deal.reg_price = m("10.00");
    let mut full = item("Soap", 1, "2.00");
    full.reg_price = m("2.00");
    let input = order(vec![deal, full]);

    let rules = OrderRules {
        show_savings: true,
        ..plain()
    };
    let built = build(&input, &rules);
    let messages: Vec<&str> = built
        .details()
        .map(|row| row.savings_message.as_str())
        .collect();
    assert_eq!(messages, ["Saved $4.00 off reg price of $20.00", ""]);
    let savings = built.first(RowKind::Savings).unwrap();
    assert_eq!(savings.product, "**  Total Savings $4.00");
    assert_eq!(
        savings.unit_total,
        m("0"),
        "the savings row changes no total"
    );
    assert_eq!(
        built.rows.last().unwrap().kind,
        RowKind::Savings,
        "it comes after the grand total"
    );
    assert_eq!(built.grand_total, m("18.00"));

    let built = build(&input, &plain());
    assert!(built.first(RowKind::Savings).is_none());
    assert_eq!(built.details().next().unwrap().savings_message, "");
}

#[test]
fn avf_051_each_lines_tax_can_be_printed_on_the_order() {
    let mut first_only = item("Book", 1, "20.00");
    first_only.tax2 = false;
    let input = order(vec![item("Perfume", 1, "10.00"), first_only]);
    let rules = OrderRules {
        tax_rate_1: m("8.25"),
        tax_rate_2: m("2"),
        print_tax_calcs_on_order: true,
        ..plain()
    };
    let built = build(&input, &rules);
    let messages: Vec<&str> = built
        .details()
        .map(|row| row.tax_message.as_str())
        .collect();
    assert_eq!(messages, ["TAX1  .82 TAX2  .20", "TAX1  1.65"]);

    let rules = OrderRules {
        print_tax_calcs_on_order: false,
        ..rules
    };
    let built = build(&input, &rules);
    assert!(built.details().all(|row| row.tax_message.is_empty()));
}

#[test]
fn avf_097_order_text_is_cut_to_the_original_field_lengths() {
    let long = "Moisturizing Hand And Body Lotion With Aloe And Vitamin E, Family Size";
    // The last releases widened product, shade and size from 30 to 255.
    let very_long = long.repeat(4);
    assert_eq!(very_long.chars().count(), 280);
    let mut lotion = Item {
        page: "123456789".to_owned(),
        catalog_number: "12345678901".to_owned(),
        shade: very_long.clone(),
        size: very_long.clone(),
        earnings_flag: " RX ".to_owned(),
        back_order: BackOrder::Processed,
        bo_message: long.to_owned(),
        ..item(&very_long, 1, "5.00")
    };
    let mut input = order(vec![lotion.clone()]);
    input.special_charge_amount = m("3.00");
    input.special_charge_description = "Shipping by overnight courier".to_owned();
    let rules = OrderRules {
        flat_amount: m("1.00"),
        flat_amount_desc: "A Surcharge With A Long Name".to_owned(),
        flat_percent: m("2.125"),
        flat_percent_desc: "Percent Surcharge Du".to_owned(),
        ..plain()
    };
    let built = build(&input, &rules);

    let row = built.details().next().unwrap();
    let saved = row.item.as_ref().unwrap();
    assert_eq!(saved.page, "12345678");
    assert_eq!(saved.catalog_number, "1234567890");
    assert_eq!(saved.product.chars().count(), 255);
    assert!(very_long.starts_with(&saved.product));
    assert_eq!(row.product, saved.product);
    assert_eq!(saved.shade, saved.product);
    assert_eq!(saved.size, saved.product);
    assert_eq!(saved.earnings_flag, "R");
    assert_eq!(
        saved.bo_message,
        "Moisturizing Hand And Body Lotion With Aloe And Vi"
    );
    assert_eq!(saved.bo_message.chars().count(), 50);

    assert_eq!(
        built.first(RowKind::SpecialCharge).unwrap().product,
        "**  Shipping by overnight courier",
        "the original did not cut this label"
    );
    let flat: Vec<&str> = built
        .rows
        .iter()
        .filter(|row| row.kind == RowKind::FlatCharge)
        .map(|row| row.product.as_str())
        .collect();
    assert_eq!(
        flat,
        [
            "**  A Surcharge With A Long Name",
            "**  Percent Surcharge Du 2.125%"
        ]
    );
    // Those three labels are held only to the field they are saved in.
    input.special_charge_description = very_long.clone();
    let built = build(&input, &rules);
    assert_eq!(
        built
            .first(RowKind::SpecialCharge)
            .unwrap()
            .product
            .chars()
            .count(),
        255
    );

    // Options' own messages are cut the same way when they go on a line.
    lotion.back_order = BackOrder::Unavailable;
    let mut input = order(vec![lotion]);
    input.process_back_orders = true;
    let rules = OrderRules {
        unavailable_message: long.to_owned(),
        ..plain()
    };
    let built = build(&input, &rules);
    let saved = built.details().next().unwrap().item.as_ref().unwrap();
    assert_eq!(saved.bo_message.chars().count(), 50);
}
