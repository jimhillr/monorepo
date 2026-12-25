//! Money and percents, kept the way Visual Basic's `Currency` kept them.
//!
//! A `Currency` is a whole number of ten-thousandths, so 12.34 is 123400.
//! The old program stored prices, totals, tax rates and discount percents
//! in that type, and its sums depend on two habits of the language:
//!
//! * `Round(x, 2)` rounds a tie to the even cent (2.345 becomes 2.34 and
//!   2.355 becomes 2.36), not always up.
//! * A value put into a `Currency` is first rounded to four decimals, the
//!   same way.
//!
//! * A sum that divides, or that takes in a plain number, is worked out
//!   as a binary `Double`, so `Round` there sees a binary number and not
//!   the decimal one: half of 2.49 is 1.245 on paper and goes to 1.25,
//!   where the even cent would be 1.24.
//!
//! The percent helpers below follow the old expressions step by step, so
//! a tax rate such as 8.375 gives the cent the old program gave.

use std::fmt;
use std::ops::{Add, AddAssign, Neg, Sub};

/// Ten-thousandths in one unit.
const SCALE: i128 = 10_000;

/// An amount of money, or a percent, to four decimals.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Money(i64);

impl Money {
    /// Nothing.
    pub const ZERO: Money = Money(0);

    /// An amount from whole ten-thousandths, as the database stores it.
    #[must_use]
    pub const fn from_raw(ten_thousandths: i64) -> Money {
        Money(ten_thousandths)
    }

    /// An amount from whole cents: 1234 is 12.34.
    #[must_use]
    pub const fn from_cents(cents: i64) -> Money {
        Money(cents * 100)
    }

    /// The amount in ten-thousandths, as the database stores it.
    #[must_use]
    pub const fn raw(self) -> i64 {
        self.0
    }

    /// True when the amount is exactly nothing.
    #[must_use]
    pub const fn is_zero(self) -> bool {
        self.0 == 0
    }

    /// Reads "12.34", "-0.5", ".75" or "7". More than four decimals, or
    /// anything that is not a plain number, is `None`.
    #[must_use]
    pub fn parse(text: &str) -> Option<Money> {
        let text = text.trim();
        let (negative, digits) = match text.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, text.strip_prefix('+').unwrap_or(text)),
        };
        let (whole, fraction) = digits.split_once('.').unwrap_or((digits, ""));
        if whole.is_empty() && fraction.is_empty() {
            return None;
        }
        if fraction.len() > 4
            || !whole
                .chars()
                .chain(fraction.chars())
                .all(|c| c.is_ascii_digit())
        {
            return None;
        }
        let whole: i64 = if whole.is_empty() {
            0
        } else {
            whole.parse().ok()?
        };
        let mut fraction_units: i64 = if fraction.is_empty() {
            0
        } else {
            fraction.parse().ok()?
        };
        for _ in fraction.len()..4 {
            fraction_units *= 10;
        }
        let units = whole.checked_mul(10_000)?.checked_add(fraction_units)?;
        Some(Money(if negative { -units } else { units }))
    }

    /// `Round(x, 2)`: to the cent, a tie going to the even cent.
    #[must_use]
    pub fn round_cents(self) -> Money {
        Money(narrow(div_half_even(i128::from(self.0), 100) * 100))
    }

    /// The amount times a whole number, such as a quantity.
    #[must_use]
    pub fn times(self, count: i64) -> Money {
        Money(self.0.saturating_mul(count))
    }

    /// `Round(amount * percent / 100, 2)` where the percent is a plain
    /// number (the old `Val(text)`, a `Double`): the whole sum is done in
    /// binary and `Round` is given the binary result.
    #[must_use]
    pub fn percent_of_number(self, percent: Money) -> Money {
        round_double_cents(self.as_double() * percent.as_double() / 100.0)
    }

    /// `Round(amount * percent / 100, 2)` where both are `Currency`: the
    /// product is first held to four decimals, then the hundredth is taken
    /// as a binary `Double` and `Round` is given that. A line discount is
    /// worked out this way; the saved orders the port was checked against
    /// agree with it on every line (docs/legacy/order-math.md).
    #[must_use]
    pub fn percent_of_currency(self, percent: Money) -> Money {
        let product = Money(narrow(currency_product(self, percent)));
        round_double_cents(product.as_double() / 100.0)
    }

    /// `c = (amount * percent) / 100` then `Round(c, 2)` where `c` is a
    /// `Currency`: the product is held to four decimals, the hundredth is
    /// held to four decimals again, and that is rounded to the cent. Tax
    /// and the flat percent charge are worked out this way.
    #[must_use]
    pub fn percent_through_currency(self, percent: Money) -> Money {
        let product = currency_product(self, percent);
        Money(narrow(div_half_even(product, 100))).round_cents()
    }

    /// `c = amount * (percent / 100)` then `Round(c, 2)` where `c` is a
    /// `Currency`: the exact result is held to four decimals, then rounded
    /// to the cent. The whole-order discount is worked out this way.
    #[must_use]
    pub fn percent_into_currency(self, percent: Money) -> Money {
        let product = i128::from(self.0) * i128::from(percent.0);
        Money(narrow(div_half_even(product, 1_000_000))).round_cents()
    }

    /// The amount as the `Double` Visual Basic made of a `Currency`.
    #[expect(
        clippy::cast_precision_loss,
        reason = "the old program lost the same digits; amounts here are far below 2^53"
    )]
    fn as_double(self) -> f64 {
        self.0 as f64 / 10_000.0
    }

    /// The legacy `Format(x, "###,###,##0.00")`: "1,234.50", "-0.75".
    #[must_use]
    pub fn grouped(self) -> String {
        let cents = self.cents_for_display();
        let sign = if cents < 0 { "-" } else { "" };
        let cents = cents.unsigned_abs();
        format!("{sign}{}.{:02}", group_thousands(cents / 100), cents % 100)
    }

    /// Whole cents for showing. `Format` rounds a tie away from zero,
    /// unlike `Round`; stored amounts are already whole cents, so this
    /// only matters for a percent typed with three or four decimals.
    fn cents_for_display(self) -> i64 {
        let cents = self.0 / 100;
        match self.0 % 100 {
            rest if rest >= 50 => cents + 1,
            rest if rest <= -50 => cents - 1,
            _ => cents,
        }
    }

    /// The legacy `Format(x, "###,###,###.00")`: like [`Money::grouped`]
    /// but with no digit before the point under one: ".50".
    #[must_use]
    pub fn grouped_no_leading_zero(self) -> String {
        strip_leading_zero(&self.grouped())
    }

    /// The legacy `Format(x, "###.00")`: "12.50", ".99", no commas.
    #[must_use]
    pub fn plain_cents_no_leading_zero(self) -> String {
        strip_leading_zero(&self.grouped().replace(',', ""))
    }

    /// The legacy `FormatCurrency(x)` on a US system: "$1,234.50", and a
    /// negative amount in brackets: "($0.75)".
    #[must_use]
    pub fn dollars(self) -> String {
        let text = self.grouped();
        match text.strip_prefix('-') {
            Some(rest) => format!("(${rest})"),
            None => format!("${text}"),
        }
    }

    /// The legacy `Trim(x)` of a `Currency`: as few decimals as the value
    /// needs, with a digit before the point: "7", "8.25", "0.5".
    #[must_use]
    pub fn shortest(self) -> String {
        let sign = if self.0 < 0 { "-" } else { "" };
        let units = self.0.unsigned_abs();
        let fraction = format!("{:04}", units % 10_000);
        let fraction = fraction.trim_end_matches('0');
        if fraction.is_empty() {
            format!("{sign}{}", units / 10_000)
        } else {
            format!("{sign}{}.{fraction}", units / 10_000)
        }
    }

    /// The legacy `Trim(Str(x))`: like [`Money::shortest`] but with no
    /// digit before the point under one: ".5".
    #[must_use]
    pub fn shortest_no_leading_zero(self) -> String {
        strip_leading_zero(&self.shortest())
    }

    /// A percent as the old labels wrote it: "10" when whole, else two
    /// decimals, "12.50" (`Format(x, "#0.00")`, then `"#0"` if it ended
    /// in ".00").
    #[must_use]
    pub fn percent_label(self) -> String {
        let text = self.grouped().replace(',', "");
        match text.strip_suffix(".00") {
            Some(whole) => whole.to_owned(),
            None => text,
        }
    }
}

/// `Currency * Currency`: the product held to four decimals, returned in
/// ten-thousandths.
pub(crate) fn currency_product(a: Money, b: Money) -> i128 {
    div_half_even(i128::from(a.0) * i128::from(b.0), SCALE)
}

/// `Round(x, 2)` of a `Double`: the amount times 100, then to the
/// nearest whole cent, a tie in the binary number going to the even cent.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a float cast pins at the limits, and amounts are far below them"
)]
fn round_double_cents(amount: f64) -> Money {
    let cents = (amount * 100.0).round_ties_even() as i64;
    Money(narrow(i128::from(cents) * 100))
}

/// Divides and rounds a tie to the even neighbor ("banker's rounding").
pub(crate) fn div_half_even(value: i128, divisor: i128) -> i128 {
    let quotient = value.div_euclid(divisor);
    let remainder = value.rem_euclid(divisor);
    let twice = remainder * 2;
    if twice > divisor || (twice == divisor && quotient % 2 != 0) {
        quotient + 1
    } else {
        quotient
    }
}

/// Brings a wide intermediate back to the stored width. Amounts in this
/// program are far below the limit; one past it is pinned to the limit
/// instead of wrapping.
pub(crate) fn narrow(value: i128) -> i64 {
    i64::try_from(value).unwrap_or(if value < 0 { i64::MIN } else { i64::MAX })
}

fn group_thousands(mut whole: u64) -> String {
    let mut groups = Vec::new();
    loop {
        if whole < 1000 {
            groups.push(whole.to_string());
            break;
        }
        groups.push(format!("{:03}", whole % 1000));
        whole /= 1000;
    }
    groups.reverse();
    groups.join(",")
}

fn strip_leading_zero(text: &str) -> String {
    if let Some(rest) = text.strip_prefix("-0.") {
        format!("-.{rest}")
    } else if let Some(rest) = text.strip_prefix("0.") {
        format!(".{rest}")
    } else {
        text.to_owned()
    }
}

impl Add for Money {
    type Output = Money;
    fn add(self, other: Money) -> Money {
        Money(self.0.saturating_add(other.0))
    }
}

impl AddAssign for Money {
    fn add_assign(&mut self, other: Money) {
        *self = *self + other;
    }
}

impl Sub for Money {
    type Output = Money;
    fn sub(self, other: Money) -> Money {
        Money(self.0.saturating_sub(other.0))
    }
}

impl Neg for Money {
    type Output = Money;
    fn neg(self) -> Money {
        Money(self.0.saturating_neg())
    }
}

impl std::iter::Sum for Money {
    fn sum<I: Iterator<Item = Money>>(iter: I) -> Money {
        iter.fold(Money::ZERO, Add::add)
    }
}

impl fmt::Display for Money {
    /// Two decimals with thousands commas: "1,234.50".
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.grouped())
    }
}
