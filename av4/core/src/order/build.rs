//! Working an order out into the rows that are saved.
//!
//! The steps, and their order, are the old `gSaveOrderRS`. Money is
//! rounded where that routine rounded it, so a rebuilt order adds up to
//! the same cents.
//!
//! The business helper's discount rows are not added here: they need the
//! helper's percents from the database, so `save` adds them
//! (`order/helper.rs`).

use crate::money::Money;
use crate::order::input::{BackOrder, ChargePolicy, Item, OrderInput, OrderRules};
use crate::order::labels;
use crate::order::rows::{BuiltOrder, MovedItem, Row, RowKind};
use crate::text::left;

/// Running sums over the items.
#[derive(Default)]
struct Sums {
    /// Every line total.
    order_total: Money,
    /// Line totals with tax 1 ticked.
    taxable_1: Money,
    /// Line totals with tax 2 ticked.
    taxable_2: Money,
    /// Line discounts, negative.
    line_discounts: Money,
    /// Line totals of the lines that had a line discount. The whole-order
    /// discount leaves these out.
    line_discount_basis: Money,
    /// Savings against regular prices.
    savings: Money,
    /// The old `curSavingsDiscounts`: it only ever counted a discount
    /// that came out above zero, which a refund line produces.
    savings_discounts: Money,
    /// Items that are not back ordered, unavailable or processed.
    regular_items: usize,
}

/// Hands out row positions.
struct Sequence(i64);

impl Sequence {
    fn next(&mut self) -> i64 {
        self.0 += 1;
        self.0
    }
}

/// Works an order out: one row per item, then the totals.
#[must_use]
pub fn build(input: &OrderInput, rules: &OrderRules) -> BuiltOrder {
    let mut sums = Sums::default();
    let mut sequence = Sequence(0);
    let mut rows = Vec::new();
    let mut moved = Vec::new();

    for typed in &input.items {
        let position = sequence.next();
        if typed.is_blank() {
            continue;
        }
        rows.push(detail_row(
            position, typed, input, rules, &mut sums, &mut moved,
        ));
    }

    let mut add = |kind: RowKind, product: String, amount: Money| {
        rows.push(Row::summary(sequence.next(), kind, product, amount));
    };

    add(RowKind::Line, labels::dashes(), Money::ZERO);
    add(
        RowKind::Subtotal,
        labels::SUBTOTAL.to_owned(),
        sums.order_total,
    );
    if !sums.line_discounts.is_zero() {
        add(
            RowKind::LineDiscounts,
            labels::LINE_DISCOUNTS.to_owned(),
            sums.line_discounts,
        );
    }

    let order_discount = order_discount(input, rules, &sums);
    if let Some((percent, amount)) = order_discount {
        // The old program took a row number here even when the discount
        // came to nothing and no row was kept.
        let position = sequence.next();
        if !amount.is_zero() {
            rows.push(Row::summary(
                position,
                RowKind::Discount,
                labels::order_discount(percent),
                amount,
            ));
        }
    }
    let order_discount = order_discount.map_or(Money::ZERO, |(_, amount)| amount);
    let mut add = |kind: RowKind, product: String, amount: Money| {
        rows.push(Row::summary(sequence.next(), kind, product, amount));
    };

    let charge = processing_charge(input, rules, &sums);
    if !charge.is_zero() {
        add(
            RowKind::Charge,
            labels::PROCESSING_CHARGE.to_owned(),
            charge,
        );
    }

    let discounts = sums.line_discounts + order_discount;
    let rate_1 = rules.working_tax_rate_1();
    let mut tax_1 = Money::ZERO;
    if rate_1 > Money::ZERO
        && input.switches.tax
        && (!sums.taxable_1.is_zero() || rules.tax_1_when_nothing_taxable)
    {
        let mut taxable = sums.taxable_1;
        if rules.tax_processing_charge_1 {
            taxable += charge;
        }
        if rules.tax_after_discounts {
            taxable += discounts;
        }
        tax_1 = taxable.percent_through_currency(rate_1);
        add(RowKind::Tax1, labels::tax(&rules.tax_desc_1, rate_1), tax_1);
    }

    let rate_2 = rules.working_tax_rate_2();
    let mut tax_2 = Money::ZERO;
    if rate_2 > Money::ZERO
        && input.switches.tax
        && (!sums.taxable_2.is_zero() || rules.tax_2_when_nothing_taxable)
    {
        let mut taxable = sums.taxable_2;
        if rules.tax_processing_charge_2 {
            taxable += charge;
        }
        if rules.tax_2_includes_tax_1 {
            taxable += tax_1;
        }
        if rules.tax_after_discounts {
            taxable += discounts;
        }
        tax_2 = taxable.percent_through_currency(rate_2);
        add(RowKind::Tax2, labels::tax(&rules.tax_desc_2, rate_2), tax_2);
    }

    let special = input.special_charge_amount;
    if !special.is_zero() {
        add(
            RowKind::SpecialCharge,
            labels::starred(&input.special_charge_description),
            special,
        );
    }

    let mut flat_amount = Money::ZERO;
    if !rules.flat_amount.is_zero() && input.switches.flat_amount {
        flat_amount = rules.flat_amount;
        add(
            RowKind::FlatCharge,
            labels::starred(&rules.flat_amount_desc),
            flat_amount,
        );
    }

    let mut flat_percent = Money::ZERO;
    if !rules.flat_percent.is_zero() && input.switches.flat_percent {
        flat_percent = sums
            .order_total
            .percent_through_currency(rules.flat_percent);
        add(
            RowKind::FlatCharge,
            labels::flat_percent(&rules.flat_percent_desc, rules.flat_percent),
            flat_percent,
        );
    }

    let mut switches = Row::summary(
        sequence.next(),
        RowKind::Options,
        String::new(),
        Money::ZERO,
    );
    switches.switch_letters = input.switches.letters();
    switches.this_order_discount_percent = input.this_order_discount_percent;
    rows.push(switches);

    let grand_total = sums.order_total
        + tax_1
        + tax_2
        + charge
        + order_discount
        + sums.line_discounts
        + special
        + flat_amount
        + flat_percent;
    rows.push(Row::summary(
        sequence.next(),
        RowKind::Total,
        labels::GRAND_TOTAL.to_owned(),
        grand_total,
    ));

    if rules.show_savings && sums.savings > Money::ZERO {
        let saved = sums.savings - sums.savings_discounts;
        rows.push(Row::summary(
            sequence.next(),
            RowKind::Savings,
            labels::total_savings(saved),
            Money::ZERO,
        ));
    }

    BuiltOrder {
        rows,
        moved_to_next_order: moved,
        grand_total,
    }
}

/// The percent in force for the whole-order discount, if any: the
/// "this order only" percent when over 0, else the customer's.
fn order_discount_percent(input: &OrderInput, rules: &OrderRules) -> Option<Money> {
    let this_order = input.this_order_discount_percent;
    let customer = rules.customer_discount_percent;
    if !input.switches.discount || (this_order <= Money::ZERO && customer <= Money::ZERO) {
        return None;
    }
    Some(if this_order > Money::ZERO {
        this_order
    } else {
        customer
    })
}

/// The whole-order discount: the percent and the (negative) amount. It
/// is taken on the subtotal less the lines that had their own discount.
fn order_discount(input: &OrderInput, rules: &OrderRules, sums: &Sums) -> Option<(Money, Money)> {
    let percent = order_discount_percent(input, rules)?;
    let basis = sums.order_total - sums.line_discount_basis;
    Some((percent, -basis.percent_into_currency(percent)))
}

/// The processing charge for this order, or nothing.
fn processing_charge(input: &OrderInput, rules: &OrderRules, sums: &Sums) -> Money {
    let applies = rules.processing_charge > Money::ZERO
        && input.switches.charge
        && !sums.order_total.is_zero()
        && rules.customer_pays_processing_charge;
    if !applies {
        return Money::ZERO;
    }
    let only_back_orders = sums.regular_items == 0;
    let suppressed = match input.charge_policy {
        ChargePolicy::Entered {
            suppress_when_only_back_orders,
        } => only_back_orders && suppress_when_only_back_orders,
        ChargePolicy::Shorts => only_back_orders,
        ChargePolicy::Rebuilt { charged_before } => !charged_before,
    };
    if suppressed {
        Money::ZERO
    } else {
        rules.processing_charge
    }
}

/// Works out one item's row and adds it to the running sums.
fn detail_row(
    position: i64,
    typed: &Item,
    input: &OrderInput,
    rules: &OrderRules,
    sums: &mut Sums,
    moved: &mut Vec<MovedItem>,
) -> Row {
    let mut item = typed.clone();
    // Text is cut to what the old database's fields held (AVF-097).
    item.page = left(&typed.page, labels::PAGE_WIDTH);
    item.catalog_number = left(&typed.catalog_number, labels::CATALOG_NUMBER_WIDTH);
    item.product = left(&typed.product, labels::ITEM_TEXT_WIDTH);
    item.shade = left(&typed.shade, labels::ITEM_TEXT_WIDTH);
    item.size = left(&typed.size, labels::ITEM_TEXT_WIDTH);
    item.unit_price = typed.unit_price.round_cents();
    item.reg_price = typed.reg_price.round_cents();
    item.earnings_flag = left(typed.earnings_flag.trim(), 1);
    item.notes = left(&typed.notes, labels::ITEM_TEXT_WIDTH);
    // A typed message is kept only on a line already marked processed,
    // and kept as typed: the old routine trimmed it and then put the
    // untrimmed text back.
    item.bo_message = if typed.back_order == BackOrder::Processed {
        left(&typed.bo_message, labels::MESSAGE_WIDTH)
    } else {
        String::new()
    };
    let mut unit_total = item.unit_price.times(item.price_quantity).round_cents();

    if matches!(typed.back_order, BackOrder::None | BackOrder::Substituted) {
        sums.regular_items += 1;
    }

    if input.process_back_orders {
        match typed.back_order {
            BackOrder::BackOrdered => {
                let mut next = item.clone();
                next.back_order = BackOrder::Processed;
                moved.push(MovedItem {
                    item: next,
                    unit_total,
                });
                item.back_order = BackOrder::Processed;
                item.bo_message =
                    labels::back_ordered(&rules.back_order_message, item.quantity, item.unit_price);
                zero_processed(&mut item);
                unit_total = Money::ZERO;
            }
            BackOrder::Unavailable => {
                item.back_order = BackOrder::Processed;
                item.bo_message = left(&rules.unavailable_message, labels::MESSAGE_WIDTH);
                zero_processed(&mut item);
                unit_total = Money::ZERO;
            }
            BackOrder::Processed => {
                item.bo_message = left(&typed.bo_message, labels::MESSAGE_WIDTH);
            }
            BackOrder::Substituted => {
                item.bo_message = left(&rules.substitution_message, labels::MESSAGE_WIDTH);
            }
            BackOrder::None => {}
        }
    }

    // Release 5.12.8 keeps the first message a line was given beside the
    // current one.
    item.bo_message_original = if typed.bo_message_original.is_empty() {
        item.bo_message.clone()
    } else {
        left(&typed.bo_message_original, labels::MESSAGE_WIDTH)
    };

    let mut row = Row::summary(position, RowKind::Detail, item.product.clone(), unit_total);

    let line_discount = -unit_total.percent_of_currency(item.discount_percent);
    if !line_discount.is_zero() {
        sums.line_discounts += line_discount;
        sums.line_discount_basis += unit_total;
        row.discount_message = labels::line_discount(item.discount_percent, line_discount);
        row.discount_applied = line_discount;
    } else if order_discount_percent(input, rules).is_some() {
        row.discount_applied = if input.this_order_discount_percent > Money::ZERO {
            -unit_total.percent_of_number(input.this_order_discount_percent)
        } else {
            -unit_total.percent_of_currency(rules.customer_discount_percent)
        };
    }
    if row.discount_applied > Money::ZERO {
        sums.savings_discounts += row.discount_applied;
    }

    sums.order_total += unit_total;
    if item.tax1 {
        sums.taxable_1 += unit_total;
    }
    if item.tax2 {
        sums.taxable_2 += unit_total;
    }

    row.tax_message = left(
        &tax_message(&item, unit_total, line_discount, input, rules),
        labels::MESSAGE_WIDTH,
    );

    if rules.show_savings
        && item.reg_price > item.unit_price
        && item.price_quantity > 0
        && item.unit_price > Money::ZERO
    {
        let regular = item.reg_price.times(item.price_quantity);
        let saved = regular - item.unit_price.times(item.price_quantity);
        row.savings_message = labels::saved(saved, regular);
        sums.savings += saved;
    }

    row.item = Some(item);
    row
}

/// "TAX1  .83 TAX2  .21": what each tax comes to on one line, when the
/// option to print tax sums on the order is on.
fn tax_message(
    item: &Item,
    unit_total: Money,
    line_discount: Money,
    input: &OrderInput,
    rules: &OrderRules,
) -> String {
    let mut message = String::new();
    if !rules.print_tax_calcs_on_order || !input.switches.tax {
        return message;
    }
    let taxed = if rules.tax_after_discounts {
        unit_total + line_discount
    } else {
        unit_total
    };
    let rate_1 = rules.working_tax_rate_1();
    if rate_1 > Money::ZERO && item.tax1 {
        let tax = taxed.percent_through_currency(rate_1);
        if !tax.is_zero() {
            message = labels::tax_message_part(&rules.tax_desc_1, tax);
        }
    }
    let rate_2 = rules.working_tax_rate_2();
    if rate_2 > Money::ZERO && item.tax2 {
        let tax = taxed.percent_through_currency(rate_2);
        if !tax.is_zero() {
            message.push(' ');
            message.push_str(&labels::tax_message_part(&rules.tax_desc_2, tax));
        }
    }
    message
}

/// Empties the amounts of an item that has been back ordered or marked
/// unavailable, so the row left behind can never be charged again.
fn zero_processed(item: &mut Item) {
    item.quantity = 0;
    item.price_quantity = 0;
    item.unit_price = Money::ZERO;
    item.discount_percent = Money::ZERO;
}
