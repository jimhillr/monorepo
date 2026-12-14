//! Deals a fan can count on: `data/watch/deals.toml` (BEAR-013, the
//! "Later: deals" step of `docs/plans/2026-12-cheapest-way-to-watch.md`).
//!
//! The solver counts list prices only. A deal is shown beside the plan when
//! the plan buys every offer it names, never folded into the total: it
//! depends on who the fan is (new subscriber, already a member somewhere)
//! and the page can't know that. Each deal has a source, a checked date and,
//! when the vendor names one, an end date; it is left out from that day on.

use serde::Deserialize;

use super::calendar::day_number;
use super::offers::Offer;
use crate::games::Date;

/// One deal.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Deal {
    /// A short stable id, for example `espn-fox-one-bundle`.
    pub id: String,
    /// The offer ids in `services.toml` it lowers the price of. It is shown
    /// only when a plan buys all of them.
    pub offers: Vec<String>,
    /// What the fan reads, in one sentence with the price and who gets it.
    pub text: String,
    /// Where the deal was found.
    pub source: String,
    /// Whether `source` is the vendor's own page.
    pub vendor_page: bool,
    /// When the deal was last checked, `YYYY-MM-DD`.
    pub checked: String,
    /// The last day it can be taken, `YYYY-MM-DD`, when the vendor names
    /// one. Missing for a standing price with no announced end.
    #[serde(default)]
    pub ends: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    #[serde(default)]
    deal: Vec<Deal>,
}

impl Deal {
    /// The date the deal was last checked.
    ///
    /// # Errors
    ///
    /// When `checked` is not a `YYYY-MM-DD` date.
    pub fn checked_on(&self) -> Result<Date, String> {
        self.checked
            .parse()
            .map_err(|error| format!("{}: checked: {error}", self.id))
    }

    /// The last day it can be taken, if the vendor names one.
    ///
    /// # Errors
    ///
    /// When `ends` is not a `YYYY-MM-DD` date.
    pub fn ends_on(&self) -> Result<Option<Date>, String> {
        self.ends
            .as_deref()
            .map(|ends| {
                ends.parse()
                    .map_err(|error| format!("{}: ends: {error}", self.id))
            })
            .transpose()
    }

    /// Whether a fan can still take it on `today`.
    #[must_use]
    pub fn open_on(&self, today: Date) -> bool {
        self.ends_on()
            .ok()
            .flatten()
            .is_none_or(|ends| today <= ends)
    }
}

/// A deal overdue for a check, or past its end and still in the file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StaleDeal {
    /// The deal's id in the deals file.
    pub id: String,
    /// When it was last checked.
    pub checked: Date,
    /// How many days ago that was.
    pub age_days: i64,
    /// Whether its last day has passed, so it should leave the file.
    pub ended: bool,
}

/// The deals checked over `max_age_days` ago or already over on `today`,
/// oldest first. The page already leaves out a deal that is over; this is
/// for the freshness evals, so nobody keeps a dead deal in the file or
/// trusts an old one.
///
/// # Errors
///
/// When a deal's `checked` or `ends` is not a date.
pub fn stale_deals(
    deals: &[Deal],
    today: Date,
    max_age_days: i64,
) -> Result<Vec<StaleDeal>, String> {
    let mut stale = Vec::new();
    for deal in deals {
        let checked = deal.checked_on()?;
        let age_days = day_number(today) - day_number(checked);
        let ended = deal.ends_on()?.is_some_and(|ends| today > ends);
        if ended || age_days > max_age_days {
            stale.push(StaleDeal {
                id: deal.id.clone(),
                checked,
                age_days,
                ended,
            });
        }
    }
    stale.sort_by(|a, b| (b.age_days, &a.id).cmp(&(a.age_days, &b.id)));
    Ok(stale)
}

/// Parses and checks the deals file against `offers`: unique ids, known
/// offers, text, a dated source and a valid end date.
///
/// # Errors
///
/// The first problem found, as a message naming the deal.
pub fn parse_deals(text: &str, offers: &[Offer]) -> Result<Vec<Deal>, String> {
    let file: File = toml::from_str(text).map_err(|error| error.to_string())?;
    let mut seen = std::collections::HashSet::new();
    for deal in &file.deal {
        if !seen.insert(deal.id.as_str()) {
            return Err(format!("{}: listed twice", deal.id));
        }
        if deal.offers.is_empty() {
            return Err(format!("{}: names no offer", deal.id));
        }
        if let Some(unknown) = deal
            .offers
            .iter()
            .find(|id| !offers.iter().any(|offer| &offer.id == *id))
        {
            return Err(format!("{}: no offer {unknown}", deal.id));
        }
        if deal.text.trim().is_empty() {
            return Err(format!("{}: no text", deal.id));
        }
        if deal.source.trim().is_empty() {
            return Err(format!("{}: no source", deal.id));
        }
        deal.checked_on()?;
        deal.ends_on()?;
    }
    Ok(file.deal)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::watch::parse_offers;

    const OFFERS: &str = r#"
[[offer]]
id = "fox-one"
name = "FOX One"
carries = ["FOX"]
price_cents = 1999
period = "month"
source = "https://example.com/fox"
vendor_page = true
checked = "2026-12-05"

[[offer]]
id = "espn-unlimited"
name = "ESPN Unlimited"
carries = ["ESPN"]
price_cents = 3199
period = "month"
source = "https://example.com/espn"
vendor_page = true
checked = "2026-12-05"
"#;

    const SAMPLE: &str = r#"
[[deal]]
id = "bundle"
offers = ["fox-one", "espn-unlimited"]
text = "Both together are $39.99 a month."
source = "https://example.com/bundle"
vendor_page = true
checked = "2026-12-14"

[[deal]]
id = "holiday"
offers = ["fox-one"]
text = "FOX One is $9.99 for a month."
source = "https://example.com/holiday"
vendor_page = false
checked = "2026-12-14"
ends = "2026-12-31"
"#;

    fn date(text: &str) -> Date {
        text.parse().unwrap_or_else(|_| unreachable!("{text}"))
    }

    #[test]
    fn parses_deals() -> Result<(), String> {
        let offers = parse_offers(OFFERS)?;
        let deals = parse_deals(SAMPLE, &offers)?;
        assert_eq!(deals.len(), 2);
        assert_eq!(deals[0].offers, ["fox-one", "espn-unlimited"]);
        assert_eq!(deals[0].ends, None);
        assert_eq!(deals[1].ends_on()?, Some(date("2026-12-31")));
        Ok(())
    }

    #[test]
    fn rejects_bad_deals() -> Result<(), String> {
        let offers = parse_offers(OFFERS)?;
        let bad = [
            SAMPLE.replace("\"holiday\"", "\"bundle\""),
            SAMPLE.replace("[\"fox-one\"]", "[]"),
            SAMPLE.replace("[\"fox-one\"]", "[\"peacock\"]"),
            SAMPLE.replace("FOX One is $9.99 for a month.", " "),
            SAMPLE.replace("https://example.com/holiday", ""),
            SAMPLE.replace(
                "checked = \"2026-12-14\"\nends",
                "checked = \"today\"\nends",
            ),
            SAMPLE.replace("ends = \"2026-12-31\"", "ends = \"New Year\""),
            SAMPLE.replace(
                "vendor_page = false\n",
                "vendor_page = false\nlink = \"x\"\n",
            ),
        ];
        for text in bad {
            assert!(parse_deals(&text, &offers).is_err(), "{text}");
        }
        Ok(())
    }

    #[test]
    fn a_deal_closes_after_its_last_day() -> Result<(), String> {
        let offers = parse_offers(OFFERS)?;
        let deals = parse_deals(SAMPLE, &offers)?;
        assert!(deals[1].open_on(date("2026-12-31")));
        assert!(!deals[1].open_on(date("2027-01-01")));
        assert!(deals[0].open_on(date("2027-09-01")));
        Ok(())
    }

    #[test]
    fn freshness_flags_old_and_ended_deals() -> Result<(), String> {
        let offers = parse_offers(OFFERS)?;
        let deals = parse_deals(SAMPLE, &offers)?;
        assert_eq!(stale_deals(&deals, date("2026-12-31"), 45)?, []);
        // Over: flagged at once, though checked a day ago.
        let over = stale_deals(&deals, date("2027-01-01"), 45)?;
        assert_eq!(over.len(), 1);
        assert_eq!((over[0].id.as_str(), over[0].ended), ("holiday", true));
        // 46 days old: both flagged; 45 days is still fine.
        assert_eq!(stale_deals(&deals[..1], date("2027-01-28"), 45)?, []);
        let old = stale_deals(&deals, date("2027-01-29"), 45)?;
        assert_eq!(
            old.iter()
                .map(|d| (d.id.as_str(), d.age_days, d.ended))
                .collect::<Vec<_>>(),
            [("bundle", 46, false), ("holiday", 46, true)]
        );
        Ok(())
    }
}
