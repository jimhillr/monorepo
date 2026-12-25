//! How an order adds up. Every expected amount here was worked out by
//! hand from the old program's rules (`gSaveOrderRS`, v5.8.30).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod common;

use av4_core::Money;
use av4_core::order::{
    BackOrder, BuiltOrder, ChargePolicy, Item, OrderInput, OrderRules, RowKind, Switches, build,
};
use common::{item, m};

/// Options with no processing charge, so a test sees one thing at a time.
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

fn label(built: &BuiltOrder, kind: RowKind) -> &str {
    &built.first(kind).unwrap().product
}

#[test]
fn avf_030_a_line_total_is_the_priced_quantity_times_the_price() {
    let mut three_for_two = item("Bubble Bath", 3, "4.99");
    three_for_two.price_quantity = 2;
    let built = build(
        &order(vec![item("Lipstick", 3, "4.99"), three_for_two]),
        &plain(),
    );
    let totals: Vec<Money> = built.details().map(|row| row.unit_total).collect();
    assert_eq!(totals, [m("14.97"), m("9.98")]);
    assert_eq!(built.amount(RowKind::Subtotal), m("24.95"));
    assert_eq!(built.grand_total, m("24.95"));
}

#[test]
fn avf_030_a_price_is_saved_to_the_cent() {
    let built = build(
        &order(vec![item("Soap", 2, "1.2349"), item("Comb", 1, "0.995")]),
        &plain(),
    );
    let prices: Vec<Money> = built
        .details()
        .map(|row| row.item.as_ref().unwrap().unit_price)
        .collect();
    assert_eq!(prices, [m("1.23"), m("1.00")]);
    assert_eq!(built.amount(RowKind::Subtotal), m("3.46"));
}

#[test]
fn avf_031_a_half_cent_rounds_to_the_even_cent() {
    assert_eq!(m("2.345").round_cents(), m("2.34"));
    assert_eq!(m("2.355").round_cents(), m("2.36"));
    assert_eq!(m("2.3451").round_cents(), m("2.35"));
    assert_eq!(m("2.3449").round_cents(), m("2.34"));
    assert_eq!(m("-2.345").round_cents(), m("-2.34"));
    assert_eq!(m("-2.355").round_cents(), m("-2.36"));
    // 10% of 0.25 is 2.5 cents: 2 cents, not 3.
    let mut cheap = item("Sample", 1, "0.25");
    cheap.discount_percent = m("10");
    let built = build(&order(vec![cheap]), &plain());
    assert_eq!(built.amount(RowKind::LineDiscounts), m("-0.02"));
    // 10% of 0.35 is 3.5 cents: 4 cents.
    let mut cheap = item("Sample", 1, "0.35");
    cheap.discount_percent = m("10");
    let built = build(&order(vec![cheap]), &plain());
    assert_eq!(built.amount(RowKind::LineDiscounts), m("-0.04"));
}

#[test]
fn avf_032_a_line_discount_comes_off_its_own_line() {
    let mut cream = item("Hand Cream", 2, "10.00");
    cream.discount_percent = m("15");
    let mut soap = item("Soap", 1, "9.99");
    soap.discount_percent = m("12.5");
    let built = build(&order(vec![cream, soap, item("Comb", 1, "3.00")]), &plain());

    let rows: Vec<_> = built.details().collect();
    assert_eq!(
        rows[0].unit_total,
        m("20.00"),
        "the line total stays before discount"
    );
    assert_eq!(rows[0].discount_applied, m("-3.00"));
    assert_eq!(rows[0].discount_message, "(Discount 15% for $-3.00)");
    assert_eq!(rows[1].discount_applied, m("-1.25"));
    assert_eq!(rows[1].discount_message, "(Discount 12.50% for $-1.25)");
    assert_eq!(rows[2].discount_applied, m("0"));
    assert_eq!(rows[2].discount_message, "");

    assert_eq!(built.amount(RowKind::Subtotal), m("32.99"));
    assert_eq!(
        label(&built, RowKind::LineDiscounts),
        "**  Line Item Discounts"
    );
    assert_eq!(built.amount(RowKind::LineDiscounts), m("-4.25"));
    assert_eq!(built.grand_total, m("28.74"));
}

#[test]
fn avf_032_an_order_with_no_line_discount_has_no_discount_row() {
    let built = build(&order(vec![item("Comb", 1, "3.00")]), &plain());
    assert!(built.first(RowKind::LineDiscounts).is_none());
}

/// The original worked a line discount out as a binary number
/// (`Round(total * percent / 100, 2)` on a `Double`), so a discount that
/// is half a cent on paper does not always go to the even cent. These
/// were worked out by hand from the binary sums.
#[test]
fn avf_032_a_half_cent_line_discount_follows_the_binary_sum() {
    let discount = |price: &str, percent: &str| {
        let mut line = item("Night Cream", 1, price);
        line.discount_percent = m(percent);
        let built = build(&order(vec![line]), &plain());
        built.details().next().unwrap().discount_applied
    };
    // 8.995 on paper. In binary 8.995 times 100 is a hair under 899.5.
    assert_eq!(discount("17.99", "50"), m("-8.99"), "the even cent is 9.00");
    // 4.105 on paper; in binary a hair over 410.5 cents.
    assert_eq!(discount("8.21", "50"), m("-4.11"), "the even cent is 4.10");
    // 4.395 on paper; in binary a hair under 439.5 cents.
    assert_eq!(discount("14.65", "30"), m("-4.39"), "the even cent is 4.40");
    // Where the binary sum is exactly half a cent, the even cent wins.
    assert_eq!(discount("5.99", "50"), m("-3.00"));
    assert_eq!(discount("1.29", "50"), m("-0.64"));
    // A refund line mirrors a sale.
    assert_eq!(discount("-17.99", "50"), m("8.99"));

    // The row of line discounts is the sum of the lines' own.
    let mut cream = item("Night Cream", 1, "17.99");
    cream.discount_percent = m("50");
    let mut soap = item("Soap", 1, "8.21");
    soap.discount_percent = m("50");
    let built = build(&order(vec![cream, soap]), &plain());
    assert_eq!(built.amount(RowKind::LineDiscounts), m("-13.10"));
    assert_eq!(
        built.details().next().unwrap().discount_message,
        "(Discount 50% for $-8.99)"
    );
    assert_eq!(built.grand_total, m("13.10"));
}

#[test]
fn avf_033_a_lines_share_of_the_customer_discount_follows_the_binary_sum() {
    let rules = OrderRules {
        customer_discount_percent: m("50"),
        ..plain()
    };
    let built = build(&order(vec![item("Night Cream", 1, "17.99")]), &rules);
    assert_eq!(
        built.details().next().unwrap().discount_applied,
        m("-8.99"),
        "the line's share, a binary sum"
    );
    assert_eq!(
        built.amount(RowKind::Discount),
        m("-9.00"),
        "the row itself passes through four decimals: 8.995 to the even cent"
    );

    let input = OrderInput {
        this_order_discount_percent: m("50"),
        ..order(vec![item("Soap", 1, "8.21")])
    };
    let built = build(&input, &plain());
    assert_eq!(built.details().next().unwrap().discount_applied, m("-4.11"));
    assert_eq!(built.amount(RowKind::Discount), m("-4.10"));
}

#[test]
fn avf_033_the_customer_discount_skips_lines_with_their_own_discount() {
    let mut cream = item("Hand Cream", 2, "10.00");
    cream.discount_percent = m("15");
    let rules = OrderRules {
        customer_discount_percent: m("10"),
        ..plain()
    };
    let built = build(&order(vec![cream, item("Perfume", 1, "30.00")]), &rules);

    assert_eq!(built.amount(RowKind::Subtotal), m("50.00"));
    assert_eq!(built.amount(RowKind::LineDiscounts), m("-3.00"));
    assert_eq!(label(&built, RowKind::Discount), "**  Special Discount 10%");
    assert_eq!(
        built.amount(RowKind::Discount),
        m("-3.00"),
        "10% of the 30.00 line only"
    );
    assert_eq!(built.grand_total, m("44.00"));
    let shares: Vec<Money> = built.details().map(|row| row.discount_applied).collect();
    assert_eq!(shares, [m("-3.00"), m("-3.00")]);
}

#[test]
fn avf_033_the_discount_switch_turns_the_customer_discount_off() {
    let rules = OrderRules {
        customer_discount_percent: m("10"),
        ..plain()
    };
    let mut input = order(vec![item("Perfume", 1, "30.00")]);
    input.switches.discount = false;
    let built = build(&input, &rules);
    assert!(built.first(RowKind::Discount).is_none());
    assert_eq!(built.grand_total, m("30.00"));
    assert_eq!(built.details().next().unwrap().discount_applied, m("0"));
}

#[test]
fn avf_034_a_discount_for_this_order_only_replaces_the_customers() {
    let rules = OrderRules {
        customer_discount_percent: m("10"),
        ..plain()
    };
    let mut input = order(vec![item("Perfume", 1, "30.00")]);
    input.this_order_discount_percent = m("5");
    let built = build(&input, &rules);
    assert_eq!(label(&built, RowKind::Discount), "**  Special Discount 5%");
    assert_eq!(built.amount(RowKind::Discount), m("-1.50"));
    assert_eq!(built.grand_total, m("28.50"));

    input.this_order_discount_percent = m("7.5");
    let built = build(&input, &plain());
    assert_eq!(
        label(&built, RowKind::Discount),
        "**  Special Discount 7.50%"
    );
    assert_eq!(built.amount(RowKind::Discount), m("-2.25"));
}

#[test]
fn avf_035_the_processing_charge_is_added_once_per_order() {
    let rules = OrderRules::default();
    let input = order(vec![item("Perfume", 1, "30.00"), item("Soap", 2, "2.00")]);
    let built = build(&input, &rules);
    assert_eq!(label(&built, RowKind::Charge), "**  Processing Charge");
    assert_eq!(built.amount(RowKind::Charge), m("0.75"));
    assert_eq!(built.grand_total, m("34.75"));
}

#[test]
fn avf_035_the_processing_charge_has_four_ways_to_be_off() {
    let input = order(vec![item("Perfume", 1, "30.00")]);
    let charged = |input: &OrderInput, rules: &OrderRules| {
        build(input, rules).first(RowKind::Charge).is_some()
    };
    assert!(charged(&input, &OrderRules::default()));

    let mut unticked = input.clone();
    unticked.switches.charge = false;
    assert!(
        !charged(&unticked, &OrderRules::default()),
        "the order's switch is off"
    );

    let exempt = OrderRules {
        customer_pays_processing_charge: false,
        ..OrderRules::default()
    };
    assert!(
        !charged(&input, &exempt),
        "the customer is marked as not paying it"
    );

    assert!(!charged(&input, &plain()), "Options has no charge set");

    let nothing = order(vec![item("Free Sample", 1, "0.00")]);
    assert!(
        !charged(&nothing, &OrderRules::default()),
        "the order comes to nothing"
    );
}

#[test]
fn avf_036_an_order_of_only_back_orders_can_skip_the_charge() {
    let mut late = item("Perfume", 1, "30.00");
    late.back_order = BackOrder::Processed;
    let only_late = order(vec![late.clone()]);
    let rules = OrderRules::default();
    let charge = |input: &OrderInput| build(input, &rules).amount(RowKind::Charge);
    let with = |input: &OrderInput, policy: ChargePolicy| {
        charge(&OrderInput {
            charge_policy: policy,
            ..input.clone()
        })
    };

    let keep = ChargePolicy::Entered {
        suppress_when_only_back_orders: false,
    };
    let skip = ChargePolicy::Entered {
        suppress_when_only_back_orders: true,
    };
    assert_eq!(
        with(&only_late, keep),
        m("0.75"),
        "the user answered: keep the charge"
    );
    assert_eq!(
        with(&only_late, skip),
        m("0"),
        "the user answered: leave it off"
    );
    assert_eq!(with(&only_late, ChargePolicy::Shorts), m("0"));

    let mixed = order(vec![late, item("Soap", 1, "2.00")]);
    assert_eq!(
        with(&mixed, skip),
        m("0.75"),
        "one regular item is enough to charge"
    );
    assert_eq!(with(&mixed, ChargePolicy::Shorts), m("0.75"));

    assert_eq!(
        with(
            &mixed,
            ChargePolicy::Rebuilt {
                charged_before: false
            }
        ),
        m("0")
    );
    assert_eq!(
        with(
            &mixed,
            ChargePolicy::Rebuilt {
                charged_before: true
            }
        ),
        m("0.75")
    );
}

#[test]
fn avf_037_tax_one_is_charged_on_the_taxed_lines() {
    let mut untaxed = item("Gift Card", 1, "5.00");
    untaxed.tax1 = false;
    let rules = OrderRules {
        tax_rate_1: m("7"),
        ..plain()
    };
    let built = build(&order(vec![item("Perfume", 1, "10.00"), untaxed]), &rules);
    assert_eq!(label(&built, RowKind::Tax1), "**  TAX1  7%");
    assert_eq!(built.amount(RowKind::Tax1), m("0.70"));
    assert_eq!(built.grand_total, m("15.70"));
    assert!(built.first(RowKind::Tax2).is_none());
}

#[test]
fn avf_037_tax_is_rounded_the_way_the_old_program_rounded_it() {
    let tax = |rate: &str, price: &str| {
        let rules = OrderRules {
            tax_rate_1: m(rate),
            ..plain()
        };
        build(&order(vec![item("Perfume", 1, price)]), &rules).amount(RowKind::Tax1)
    };
    // 8.25% of 10.00 is 82.5 cents: the even cent.
    assert_eq!(tax("8.25", "10.00"), m("0.82"));
    assert_eq!(tax("8.25", "10.20"), m("0.84"), "84.15 cents");
    assert_eq!(tax("8.375", "10.31"), m("0.86"), "86.346125 cents");
    // 8.375% of 4.12 is 34.505 cents. The old program held the sum to
    // four decimals on the way (0.3450), so the half cent it then saw
    // went to the even cent: 34, not 35.
    assert_eq!(tax("8.375", "4.12"), m("0.34"));
    assert_eq!(
        tax("8.375", "5.91"),
        m("0.50"),
        "49.49625 cents, held as 0.4950"
    );
    // Seen in an order the old program saved: 8.25% of 123.94 is
    // 1022.505 cents, and it charged 10.22.
    assert_eq!(tax("8.25", "123.94"), m("10.22"));
}

#[test]
fn avf_037_the_tax_switch_and_a_zero_rate_leave_tax_off() {
    let rules = OrderRules {
        tax_rate_1: m("7"),
        tax_rate_2: m("2"),
        ..plain()
    };
    let mut input = order(vec![item("Perfume", 1, "10.00")]);
    input.switches.tax = false;
    let built = build(&input, &rules);
    assert!(built.first(RowKind::Tax1).is_none());
    assert!(built.first(RowKind::Tax2).is_none());
    assert_eq!(built.grand_total, m("10.00"));

    let built = build(&order(vec![item("Perfume", 1, "10.00")]), &plain());
    assert!(
        built.first(RowKind::Tax1).is_none(),
        "a rate of 0 makes no row"
    );
}

#[test]
fn avf_037_a_tax_row_can_show_even_when_nothing_is_taxed() {
    let mut untaxed = item("Gift Card", 1, "5.00");
    untaxed.tax1 = false;
    let rules = OrderRules {
        tax_rate_1: m("7"),
        ..plain()
    };
    assert!(
        build(&order(vec![untaxed.clone()]), &rules)
            .first(RowKind::Tax1)
            .is_none()
    );
    let rules = OrderRules {
        tax_1_when_nothing_taxable: true,
        ..rules
    };
    let built = build(&order(vec![untaxed]), &rules);
    assert_eq!(built.first(RowKind::Tax1).unwrap().unit_total, m("0"));
}

#[test]
fn avf_038_tax_two_is_its_own_rate_on_its_own_lines() {
    let mut first_only = item("Book", 1, "20.00");
    first_only.tax2 = false;
    let rules = OrderRules {
        tax_rate_1: m("5"),
        tax_rate_2: m("7.5"),
        ..plain()
    };
    let built = build(
        &order(vec![item("Perfume", 1, "100.00"), first_only]),
        &rules,
    );
    assert_eq!(built.amount(RowKind::Tax1), m("6.00"));
    assert_eq!(label(&built, RowKind::Tax2), "**  TAX2  7.5%");
    assert_eq!(built.amount(RowKind::Tax2), m("7.50"));
    assert_eq!(built.grand_total, m("133.50"));
}

#[test]
fn avf_038_tax_two_can_be_charged_on_tax_one() {
    let rules = OrderRules {
        tax_rate_1: m("5"),
        tax_rate_2: m("7.5"),
        tax_2_includes_tax_1: true,
        ..plain()
    };
    let built = build(&order(vec![item("Perfume", 1, "100.00")]), &rules);
    assert_eq!(built.amount(RowKind::Tax1), m("5.00"));
    assert_eq!(
        built.amount(RowKind::Tax2),
        m("7.88"),
        "7.5% of 105.00 is 7.875"
    );
    assert_eq!(built.grand_total, m("112.88"));
}

/// With tax 2 on tax 1 and tax after discounts both on, the original
/// added tax 1 to the taxed total first and then took every discount
/// off, so the discounts come off once and tax 1 is taxed in full.
#[test]
fn avf_038_tax_two_on_tax_one_together_with_tax_after_discounts() {
    let mut cream = item("Hand Cream", 1, "100.00");
    cream.discount_percent = m("10");
    let rules = OrderRules {
        tax_rate_1: m("5"),
        tax_rate_2: m("7.5"),
        tax_2_includes_tax_1: true,
        tax_after_discounts: true,
        customer_discount_percent: m("20"),
        ..plain()
    };
    let built = build(&order(vec![cream, item("Perfume", 1, "50.00")]), &rules);
    assert_eq!(built.amount(RowKind::LineDiscounts), m("-10.00"));
    assert_eq!(built.amount(RowKind::Discount), m("-10.00"));
    assert_eq!(built.amount(RowKind::Tax1), m("6.50"), "5% of 130.00");
    assert_eq!(
        built.amount(RowKind::Tax2),
        m("10.24"),
        "7.5% of 150.00 + 6.50 - 20.00 = 136.50 is 10.2375"
    );
    assert_eq!(built.grand_total, m("146.74"));
}

#[test]
fn avf_039_tax_can_be_worked_out_after_discounts() {
    let mut cream = item("Hand Cream", 1, "100.00");
    cream.discount_percent = m("10");
    let before = OrderRules {
        tax_rate_1: m("8"),
        customer_discount_percent: m("20"),
        ..plain()
    };
    let after = OrderRules {
        tax_after_discounts: true,
        ..before.clone()
    };
    let input = order(vec![cream, item("Perfume", 1, "50.00")]);

    let built = build(&input, &before);
    assert_eq!(built.amount(RowKind::LineDiscounts), m("-10.00"));
    assert_eq!(built.amount(RowKind::Discount), m("-10.00"));
    assert_eq!(built.amount(RowKind::Tax1), m("12.00"), "8% of 150.00");
    assert_eq!(built.grand_total, m("142.00"));

    let built = build(&input, &after);
    assert_eq!(built.amount(RowKind::Tax1), m("10.40"), "8% of 130.00");
    assert_eq!(built.grand_total, m("140.40"));
}

/// The original took every discount off the taxed total, also the
/// discount on a line that is not taxed.
#[test]
fn avf_039_a_discount_on_an_untaxed_line_still_comes_off_the_taxed_total() {
    let mut gift_card = item("Gift Card", 1, "40.00");
    gift_card.discount_percent = m("25");
    gift_card.tax1 = false;
    let rules = OrderRules {
        tax_rate_1: m("8"),
        tax_after_discounts: true,
        ..plain()
    };
    let built = build(&order(vec![gift_card, item("Perfume", 1, "50.00")]), &rules);
    assert_eq!(built.amount(RowKind::LineDiscounts), m("-10.00"));
    assert_eq!(
        built.amount(RowKind::Tax1),
        m("3.20"),
        "8% of 50.00 - 10.00, though the 10.00 came off an untaxed line"
    );
    assert_eq!(built.grand_total, m("83.20"));
}

#[test]
fn avf_040_a_customers_own_tax_rate_replaces_the_options_rate() {
    let rules = OrderRules {
        tax_rate_1: m("8"),
        tax_rate_2: m("2"),
        customer_tax_rate_1: m("5"),
        ..plain()
    };
    let built = build(&order(vec![item("Perfume", 1, "100.00")]), &rules);
    assert_eq!(label(&built, RowKind::Tax1), "**  TAX1  5%");
    assert_eq!(built.amount(RowKind::Tax1), m("5.00"));
    assert_eq!(
        built.amount(RowKind::Tax2),
        m("2.00"),
        "tax 2 keeps the options rate"
    );

    let rules = OrderRules {
        customer_tax_rate_2: m("1.5"),
        ..rules
    };
    let built = build(&order(vec![item("Perfume", 1, "100.00")]), &rules);
    assert_eq!(label(&built, RowKind::Tax2), "**  TAX2  1.5%");
    assert_eq!(built.amount(RowKind::Tax2), m("1.50"));
}

#[test]
fn avf_041_the_processing_charge_is_taxed_only_when_options_says_so() {
    let input = order(vec![item("Perfume", 1, "100.00")]);
    let rules = OrderRules {
        tax_rate_1: m("8"),
        tax_rate_2: m("2"),
        ..OrderRules::default()
    };
    let built = build(&input, &rules);
    assert_eq!(built.amount(RowKind::Tax1), m("8.00"));
    assert_eq!(built.amount(RowKind::Tax2), m("2.00"));

    let rules = OrderRules {
        tax_processing_charge_1: true,
        ..rules
    };
    let built = build(&input, &rules);
    assert_eq!(built.amount(RowKind::Tax1), m("8.06"), "8% of 100.75");
    assert_eq!(
        built.amount(RowKind::Tax2),
        m("2.00"),
        "each tax has its own setting"
    );
    assert_eq!(built.grand_total, m("110.81"));

    let rules = OrderRules {
        tax_processing_charge_2: true,
        ..rules
    };
    assert_eq!(
        build(&input, &rules).amount(RowKind::Tax2),
        m("2.02"),
        "2% of 100.75 is 2.015"
    );
}

#[test]
fn avf_042_a_special_charge_or_credit_is_added_as_typed() {
    let mut input = order(vec![item("Perfume", 1, "30.00")]);
    input.special_charge_amount = m("3.50");
    input.special_charge_description = "Shipping".to_owned();
    let built = build(&input, &plain());
    assert_eq!(label(&built, RowKind::SpecialCharge), "**  Shipping");
    assert_eq!(built.amount(RowKind::SpecialCharge), m("3.50"));
    assert_eq!(built.grand_total, m("33.50"));

    input.special_charge_amount = m("-2.00");
    input.special_charge_description = "Returned jar".to_owned();
    let built = build(&input, &plain());
    assert_eq!(built.amount(RowKind::SpecialCharge), m("-2.00"));
    assert_eq!(built.grand_total, m("28.00"));
}

#[test]
fn avf_042_flat_surcharges_come_from_options() {
    let rules = OrderRules {
        flat_amount: m("1.00"),
        flat_percent: m("2.5"),
        ..plain()
    };
    let input = order(vec![item("Perfume", 1, "79.48")]);
    let built = build(&input, &rules);
    let flat: Vec<(&str, Money)> = built
        .rows
        .iter()
        .filter(|row| row.kind == RowKind::FlatCharge)
        .map(|row| (row.product.as_str(), row.unit_total))
        .collect();
    assert_eq!(
        flat,
        [
            ("**  Surcharge Amount", m("1.00")),
            ("**  Surcharge Percent 2.5%", m("1.99"))
        ],
        "2.5% of 79.48 is 1.987"
    );
    assert_eq!(built.grand_total, m("82.47"));

    let off = Switches {
        flat_amount: false,
        flat_percent: false,
        ..Switches::default()
    };
    let built = build(
        &OrderInput {
            switches: off,
            ..input
        },
        &rules,
    );
    assert!(built.first(RowKind::FlatCharge).is_none());
    assert_eq!(built.grand_total, m("79.48"));
}

/// One order with a bit of everything: used by the grand total test here
/// and worked through in docs/legacy/order-math.md.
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
fn avf_043_the_grand_total_is_the_sum_of_the_rows_above_it() {
    let (input, rules) = everything();
    let built = build(&input, &rules);
    assert_eq!(built.amount(RowKind::Subtotal), m("79.48"));
    assert_eq!(
        built.amount(RowKind::LineDiscounts),
        m("-2.60"),
        "10% of 25.98 is 2.598"
    );
    assert_eq!(
        built.amount(RowKind::Discount),
        m("-2.68"),
        "5% of 53.50 is 2.675"
    );
    assert_eq!(built.amount(RowKind::Charge), m("0.75"));
    assert_eq!(
        built.amount(RowKind::Tax1),
        m("4.95"),
        "7.5% of 65.98 is 4.9485"
    );
    assert_eq!(built.amount(RowKind::SpecialCharge), m("3.00"));
    assert_eq!(built.grand_total, m("85.49"));
    assert_eq!(built.amount(RowKind::Total), built.grand_total);

    let added: Money = built
        .rows
        .iter()
        .filter(|row| !matches!(row.kind, RowKind::Detail | RowKind::Total))
        .map(|row| row.unit_total)
        .sum();
    assert_eq!(added, built.grand_total);
    let lines: Money = built.details().map(|row| row.unit_total).sum();
    assert_eq!(lines, built.amount(RowKind::Subtotal));
}
