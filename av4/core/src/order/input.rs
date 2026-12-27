//! What goes into an order: the items, the switches on the order screen,
//! the customer's own settings and the program's options.

use crate::money::Money;

/// What happened to an item that could not be delivered as ordered.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BackOrder {
    /// A normal item.
    #[default]
    None,
    /// "B": back ordered. It moves to the customer's order in the campaign
    /// chosen for back orders.
    BackOrdered,
    /// "U": unavailable. It stays on the order at no cost.
    Unavailable,
    /// "P": already dealt with on an earlier save. It keeps its message
    /// and is left out of the order summary sent to the company.
    Processed,
    /// "S": a substitute was sent.
    Substituted,
}

impl BackOrder {
    /// The one-letter flag stored with the item ("" for a normal item).
    #[must_use]
    pub fn flag(self) -> &'static str {
        match self {
            BackOrder::None => "",
            BackOrder::BackOrdered => "B",
            BackOrder::Unavailable => "U",
            BackOrder::Processed => "P",
            BackOrder::Substituted => "S",
        }
    }

    /// Reads the stored flag. Anything unknown is a normal item.
    #[must_use]
    pub fn from_flag(flag: &str) -> BackOrder {
        match flag.trim() {
            "B" => BackOrder::BackOrdered,
            "U" => BackOrder::Unavailable,
            "P" => BackOrder::Processed,
            "S" => BackOrder::Substituted,
            _ => BackOrder::None,
        }
    }
}

/// One line of the order grid, as typed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    /// Brochure page.
    pub page: String,
    /// The product's catalog number.
    pub catalog_number: String,
    /// The campaign the product's price came from (0 when not looked up).
    pub from_campaign: i64,
    /// Product name.
    pub product: String,
    /// Shade, color or fragrance.
    pub shade: String,
    /// Size.
    pub size: String,
    /// How many the customer gets.
    pub quantity: i64,
    /// How many are paid for (a "2 for" offer can differ from quantity).
    pub price_quantity: i64,
    /// Price of one. Rounded to the cent when saved.
    pub unit_price: Money,
    /// Regular price of one, for the savings line.
    pub reg_price: Money,
    /// Discount on this line alone, as a percent.
    pub discount_percent: Money,
    /// Back order state.
    pub back_order: BackOrder,
    /// The earnings type code of the product ("R", "F" or the user's own).
    pub earnings_flag: String,
    /// The message already on a processed item.
    pub bo_message: String,
    /// Tax 1 applies to this line.
    pub tax1: bool,
    /// Tax 2 applies to this line.
    pub tax2: bool,
    /// How many came out of the representative's own stock.
    pub used_from_inventory: i64,
    /// The line's note (release 5.12.8). Saved as typed, up to 255
    /// characters.
    pub notes: String,
    /// The line's special price (release 5.12.8). Saved as typed; it
    /// changes no sum.
    pub special_price: Money,
    /// The first back order message the line was given (release
    /// 5.12.8), kept when the message beside it changes. Filled in at
    /// the save that gives the line its first message.
    pub bo_message_original: String,
}

impl Default for Item {
    fn default() -> Item {
        Item {
            page: String::new(),
            catalog_number: String::new(),
            from_campaign: 0,
            product: String::new(),
            shade: String::new(),
            size: String::new(),
            quantity: 0,
            price_quantity: 0,
            unit_price: Money::ZERO,
            reg_price: Money::ZERO,
            discount_percent: Money::ZERO,
            back_order: BackOrder::None,
            earnings_flag: String::new(),
            bo_message: String::new(),
            // The old grid treated an unset tax box as ticked.
            tax1: true,
            tax2: true,
            used_from_inventory: 0,
            notes: String::new(),
            special_price: Money::ZERO,
            bo_message_original: String::new(),
        }
    }
}

impl Item {
    /// True for a grid row with nothing typed in it. Such a row is not
    /// saved.
    #[must_use]
    pub fn is_blank(&self) -> bool {
        self.page.is_empty()
            && self.catalog_number.is_empty()
            && self.product.is_empty()
            && self.shade.is_empty()
            && self.size.is_empty()
            && self.quantity == 0
            && self.unit_price.round_cents().is_zero()
    }
}

/// The tick boxes on the order screen. Each one lets a charge or discount
/// apply to this order; unticking it leaves that amount off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Switches {
    /// Processing charge.
    pub charge: bool,
    /// Whole-order discount.
    pub discount: bool,
    /// Tax 1 and tax 2.
    pub tax: bool,
    /// The flat amount surcharge from Options.
    pub flat_amount: bool,
    /// The flat percent surcharge from Options.
    pub flat_percent: bool,
}

impl Default for Switches {
    fn default() -> Switches {
        Switches {
            charge: true,
            discount: true,
            tax: true,
            flat_amount: true,
            flat_percent: true,
        }
    }
}

impl Switches {
    /// The five letters stored with the order: Y or N for charge,
    /// discount, tax, flat amount and flat percent, in that order.
    #[must_use]
    pub fn letters(self) -> String {
        [
            self.charge,
            self.discount,
            self.tax,
            self.flat_amount,
            self.flat_percent,
        ]
        .iter()
        .map(|on| if *on { 'Y' } else { 'N' })
        .collect()
    }

    /// Reads the five stored letters. A missing or unknown letter counts
    /// as ticked, which is how a new order starts.
    #[must_use]
    pub fn from_letters(letters: &str) -> Switches {
        let mut on = letters.chars().map(|c| c != 'N');
        let mut next = || on.next().unwrap_or(true);
        Switches {
            charge: next(),
            discount: next(),
            tax: next(),
            flat_amount: next(),
            flat_percent: next(),
        }
    }
}

/// The settings an order is worked out under: the program's options and
/// the customer's own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OrderRules {
    /// Options: tax 1 rate, a percent.
    pub tax_rate_1: Money,
    /// Options: tax 2 rate, a percent.
    pub tax_rate_2: Money,
    /// Options: the name of tax 1 on the invoice.
    pub tax_desc_1: String,
    /// Options: the name of tax 2 on the invoice.
    pub tax_desc_2: String,
    /// Options: the processing charge added to an order.
    pub processing_charge: Money,
    /// Options: tax 1 also applies to the processing charge.
    pub tax_processing_charge_1: bool,
    /// Options: tax 2 also applies to the processing charge.
    pub tax_processing_charge_2: bool,
    /// Options: show a tax 1 row even when nothing on the order is taxed.
    pub tax_1_when_nothing_taxable: bool,
    /// Options: show a tax 2 row even when nothing on the order is taxed.
    pub tax_2_when_nothing_taxable: bool,
    /// Options: tax is worked out after discounts come off.
    pub tax_after_discounts: bool,
    /// Options: tax 2 is also charged on the tax 1 amount.
    pub tax_2_includes_tax_1: bool,
    /// Options: a fixed surcharge on every order (0 for none).
    pub flat_amount: Money,
    /// Options: the surcharge's name on the invoice.
    pub flat_amount_desc: String,
    /// Options: a surcharge as a percent of the subtotal (0 for none).
    pub flat_percent: Money,
    /// Options: that surcharge's name on the invoice.
    pub flat_percent_desc: String,
    /// Options: the message put on a back ordered item.
    pub back_order_message: String,
    /// Options: the message put on an unavailable item.
    pub unavailable_message: String,
    /// Options: the message put on a substituted item.
    pub substitution_message: String,
    /// Options: print each line's tax on the order.
    pub print_tax_calcs_on_order: bool,
    /// Options: show what the customer saved against regular prices.
    pub show_savings: bool,
    /// Customer: their own tax 1 rate. Used instead of the option's rate
    /// when it is not 0.
    pub customer_tax_rate_1: Money,
    /// Customer: their own tax 2 rate, likewise.
    pub customer_tax_rate_2: Money,
    /// Customer: their standing discount, a percent.
    pub customer_discount_percent: Money,
    /// Customer: this customer pays the processing charge.
    pub customer_pays_processing_charge: bool,
}

impl Default for OrderRules {
    /// The options of a new database and a new customer.
    fn default() -> OrderRules {
        OrderRules {
            tax_rate_1: Money::ZERO,
            tax_rate_2: Money::ZERO,
            tax_desc_1: "TAX1".to_owned(),
            tax_desc_2: "TAX2".to_owned(),
            processing_charge: Money::from_cents(75),
            tax_processing_charge_1: false,
            tax_processing_charge_2: false,
            tax_1_when_nothing_taxable: false,
            tax_2_when_nothing_taxable: false,
            tax_after_discounts: false,
            tax_2_includes_tax_1: false,
            flat_amount: Money::ZERO,
            flat_amount_desc: "Surcharge Amount".to_owned(),
            flat_percent: Money::ZERO,
            flat_percent_desc: "Surcharge Percent".to_owned(),
            back_order_message: "** Back Ordered **".to_owned(),
            unavailable_message: "** Unavailable **".to_owned(),
            substitution_message: "** Substitution **".to_owned(),
            print_tax_calcs_on_order: false,
            show_savings: false,
            customer_tax_rate_1: Money::ZERO,
            customer_tax_rate_2: Money::ZERO,
            customer_discount_percent: Money::ZERO,
            customer_pays_processing_charge: true,
        }
    }
}

impl OrderRules {
    /// The tax 1 rate in force: the customer's own when set.
    #[must_use]
    pub fn working_tax_rate_1(&self) -> Money {
        if self.customer_tax_rate_1.is_zero() {
            self.tax_rate_1
        } else {
            self.customer_tax_rate_1
        }
    }

    /// The tax 2 rate in force: the customer's own when set.
    #[must_use]
    pub fn working_tax_rate_2(&self) -> Money {
        if self.customer_tax_rate_2.is_zero() {
            self.tax_rate_2
        } else {
            self.customer_tax_rate_2
        }
    }
}

/// Everything the order screen hands over when an order is saved.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OrderInput {
    /// The grid's lines, top to bottom, blank lines included.
    pub items: Vec<Item>,
    /// The tick boxes.
    pub switches: Switches,
    /// "Discount percent, this order only". Over 0, it is used instead
    /// of the customer's standing discount.
    pub this_order_discount_percent: Money,
    /// A one-off charge (or a credit, when negative) typed on the order.
    pub special_charge_amount: Money,
    /// The words for that charge on the invoice.
    pub special_charge_description: String,
    /// Back ordered items are moved to the next order and unavailable
    /// and substituted items get their messages. Off, the items are
    /// saved as typed.
    pub process_back_orders: bool,
    /// Who is saving the order, which decides the processing charge on
    /// an order that holds only back orders.
    pub charge_policy: ChargePolicy,
}

/// Who is saving the order. It matters for one thing: whether an order
/// gets the processing charge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChargePolicy {
    /// The order screen. For an order holding nothing but back ordered,
    /// unavailable or processed items the old program asked "This order
    /// contains only backordered items. Do you wish to suppress the
    /// processing charge."; the screen asks and passes the answer.
    Entered {
        /// The user's answer to that question.
        suppress_when_only_back_orders: bool,
    },
    /// The utility that moves short-shipped items: an order holding only
    /// back orders never gets the charge.
    Shorts,
    /// A utility that rebuilds saved orders (a price update): the order
    /// keeps the charge only if it had one.
    Rebuilt {
        /// The saved order had a processing charge row.
        charged_before: bool,
    },
}

impl Default for ChargePolicy {
    fn default() -> ChargePolicy {
        ChargePolicy::Entered {
            suppress_when_only_back_orders: false,
        }
    }
}
