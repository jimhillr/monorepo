//! Today's Products strip (standards decision 0055 item 8): which products
//! have something waiting for their admin, how many of what, and where to
//! open it. pane's Worker asks each product's API Worker over Workers RPC
//! and keeps only what [`Attention`] holds, numbers and a date. What people
//! wrote stays in the product, and nothing is answered in pane.

use access_admin_area::{Attention, Day};
use serde::{Deserialize, Serialize};

/// `GET` answers a [`Row`] for every product in [`PRODUCTS`]. Part of the
/// read-only API: it holds no personal data.
pub const PRODUCTS_URL: &str = "/api/v1/products";

/// A product whose admin pane sends people to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Product {
    pub name: &'static str,
    /// Its top-level project folder, which pane's filter bar goes by.
    pub project: &'static str,
    /// The service binding to its API Worker in
    /// `pane/cloudflare/wrangler.toml`.
    pub binding: &'static str,
    /// Its Admin inbox.
    pub admin_url: &'static str,
}

/// Every product with an Admin inbox.
pub const PRODUCTS: [Product; 1] = [Product {
    name: "Blue Eel",
    project: "sparkhill",
    binding: "PRODUCT_BLUE_EEL",
    admin_url: "https://blue-eel.jimhillr.com/admin",
}];

/// One product, as [`PRODUCTS_URL`] answers it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Row {
    pub name: String,
    pub admin_url: String,
    /// What waits, such as `2 privacy requests`; empty when nothing does.
    pub needs: Vec<String>,
    /// `YYYY-MM-DD`, UTC: when the oldest is due.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub oldest_due: Option<String>,
    /// Whether that day has passed.
    pub late: bool,
    /// Whether it answered. When it didn't, `needs` is empty but something
    /// may still wait.
    pub answered: bool,
}

impl Row {
    /// Whether the strip lists it: something waits, or nobody knows.
    #[must_use]
    pub fn listed(&self) -> bool {
        !self.answered || !self.needs.is_empty()
    }
}

/// `product`'s row from the JSON it answered, on the day `today`
/// (`YYYY-MM-DD`). No answer, or one holding anything but counts and dates,
/// is a product that couldn't be asked, and none of it is passed on.
#[must_use]
pub fn row(product: &Product, answer: Option<&str>, today: &str) -> Row {
    let counts = answer.and_then(|text| serde_json::from_str::<Attention>(text).ok());
    let answered = counts.is_some();
    let counts = counts.unwrap_or_default();
    Row {
        name: product.name.to_owned(),
        admin_url: product.admin_url.to_owned(),
        needs: counts.needs(),
        oldest_due: counts.oldest_due().map(Day::to_string),
        late: Day::parse(today).is_some_and(|today| counts.late(&today)),
        answered,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EEL: Product = PRODUCTS[0];

    #[test]
    fn a_row_says_how_many_of_what_and_when() {
        let answer = r#"{"privacy":{"open":2,"oldest_due":"2027-01-05"},"support":{"open":1},"access":{"open":0}}"#;
        let on_time = row(&EEL, Some(answer), "2027-01-05");
        assert_eq!(on_time.needs, ["2 privacy requests", "1 support request"]);
        assert_eq!(on_time.oldest_due.as_deref(), Some("2027-01-05"));
        assert!(on_time.listed() && !on_time.late);
        assert!(row(&EEL, Some(answer), "2027-01-06").late);
    }

    #[test]
    fn a_product_with_nothing_waiting_isnt_listed() {
        let quiet = row(&EEL, Some(r#"{"access":{"open":0}}"#), "2027-01-05");
        assert!(quiet.answered && !quiet.listed());
    }

    #[test]
    fn anything_but_counts_and_dates_is_dropped_whole() {
        for answer in [
            r#"{"support":{"open":1,"from":"Pat"}}"#,
            r#"{"support":{"open":1},"latest":"please help"}"#,
            r#"{"privacy":{"open":1,"oldest_due":"pat@example.com"}}"#,
            "not json",
        ] {
            let refused = row(&EEL, Some(answer), "2027-01-05");
            assert!(!refused.answered && refused.listed(), "{answer}");
            let sent = serde_json::to_string(&refused).unwrap();
            assert!(!sent.to_lowercase().contains("pat"), "{sent}");
            assert!(!sent.contains("help"), "{sent}");
        }
        assert!(!row(&EEL, None, "2027-01-05").answered);
    }
}
