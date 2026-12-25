//! Offering a lower price from a past campaign.
//!
//! A customer ordering late expects the sale price. With Options set to
//! look back one to three campaigns, the old program checked each of
//! them for the product at a lower price and asked whether to use it.
//!
//! Ported from `Find_Lower_Prices` and its callers in
//! `Grd_Orders_BeforeColUpdate` (`Av4_Order.frm`).

use rusqlite::{Connection, OptionalExtension, params};

use super::lookup::LineMarks;
use super::{COLUMNS, FROM_STOCK, from_row};
use crate::campaign::Campaign;
use crate::db::Result;
use crate::money::Money;
use crate::order::Item;

/// The most campaigns the old program looked back over.
pub const MOST_PAST_CAMPAIGNS: usize = 3;

/// A lower price for the product in a past campaign.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offer {
    /// The past campaign.
    pub campaign: Campaign,
    /// Its price, lower than the line's and above zero.
    pub price: Money,
    /// The product's page in that campaign's brochure.
    pub page: String,
    /// The product's name in that campaign.
    pub description: String,
    /// Its shade, color or fragrance in that campaign.
    pub shade: String,
    /// Its size in that campaign.
    pub size: String,
}

/// The campaigns looked back over, nearest first. `look_back` is the
/// Options setting (0 turns the search off, more than 3 counts as 3).
/// Before campaign 1 comes the last campaign of the year before, whose
/// number is set in Options.
#[must_use]
pub fn past_campaigns(current: Campaign, last_of_year: u16, look_back: usize) -> Vec<Campaign> {
    let mut past = Vec::new();
    let mut at = current;
    for _ in 0..look_back.min(MOST_PAST_CAMPAIGNS) {
        at = if at.number > 1 {
            Campaign {
                number: at.number - 1,
                ..at
            }
        } else if at.year == current.year {
            Campaign {
                year: at.year.saturating_sub(1),
                number: last_of_year,
            }
        } else {
            // The year before ran out of campaigns too.
            Campaign { number: 0, ..at }
        };
        past.push(at);
    }
    past
}

/// The lower prices to offer for a line, in the order they are asked
/// about. Each past campaign is compared with the line's price as it
/// was before any offer was taken.
///
/// # Errors
///
/// Fails when the database cannot be read.
pub fn offers(
    db: &Connection,
    catalog_number: &str,
    price: Money,
    past: &[Campaign],
) -> Result<Vec<Offer>> {
    let mut found = Vec::new();
    for campaign in past {
        let product = db
            .query_row(
                &format!(
                    "SELECT {COLUMNS} FROM products
                     WHERE catalog_number = ?1 COLLATE NOCASE AND last_price < ?2 AND last_price > 0
                       AND campaign_year = ?3 AND campaign_number = ?4"
                ),
                params![catalog_number, price.raw(), campaign.year, campaign.number],
                from_row,
            )
            .optional()?;
        if let Some(product) = product {
            found.push(Offer {
                campaign: *campaign,
                price: product.last_price,
                page: product.page,
                description: product.description,
                shade: product.shade,
                size: product.size,
            });
        }
    }
    Ok(found)
}

/// The question asked about one offer, answered Yes or No. `price` is
/// the line's price before any offer was taken.
#[must_use]
pub fn question(offer: &Offer, current: Campaign, item: &Item, price: Money) -> String {
    format!(
        "Campaign: {}\nPrice: {}\nProduct: {number}\nPage: {}\nDesc: {}\nShade: {}\nSize: {}\n\n\
         Has A Lower Price Than:\n\n\
         Campaign: {}\nPrice: {}\nProduct: {number}\nPage: {}\nDesc: {}\nShade: {}\nSize: {}\n\n\
         Do you wish to use the lower price?\n",
        offer.campaign.number,
        offer.price.dollars(),
        offer.page,
        offer.description.trim_matches(' '),
        offer.shade.trim_matches(' '),
        offer.size.trim_matches(' '),
        current.number,
        price.dollars(),
        item.page.trim_matches(' '),
        item.product.trim_matches(' '),
        item.shade.trim_matches(' '),
        item.size.trim_matches(' '),
        number = item.catalog_number,
    )
}

/// Asks about each offer in turn and returns the one to use: the last
/// one the user said Yes to. A Yes does not stop the later questions.
pub fn choose(offers: &[Offer], mut ask: impl FnMut(&Offer) -> bool) -> Option<&Offer> {
    let mut chosen = None;
    for offer in offers {
        if ask(offer) {
            chosen = Some(offer);
        }
    }
    chosen
}

/// Puts a chosen offer on the line: its price, a page reading
/// "C#nn-ppp" for the past campaign and its page there, and the past
/// campaign as the line's "from campaign" unless the item came out of
/// stock.
pub fn take(item: &mut Item, marks: &mut LineMarks, offer: &Offer) {
    item.page = page_label(offer.campaign.number, &offer.page);
    item.unit_price = offer.price;
    marks.entered_used_lower_price = true;
    if item.from_campaign != FROM_STOCK {
        item.from_campaign = i64::from(offer.campaign.number);
    }
}

/// "C#05-012" for page 12 of campaign 5: the campaign as two digits and
/// the last three characters of the page, with zeros in front.
#[must_use]
pub fn page_label(campaign_number: u16, page: &str) -> String {
    format!(
        "C#{}-{}",
        last_chars(&format!("00{campaign_number}"), 2),
        last_chars(&format!("000{}", page.trim_matches(' ')), 3)
    )
}

/// The brochure page inside a "C#nn-ppp" label; any other page comes
/// back as it is.
#[must_use]
pub fn page_number(page: &str) -> &str {
    if !page.starts_with("C#") {
        return page;
    }
    page.split_once('-').map_or(page, |(_, number)| number)
}

fn last_chars(text: &str, count: usize) -> String {
    let skip = text.chars().count().saturating_sub(count);
    text.chars().skip(skip).collect()
}
