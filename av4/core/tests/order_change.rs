//! Opening, changing, deleting and copying a saved order. Expected
//! values are read from `Av4_Order.frm`, v5.8.30.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use av4_core::Money;
use av4_core::order::{
    BACK_ORDER_CAMPAIGN_MESSAGE, BackOrder, ChangeError, Item, OpenSettings, OrderInput,
    OrderRules, PrintSequence, Screen, Switches, Warning, back_orders_present, build, change,
    copy_items, delete, first_back_order_campaign, first_copy_campaign, open, order_numbers,
    running_total_line, save, warning_line,
};
use common::{campaign, item, m, new_database, placement};
use rusqlite::Connection;

fn settings() -> OpenSettings {
    OpenSettings {
        special_charge_description: "Special Charge".to_owned(),
        ..OpenSettings::default()
    }
}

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

fn pay(db: &Connection, order: i64, sequence: i64) {
    db.execute(
        "INSERT INTO payments (customer_number, campaign_year, campaign_number, order_number,
                               sequence, amount)
         VALUES (1, 2007, 5, ?1, ?2, -50000)",
        [order, sequence],
    )
    .unwrap();
}

fn count(db: &Connection, sql: &str) -> i64 {
    db.query_row(sql, [], |row| row.get(0)).unwrap()
}

fn products(db: &Connection, number: i64) -> Vec<String> {
    open(db, 1, campaign(5), number, &settings())
        .unwrap()
        .items
        .into_iter()
        .map(|item| item.product)
        .collect()
}

#[test]
fn avf_056_an_opened_order_fills_the_grid_with_its_items_only() {
    let mut db = new_database();
    let mut cream = item("Hand Cream", 2, "12.99");
    cream.discount_percent = m("10");
    cream.page = "012".to_owned();
    cream.catalog_number = "123-456".to_owned();
    cream.tax2 = false;
    let mut lotion = item("Lotion", 1, "9.99");
    lotion.discount_percent = m("15");
    let input = order(vec![cream.clone(), lotion, item("Perfume", 1, "40.00")]);
    let number = save_order(&mut db, 5, &input);

    let opened = open(&db, 1, campaign(5), number, &settings()).unwrap();
    assert_eq!(opened.items.len(), 3);
    assert_eq!(opened.items[0], cream);
    // The grid's total price is the line total less the line discount:
    // 25.98 less 2.60, 9.99 less 1.50.
    assert_eq!(opened.line_totals, [m("23.38"), m("8.49"), m("40.00")]);
    assert_eq!(opened.running_total(), m("71.87"));
    assert_eq!(
        opened.running_total_line(),
        "Total: $ 71.87 (Not including Taxes, Discounts, Processing/Special Charges)"
    );
    assert_eq!(
        running_total_line(m("1234.5")),
        "Total: $ 1,234.50 (Not including Taxes, Discounts, Processing/Special Charges)"
    );
}

#[test]
fn avf_056_an_opened_order_restores_what_was_set_on_it() {
    let mut db = new_database();
    let mut input = order(vec![item("Perfume", 1, "40.00")]);
    input.switches = Switches {
        charge: false,
        discount: false,
        tax: true,
        flat_amount: false,
        flat_percent: true,
    };
    input.this_order_discount_percent = m("12.5");
    input.special_charge_amount = m("-3.00");
    input.special_charge_description = "Loyalty credit".to_owned();
    let rules = OrderRules::default();
    let mut place = placement(5);
    place.delivered = true;
    place.summarized = true;
    let number = save(&mut db, &place, &build(&input, &rules), &rules).unwrap();

    let opened = open(&db, 1, campaign(5), number, &settings()).unwrap();
    assert_eq!(opened.switches, input.switches);
    assert_eq!(opened.this_order_discount_percent, m("12.5"));
    assert_eq!(opened.special_charge_amount, m("-3.00"));
    assert_eq!(opened.special_charge_description, "Loyalty credit");
    assert_eq!(opened.entered.as_deref(), Some("2007-03-17T10:00:00"));
    assert_eq!(opened.modified.as_deref(), Some("2007-03-18T09:30:00"));
    assert!(opened.delivered);
    assert!(opened.summarized);
}

#[test]
fn avf_056_a_new_order_starts_with_every_box_ticked() {
    let db = new_database();
    let opened = open(&db, 1, campaign(5), 0, &settings()).unwrap();
    assert!(opened.items.is_empty());
    assert_eq!(opened.switches, Switches::default());
    assert_eq!(opened.this_order_discount_percent, Money::ZERO);
    assert_eq!(opened.special_charge_amount, Money::ZERO);
    assert_eq!(opened.special_charge_description, "Special Charge");
    assert_eq!(opened.entered, None);
    assert_eq!(opened.modified, None);
    assert!(!opened.summarized);
    assert_eq!(opened.warnings, []);
    assert_eq!(warning_line(&opened.warnings), "");
    assert_eq!(
        opened.running_total_line(),
        "Total: $ 0.00 (Not including Taxes, Discounts, Processing/Special Charges)"
    );
}

#[test]
fn avf_056_an_opened_order_warns_about_switches_that_are_off() {
    let mut db = new_database();
    let mut input = order(vec![item("Perfume", 1, "40.00")]);
    input.switches = Switches {
        charge: false,
        discount: false,
        tax: false,
        flat_amount: false,
        flat_percent: false,
    };
    input.special_charge_amount = m("2.00");
    input.special_charge_description = "Shipping".to_owned();
    let number = save_order(&mut db, 5, &input);

    // The discount switch alone is not worth a warning: the customer
    // has no discount to lose.
    let opened = open(&db, 1, campaign(5), number, &settings()).unwrap();
    assert_eq!(
        opened.warnings,
        [
            Warning::SpecialCharge,
            Warning::ProcessingCharge,
            Warning::Tax,
            Warning::FlatAmount,
            Warning::FlatPercent,
        ]
    );
    assert_eq!(
        warning_line(&opened.warnings),
        "Check:  Special Chg/Proc. Chg/Tax/Flat Amount/Flat Percent"
    );

    let with_customer = OpenSettings {
        customer_discount_percent: m("10"),
        customer_has_order_comments: true,
        ..settings()
    };
    let opened = open(&db, 1, campaign(5), number, &with_customer).unwrap();
    assert_eq!(
        warning_line(&opened.warnings),
        "Check:  Comments/Special Chg/Proc. Chg/Discount/Tax/Flat Amount/Flat Percent"
    );

    // A customer with a discount is flagged on every order, new ones too.
    let opened = open(&db, 1, campaign(5), 0, &with_customer).unwrap();
    assert_eq!(warning_line(&opened.warnings), "Check:  Comments/Discount");
}

#[test]
fn avf_053_a_changed_order_is_saved_again_under_the_lowest_unused_number() {
    let mut db = new_database();
    let rules = OrderRules::default();
    assert_eq!(
        save_order(&mut db, 5, &order(vec![item("Perfume", 1, "40.00")])),
        1
    );
    assert_eq!(
        save_order(&mut db, 5, &order(vec![item("Lotion", 1, "9.99")])),
        2
    );
    pay(&db, 1, 1);
    pay(&db, 2, 2);

    // Order 2 changed: number 2 is free again and is the lowest unused.
    let changed = order(vec![item("Lotion", 3, "9.99")]);
    let mut place = placement(5);
    place.modified = "2007-03-20T08:00:00".to_owned();
    assert_eq!(
        change(&mut db, 2, &place, &changed, &rules, &Screen::default()).unwrap(),
        2
    );
    let opened = open(&db, 1, campaign(5), 2, &settings()).unwrap();
    assert_eq!(opened.items[0].quantity, 3);
    assert_eq!(opened.entered.as_deref(), Some("2007-03-17T10:00:00"));
    assert_eq!(opened.modified.as_deref(), Some("2007-03-20T08:00:00"));

    // With order 1 gone, a changed order 2 takes number 1. Its payment
    // stays under number 2.
    assert!(delete(&db, 1, campaign(5), 1).unwrap() > 0);
    assert_eq!(
        change(&mut db, 2, &place, &changed, &rules, &Screen::default()).unwrap(),
        1
    );
    assert_eq!(order_numbers(&db, 1, campaign(5)).unwrap(), [1]);
    assert_eq!(
        count(&db, "SELECT COUNT(*) FROM payments WHERE order_number = 2"),
        1
    );

    // A new order (opened as number 0) deletes nothing.
    assert_eq!(
        change(&mut db, 0, &place, &changed, &rules, &Screen::default()).unwrap(),
        2
    );
    assert_eq!(order_numbers(&db, 1, campaign(5)).unwrap(), [1, 2]);
}

#[test]
fn avf_053_a_changed_order_is_sorted_by_the_print_sequence() {
    let mut db = new_database();
    let rules = OrderRules::default();
    let mut soap = item("Soap", 1, "3.00");
    soap.page = "020".to_owned();
    let mut balm = item("Balm", 1, "4.00");
    balm.page = "007".to_owned();
    let input = order(vec![soap, balm]);

    let mut place = placement(5);
    place.print_sequence = PrintSequence::PageThenCatalogNumber;
    let number = change(&mut db, 0, &place, &input, &rules, &Screen::default()).unwrap();
    assert_eq!(products(&db, number), ["Balm", "Soap"]);

    place.print_sequence = PrintSequence::Entered;
    let number = change(&mut db, number, &place, &input, &rules, &Screen::default()).unwrap();
    assert_eq!(products(&db, number), ["Soap", "Balm"]);
}

#[test]
fn avf_053_deleting_an_order_removes_its_rows_and_keeps_its_payments() {
    let mut db = new_database();
    let number = save_order(&mut db, 5, &order(vec![item("Perfume", 1, "40.00")]));
    let other = save_order(&mut db, 5, &order(vec![item("Lotion", 1, "9.99")]));
    pay(&db, number, 1);

    let rows = count(&db, "SELECT COUNT(*) FROM orders WHERE order_number = 1");
    assert_eq!(
        delete(&db, 1, campaign(5), number).unwrap(),
        usize::try_from(rows).unwrap()
    );
    assert_eq!(order_numbers(&db, 1, campaign(5)).unwrap(), [other]);
    assert_eq!(count(&db, "SELECT COUNT(*) FROM payments"), 1);
    // Deleting an order that is not there is not an error.
    assert_eq!(delete(&db, 1, campaign(5), number).unwrap(), 0);
}

#[test]
fn avf_054_back_orders_are_processed_when_a_line_is_flagged_b_s_or_u() {
    let flagged = |back_order| {
        let mut flagged = item("Perfume", 1, "40.00");
        flagged.back_order = back_order;
        vec![item("Lotion", 1, "9.99"), flagged]
    };
    assert!(back_orders_present(&flagged(BackOrder::BackOrdered)));
    assert!(back_orders_present(&flagged(BackOrder::Substituted)));
    assert!(back_orders_present(&flagged(BackOrder::Unavailable)));
    assert!(!back_orders_present(&flagged(BackOrder::Processed)));
    assert!(!back_orders_present(&flagged(BackOrder::None)));
    assert!(!back_orders_present(&[]));
}

#[test]
fn avf_054_the_back_order_campaign_starts_as_the_next_one() {
    assert_eq!(first_back_order_campaign(campaign(5), 26), campaign(6));
    assert_eq!(first_back_order_campaign(campaign(25), 26), campaign(26));
    let next_year = av4_core::campaign::Campaign {
        year: 2008,
        number: 1,
    };
    assert_eq!(first_back_order_campaign(campaign(26), 26), next_year);
    assert_eq!(first_back_order_campaign(campaign(30), 26), next_year);
}

#[test]
fn avf_054_a_save_stops_unless_the_back_order_campaign_is_later() {
    let mut db = new_database();
    let rules = OrderRules::default();
    let number = save_order(&mut db, 5, &order(vec![item("Perfume", 1, "40.00")]));
    let rows_before = count(&db, "SELECT COUNT(*) FROM orders");

    let mut short = item("Perfume", 1, "40.00");
    short.back_order = BackOrder::BackOrdered;
    let input = order(vec![short, item("Lotion", 1, "9.99")]);
    for back in [campaign(5), campaign(4)] {
        let mut place = placement(5);
        place.back_order_campaign = back;
        let stopped =
            change(&mut db, number, &place, &input, &rules, &Screen::default()).unwrap_err();
        assert!(matches!(stopped, ChangeError::BackOrderCampaign));
        assert_eq!(
            stopped.to_string(),
            "Back Order Campaign Year/Number must Greater than the Current Campaign \
             Year/Number.  See the Backorder Option Tab to adjust campaign."
        );
        assert_eq!(stopped.to_string(), BACK_ORDER_CAMPAIGN_MESSAGE);
        // The saved order is still there, untouched.
        assert_eq!(count(&db, "SELECT COUNT(*) FROM orders"), rows_before);
    }

    // An order with no flagged line does not look at that campaign.
    let mut place = placement(5);
    place.back_order_campaign = campaign(4);
    let plain = order(vec![item("Lotion", 1, "9.99")]);
    assert_eq!(
        change(&mut db, number, &place, &plain, &rules, &Screen::default()).unwrap(),
        1
    );

    // A later campaign lets the save through, and the back ordered item
    // is added to the order there even though the screen did not ask
    // for processing.
    let place = placement(5);
    assert_eq!(
        change(&mut db, 1, &place, &input, &rules, &Screen::default()).unwrap(),
        1
    );
    assert_eq!(products(&db, 1), ["Perfume", "Lotion"]);
    let moved = open(&db, 1, campaign(6), 1, &settings()).unwrap();
    assert_eq!(moved.items.len(), 1);
    assert_eq!(moved.items[0].product, "Perfume");
    assert_eq!(moved.items[0].back_order, BackOrder::Processed);
}

#[test]
fn avf_059_an_order_can_be_copied_to_a_new_one() {
    let mut db = new_database();
    let mut cream = item("Hand Cream", 2, "12.99");
    cream.from_campaign = 3;
    cream.discount_percent = m("10");
    let mut input = order(vec![cream.clone(), item("Perfume", 1, "40.00")]);
    input.special_charge_amount = m("2.00");
    let number = save_order(&mut db, 3, &input);

    // Only the items come over, marked as from the current campaign.
    let copied = copy_items(&db, 1, campaign(3), number, campaign(5)).unwrap();
    assert_eq!(copied.len(), 2);
    assert_eq!(
        copied[0],
        Item {
            from_campaign: 5,
            ..cream
        }
    );
    assert_eq!(copied[1].product, "Perfume");
    assert_eq!(copied[1].from_campaign, 5);

    // The source order is untouched until the user says to delete it.
    assert_eq!(order_numbers(&db, 1, campaign(3)).unwrap(), [number]);
    assert!(
        copy_items(&db, 1, campaign(3), 9, campaign(5))
            .unwrap()
            .is_empty()
    );
    assert!(order_numbers(&db, 1, campaign(4)).unwrap().is_empty());
}

#[test]
fn avf_059_the_copy_tab_starts_at_the_campaign_before() {
    let mut db = new_database();
    let year = |year, number| av4_core::campaign::Campaign { year, number };
    assert_eq!(first_copy_campaign(&db, campaign(5)).unwrap(), campaign(4));
    // No orders at all: campaign 30 of the year before.
    assert_eq!(
        first_copy_campaign(&db, campaign(1)).unwrap(),
        year(2006, 30)
    );
    // The oldest order is this year's: campaign 1 of this year.
    save_order(&mut db, 2, &order(vec![item("Perfume", 1, "40.00")]));
    assert_eq!(first_copy_campaign(&db, campaign(1)).unwrap(), campaign(1));
    assert_eq!(
        first_copy_campaign(&db, year(2008, 1)).unwrap(),
        year(2007, 30)
    );
}
