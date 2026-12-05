//! What kind of price Zillow reported for a property.
//!
//! Zillow's `price` field means different things by the property's
//! `homeStatus`: the asking price for a home for sale, the last sale price
//! for a sold or off-market one, and the monthly rent for a rental. When
//! there is no `price`, homer shows the `zestimate`. [`read_price`] reads the
//! price and says which of these it is, so the report can label it and
//! `--max-price` never compares a rent with a purchase price.

use serde::{Deserialize, Serialize};

use crate::report::format_dollars;

/// What a reported price is. `--json` prints it as `price_kind`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PriceKind {
    /// The asking price of a home for sale (`FOR_SALE`, `PENDING`,
    /// `COMING_SOON`).
    ForSale,
    /// The last sale price of a sold or off-market home (`SOLD`,
    /// `RECENTLY_SOLD`, `OFF_MARKET`).
    Sold,
    /// The monthly rent of a rental (`FOR_RENT`).
    Rent,
    /// Zillow's estimate of the home's value, shown when there is no price.
    Zestimate,
    /// A `price` whose `homeStatus` is missing or one homer doesn't know.
    Unstated,
}

/// A price and what kind it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Price {
    pub amount: u64,
    pub kind: PriceKind,
    /// The year of the last sale, for a [`PriceKind::Sold`] price.
    pub sold_year: Option<i32>,
}

impl Price {
    /// The amount to compare with `--max-price`: `None` for a rent, which is
    /// a monthly amount and not a price to buy the home.
    #[must_use]
    pub fn purchase_amount(&self) -> Option<u64> {
        (self.kind != PriceKind::Rent).then_some(self.amount)
    }

    /// The price as the report shows it, such as `$750,000 (for sale)`.
    #[must_use]
    pub fn label(&self) -> String {
        let amount = format_dollars(self.amount);
        let kind = match (self.kind, self.sold_year) {
            (PriceKind::ForSale, _) => "for sale".to_string(),
            (PriceKind::Sold, Some(year)) => format!("sold {year}"),
            (PriceKind::Sold, None) => "last sold".to_string(),
            (PriceKind::Rent, _) => "rent per month".to_string(),
            (PriceKind::Zestimate, _) => "Zestimate".to_string(),
            (PriceKind::Unstated, _) => return amount,
        };
        format!("{amount} ({kind})")
    }
}

/// The kind of a `price` field for a `homeStatus` value.
fn kind_for_status(status: Option<&str>) -> PriceKind {
    match status {
        Some("FOR_SALE" | "PENDING" | "COMING_SOON") => PriceKind::ForSale,
        Some("SOLD" | "RECENTLY_SOLD" | "OFF_MARKET") => PriceKind::Sold,
        Some("FOR_RENT") => PriceKind::Rent,
        _ => PriceKind::Unstated,
    }
}

/// Milliseconds in a day.
const MS_PER_DAY: i64 = 86_400_000;

/// The year of a date sent as milliseconds since 1970 (UTC), the way Zillow
/// sends `dateSold`.
fn year_from_epoch_ms(ms: i64) -> i32 {
    // Howard Hinnant's days-to-civil algorithm, reduced to the year.
    let z = ms.div_euclid(MS_PER_DAY) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let year = yoe + era * 400 + i64::from(mp >= 10);
    i32::try_from(year).unwrap_or(i32::MAX)
}

/// The year of the last sale, from `dateSold`, when it is a whole number of
/// milliseconds.
fn sold_year(raw: &serde_json::Value) -> Option<i32> {
    raw.get("dateSold")
        .and_then(serde_json::Value::as_i64)
        .map(year_from_epoch_ms)
}

/// Read the price and its kind from a Zillow `/property` response, using
/// `whole` to read a JSON number as a non-negative whole number.
///
/// `price` comes first, with its kind from `homeStatus`; the `zestimate`
/// stands in only when there is no usable `price`.
pub fn read_price(
    raw: &serde_json::Value,
    whole: fn(&serde_json::Value) -> Option<u64>,
) -> Option<Price> {
    if let Some(amount) = raw.get("price").and_then(whole) {
        let kind = kind_for_status(raw.get("homeStatus").and_then(|v| v.as_str()));
        let sold_year = if kind == PriceKind::Sold {
            sold_year(raw)
        } else {
            None
        };
        return Some(Price {
            amount,
            kind,
            sold_year,
        });
    }
    raw.get("zestimate").and_then(whole).map(|amount| Price {
        amount,
        kind: PriceKind::Zestimate,
        sold_year: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn whole(value: &serde_json::Value) -> Option<u64> {
        value.as_u64()
    }

    fn price_for(raw: &serde_json::Value) -> Price {
        read_price(raw, whole).expect("a price")
    }

    #[test]
    fn test_price_kind_for_sale_is_labelled() {
        let price = price_for(&json!({ "price": 750_000, "homeStatus": "FOR_SALE" }));
        assert_eq!(price.kind, PriceKind::ForSale);
        assert_eq!(price.label(), "$750,000 (for sale)");
        assert_eq!(price.purchase_amount(), Some(750_000));
    }

    #[test]
    fn test_price_kind_pending_counts_as_for_sale() {
        let price = price_for(&json!({ "price": 750_000, "homeStatus": "PENDING" }));
        assert_eq!(price.kind, PriceKind::ForSale);
    }

    #[test]
    fn test_price_kind_sold_shows_year() {
        // 2019-07-17 00:00 UTC.
        let price = price_for(&json!({
            "price": 610_000,
            "homeStatus": "SOLD",
            "dateSold": 1_563_321_600_000_i64
        }));
        assert_eq!(price.kind, PriceKind::Sold);
        assert_eq!(price.sold_year, Some(2019));
        assert_eq!(price.label(), "$610,000 (sold 2019)");
        assert_eq!(price.purchase_amount(), Some(610_000));
    }

    #[test]
    fn test_price_kind_off_market_without_date_says_last_sold() {
        let price = price_for(&json!({ "price": 610_000, "homeStatus": "OFF_MARKET" }));
        assert_eq!(price.kind, PriceKind::Sold);
        assert_eq!(price.label(), "$610,000 (last sold)");
    }

    #[test]
    fn test_price_kind_rent_is_not_a_purchase_price() {
        let price = price_for(&json!({ "price": 2_500, "homeStatus": "FOR_RENT" }));
        assert_eq!(price.kind, PriceKind::Rent);
        assert_eq!(price.label(), "$2,500 (rent per month)");
        assert_eq!(price.purchase_amount(), None);
    }

    #[test]
    fn test_price_kind_zestimate_when_no_price() {
        let price = price_for(&json!({ "zestimate": 600_000, "homeStatus": "FOR_SALE" }));
        assert_eq!(price.kind, PriceKind::Zestimate);
        assert_eq!(price.label(), "$600,000 (Zestimate)");
        assert_eq!(price.purchase_amount(), Some(600_000));
    }

    #[test]
    fn test_price_kind_unstated_without_status() {
        let price = price_for(&json!({ "price": 750_000 }));
        assert_eq!(price.kind, PriceKind::Unstated);
        assert_eq!(price.label(), "$750,000");
    }

    #[test]
    fn test_price_kind_unknown_status_is_unstated() {
        let price = price_for(&json!({ "price": 750_000, "homeStatus": "OTHER" }));
        assert_eq!(price.kind, PriceKind::Unstated);
    }

    #[test]
    fn test_price_kind_none_without_price_or_zestimate() {
        assert_eq!(read_price(&json!({ "bedrooms": 3 }), whole), None);
    }

    #[test]
    fn test_price_kind_year_from_epoch_ms_edges() {
        assert_eq!(year_from_epoch_ms(0), 1970);
        assert_eq!(year_from_epoch_ms(-1), 1969);
        // 2000-12-31 23:59:59.999 and 2001-01-01 00:00 UTC.
        assert_eq!(year_from_epoch_ms(978_307_199_999), 2000);
        assert_eq!(year_from_epoch_ms(978_307_200_000), 2001);
        // 2024-02-29 UTC (leap day).
        assert_eq!(year_from_epoch_ms(1_709_164_800_000), 2024);
    }
}
