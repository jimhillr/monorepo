//! What a fan can buy: `data/watch/services.toml`.

use serde::Deserialize;

use super::outlet::Outlet;
use crate::games::Date;

/// How an offer bills.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Period {
    /// Thirty days from sign-up; cancel any time before it renews.
    Month,
    /// The rest of the season, paid once (or in installments that can't be
    /// cancelled).
    Season,
}

/// One thing a fan can buy, or already has.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Offer {
    /// A short stable id, for example `prime-video`.
    pub id: String,
    /// The name fans know it by.
    pub name: String,
    /// The outlets it carries. An over-the-air channel here means the fan's
    /// own local station: its national games everywhere, and its regional
    /// games only in market.
    pub carries: Vec<Outlet>,
    /// Sunday Ticket: carries the regional CBS and FOX games out of market.
    #[serde(default)]
    pub out_of_market_sundays: bool,
    /// Only for a fan who said they have an antenna.
    #[serde(default)]
    pub needs_antenna: bool,
    /// Price in US cents, before tax, with ads where there is a choice.
    pub price_cents: u32,
    /// How it bills.
    pub period: Period,
    /// Where the price was found.
    pub source: String,
    /// Whether `source` is the vendor's own page.
    pub vendor_page: bool,
    /// When the price was last checked, `YYYY-MM-DD`.
    pub checked: String,
    /// Anything a fan should know, shown with the price.
    #[serde(default)]
    pub note: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    offer: Vec<Offer>,
}

impl Offer {
    /// The date the price was last checked.
    ///
    /// # Errors
    ///
    /// When `checked` is not a `YYYY-MM-DD` date.
    pub fn checked_on(&self) -> Result<Date, String> {
        self.checked
            .parse()
            .map_err(|error| format!("{}: checked: {error}", self.id))
    }
}

/// Parses and checks the offers file: unique ids, something carried, a
/// dated source.
///
/// # Errors
///
/// The first problem found, as a message naming the offer.
pub fn parse_offers(text: &str) -> Result<Vec<Offer>, String> {
    let file: File = toml::from_str(text).map_err(|error| error.to_string())?;
    let mut seen = std::collections::HashSet::new();
    for offer in &file.offer {
        if !seen.insert(offer.id.as_str()) {
            return Err(format!("{}: listed twice", offer.id));
        }
        if offer.carries.is_empty() && !offer.out_of_market_sundays {
            return Err(format!("{}: carries nothing", offer.id));
        }
        if offer.source.trim().is_empty() {
            return Err(format!("{}: no source", offer.id));
        }
        offer.checked_on()?;
    }
    Ok(file.offer)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"
[[offer]]
id = "prime-video"
name = "Prime Video"
carries = ["PRIME"]
price_cents = 899
period = "month"
source = "https://example.com/prime"
vendor_page = true
checked = "2026-12-05"

[[offer]]
id = "sunday-ticket"
name = "NFL Sunday Ticket"
carries = []
out_of_market_sundays = true
price_cents = 10800
period = "season"
source = "https://example.com/st"
vendor_page = true
checked = "2026-12-05"
"#;

    #[test]
    fn parses_offers() -> Result<(), String> {
        let offers = parse_offers(SAMPLE)?;
        assert_eq!(offers.len(), 2);
        assert_eq!(offers[0].carries, vec![Outlet::Prime]);
        assert_eq!(offers[1].period, Period::Season);
        assert!(offers[1].out_of_market_sundays);
        Ok(())
    }

    #[test]
    fn rejects_bad_offers() {
        let bad = [
            SAMPLE.replace("\"sunday-ticket\"", "\"prime-video\""),
            SAMPLE.replace("out_of_market_sundays = true\n", ""),
            SAMPLE.replace("period = \"month\"", "period = \"week\""),
            SAMPLE.replace("checked = \"2026-12-05\"\n\n", "checked = \"soon\"\n\n"),
            SAMPLE.replace("https://example.com/prime", ""),
        ];
        for text in bad {
            assert!(parse_offers(&text).is_err(), "{text}");
        }
    }
}
