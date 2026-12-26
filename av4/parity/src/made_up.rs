//! Made-up people, products and amounts.
//!
//! Everything the suite types is invented here from syllables and a
//! seed. No customer's file is ever an input, and nothing here is copied
//! from one: names are nonsense words, phone numbers use the 555-01
//! range kept for fiction, and email goes to `example.com`.

use serde::{Deserialize, Serialize};

use crate::rng::Rng;

const STARTS: &[&str] = &[
    "Vo", "Mer", "Tav", "Zin", "Bru", "Hal", "Ix", "Quo", "Pel", "Dra", "Fen", "Osk", "Yul", "Nim",
];
const ENDS: &[&str] = &[
    "bak", "intu", "orra", "elle", "umph", "isto", "awn", "ek", "ilda", "oss", "yre", "amp",
];
const STREETS: &[&str] = &[
    "Larkspur Way",
    "Tin Kettle Road",
    "Ninth Orchard",
    "Mill Pond Lane",
];
const TOWNS: &[&str] = &["Farrowmere", "Calder Notch", "Wickham Dell", "Upper Sallow"];
const STATES: &[&str] = &["OH", "NV", "TX", "ME", "WA"];
const THINGS: &[&str] = &[
    "Hand Cream",
    "Lip Balm",
    "Bath Oil",
    "Body Mist",
    "Nail Color",
    "Soap Bar",
];
const SHADES: &[&str] = &["Rose", "Amber", "Fern", "Slate", ""];
const SIZES: &[&str] = &["1 oz", "50 ml", "3.4 fl oz", ""];

/// Text that has tripped programs before: empty, an apostrophe, a
/// double quote, the longest a field holds, and letters with accents.
const AWKWARD: &[&str] = &[
    "",
    "O'Vobak",
    "The \"Best\" One",
    "Ñandú Élan",
    "   padded   ",
];

/// A customer as a person would type one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Customer {
    /// First name.
    pub first: String,
    /// Last name.
    pub last: String,
    /// Street address.
    pub address: String,
    /// City.
    pub city: String,
    /// State.
    pub state: String,
    /// Zip code.
    pub zip: String,
    /// Phone number.
    pub phone: String,
    /// Email address.
    pub email: String,
    /// Their standing discount, in hundredths of a percent.
    pub discount: u32,
}

/// A product of a campaign's catalog.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Product {
    /// Catalog number.
    pub number: String,
    /// Page of the brochure.
    pub page: u32,
    /// Description.
    pub description: String,
    /// Shade or fragrance.
    pub shade: String,
    /// Size.
    pub size: String,
    /// Price, in cents.
    pub price: i64,
    /// Regular price, in cents.
    pub regular_price: i64,
    /// Whether the first tax applies.
    pub tax_1: bool,
    /// Whether the second tax applies.
    pub tax_2: bool,
}

/// One line of an order.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Line {
    /// The catalog number typed.
    pub product: String,
    /// How many.
    pub quantity: i64,
    /// Price each, in cents, when typed over the catalog's.
    pub price: Option<i64>,
    /// Line discount, in hundredths of a percent.
    pub discount: u32,
    /// A special price, in cents.
    pub special_price: Option<i64>,
    /// A note on the line.
    pub note: String,
    /// Marked back ordered.
    pub back_ordered: bool,
}

fn word(rng: &mut Rng) -> String {
    let start = rng.pick(STARTS).copied().unwrap_or("Vo");
    let end = rng.pick(ENDS).copied().unwrap_or("bak");
    format!("{start}{end}")
}

/// A price in cents, often with odd cents, sometimes zero.
pub fn price(rng: &mut Rng) -> i64 {
    match rng.below(20) {
        0 => 0,
        1 => 1,
        2 => 999_999,
        _ => i64::try_from(rng.between(49, 6_999)).unwrap_or(499),
    }
}

/// A percent in hundredths: mostly none, else whole, half and odd ones.
pub fn percent(rng: &mut Rng) -> u32 {
    match rng.below(8) {
        0 => 1_000,
        1 => 1_250,
        2 => 3_333,
        3 => 10_000,
        _ => 0,
    }
}

/// Text for a free field: mostly a plain made-up word, sometimes one of
/// the awkward ones, sometimes as long as the field allows.
pub fn text(rng: &mut Rng, longest: usize) -> String {
    match rng.below(12) {
        0 => rng.pick(AWKWARD).copied().unwrap_or("").to_owned(),
        1 => "W".repeat(longest),
        _ => word(rng),
    }
}

/// A made-up customer.
pub fn customer(rng: &mut Rng) -> Customer {
    let first = text(rng, 30);
    // A customer needs a last name to be found again, so it is never
    // empty.
    let last = format!("{}{}", word(rng), if rng.chance(1, 10) { "'s" } else { "" });
    let handle = last.to_lowercase().replace('\'', "");
    Customer {
        first,
        address: format!(
            "{} {}",
            rng.between(1, 9_999),
            rng.pick(STREETS).copied().unwrap_or("Larkspur Way")
        ),
        city: rng.pick(TOWNS).copied().unwrap_or("Farrowmere").to_owned(),
        state: rng.pick(STATES).copied().unwrap_or("OH").to_owned(),
        zip: format!("{:05}", rng.below(100_000)),
        phone: format!("555-01{:02}", rng.below(100)),
        email: format!("{handle}@example.com"),
        discount: percent(rng),
        last,
    }
}

/// A made-up product with catalog number `number`.
pub fn product(rng: &mut Rng, number: u32) -> Product {
    let price = price(rng);
    Product {
        number: format!("{number:06}"),
        page: u32::try_from(rng.between(1, 240)).unwrap_or(1),
        description: format!(
            "{} {}",
            word(rng),
            rng.pick(THINGS).copied().unwrap_or("Soap Bar")
        ),
        shade: rng.pick(SHADES).copied().unwrap_or("").to_owned(),
        size: rng.pick(SIZES).copied().unwrap_or("").to_owned(),
        price,
        regular_price: price + i64::try_from(rng.below(500)).unwrap_or(0),
        tax_1: rng.chance(3, 4),
        tax_2: rng.chance(1, 4),
    }
}

/// A made-up order line for one of `products` (catalog numbers).
pub fn line(rng: &mut Rng, products: &[String]) -> Line {
    Line {
        // Now and then a number the catalog does not have.
        product: if rng.chance(1, 10) {
            "999999".to_owned()
        } else {
            rng.pick(products)
                .cloned()
                .unwrap_or_else(|| "999999".to_owned())
        },
        quantity: match rng.below(12) {
            0 => 0,
            1 => -1,
            2 => 144,
            _ => i64::try_from(rng.between(1, 6)).unwrap_or(1),
        },
        price: rng.chance(1, 4).then(|| price(rng)),
        discount: percent(rng),
        special_price: rng.chance(1, 8).then(|| price(rng)),
        note: if rng.chance(1, 5) {
            text(rng, 255)
        } else {
            String::new()
        },
        back_ordered: rng.chance(1, 10),
    }
}

#[cfg(test)]
mod tests {
    use super::{customer, line, product};
    use crate::rng::Rng;

    #[test]
    fn made_up_people_cannot_be_reached() {
        let mut rng = Rng::new(11);
        for _ in 0..200 {
            let person = customer(&mut rng);
            assert!(person.phone.starts_with("555-01"));
            assert!(person.email.ends_with("@example.com"));
            assert!(!person.last.is_empty());
        }
    }

    #[test]
    fn the_same_seed_makes_the_same_data() {
        let make = || {
            let mut rng = Rng::new(5);
            let item = product(&mut rng, 1);
            (
                customer(&mut rng),
                line(&mut rng, &[item.number.clone()]),
                item,
            )
        };
        assert_eq!(make(), make());
    }
}
