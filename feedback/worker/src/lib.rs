//! The `/api/feedback` route a product mounts in its own Worker
//! ([plan](../../../standards/docs/plans/2026-11-user-feedback.md#where-requests-go-the-products-own-origin)).
//!
//! - [`check`] decides what to do with a request, with no Workers types,
//!   so it is tested natively: only a same-origin `POST` of JSON under
//!   4 KB that `feedback_model` accepts for this product is kept;
//!   synthetic traffic is answered but never kept.
//! - [`FEEDBACK`] is the table, in the product's own D1 database, and
//!   [`insert`] the row a kept request becomes. No IP address, cookie or
//!   id of the person is stored (FDBK-003).
//! - With the `worker` feature, `handle_feedback` runs it in a Worker: the
//!   product's own rate-limit binding, then one write through
//!   `product_db`, inside the product's daily budget.

use feedback_model::{MAX_FEEDBACK_BODY, UserFeedback};
use product_db::{Column, Index, Insert, Kind, Table};

#[cfg(all(feature = "worker", target_arch = "wasm32"))]
mod glue;

#[cfg(all(feature = "worker", target_arch = "wasm32"))]
pub use glue::handle_feedback;

/// Where a product mounts the route.
pub const PATH: &str = "/api/feedback";

/// The user agent token every eval, smoke and UAT run sends (as in
/// telemetry).
pub const SYNTHETIC_AGENT: &str = "jimhillr-evals";

/// What a product tells the route about itself.
#[derive(Debug, Clone, Copy)]
pub struct Config {
    /// The product's own name; feedback naming another product is
    /// refused (FDBK-011).
    pub product: &'static str,
    /// The product's topics.
    pub topics: &'static [&'static str],
    /// The name of the product's own rate-limit binding in its
    /// `wrangler.toml`.
    pub limiter: &'static str,
}

/// Feedback people sent, in the product's own database.
pub static FEEDBACK: Table = Table {
    name: "feedback",
    columns: &[
        Column::new("id", Kind::Text),
        Column::new("build", Kind::Text),
        Column::new("page", Kind::Text),
        Column::new("topic", Kind::Text),
        Column::optional("rating", Kind::Integer),
        Column::optional("note", Kind::Text),
        Column::new("created_at", Kind::Integer),
    ],
    key: &["id"],
    indexes: &[Index {
        name: "feedback_by_time",
        columns: &["created_at"],
    }],
};

/// The SQL a product commits as a D1 migration for [`FEEDBACK`].
///
/// # Errors
/// Never for this table; the type is `product_db`'s.
pub fn migration() -> Result<String, product_db::Error> {
    product_db::migration(&[&FEEDBACK])
}

/// What to do with a request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// Answer with this status and short text, and keep nothing.
    Refuse { status: u16, message: String },
    /// Valid synthetic traffic: answer 202 and keep nothing.
    Drop,
    /// Rate-limit, then keep it.
    Keep(UserFeedback),
}

impl Outcome {
    fn refuse(status: u16, message: &str) -> Self {
        Outcome::Refuse {
            status,
            message: message.to_owned(),
        }
    }
}

/// Decides what to do with a request to [`PATH`]. `header` looks a request
/// header up by its lowercase name, and `origin` is the request URL's own
/// origin, such as `https://blue-eel.jimhillr.com`.
#[must_use]
pub fn check(
    config: &Config,
    method: &str,
    origin: &str,
    header: impl Fn(&str) -> Option<String>,
    body: &[u8],
) -> Outcome {
    if method != "POST" {
        return Outcome::refuse(405, "use POST");
    }
    // Only the product's own pages send feedback (FDBK-004). Browsers send
    // Origin on every POST and Sec-Fetch-Site where they support it.
    let cross_site = header("sec-fetch-site").is_some_and(|site| site.trim() != "same-origin");
    let other_origin = header("origin").is_some_and(|o| o.trim() != origin);
    if cross_site || other_origin {
        return Outcome::refuse(403, "send feedback from this site");
    }
    let json = header("content-type").is_some_and(|t| {
        t.trim()
            .to_ascii_lowercase()
            .starts_with("application/json")
    });
    if !json {
        return Outcome::refuse(415, "send JSON");
    }
    if body.len() > MAX_FEEDBACK_BODY {
        return Outcome::refuse(413, "the feedback is too long");
    }
    let Ok(body) = std::str::from_utf8(body) else {
        return Outcome::refuse(400, "the feedback isn't text");
    };
    let feedback = match UserFeedback::parse(body, config.topics) {
        Ok(feedback) => feedback,
        Err(error) => return Outcome::refuse(400, &error.to_string()),
    };
    if feedback.product != config.product {
        return Outcome::refuse(400, "the feedback is for another product");
    }
    if is_synthetic(&header) {
        return Outcome::Drop;
    }
    Outcome::Keep(feedback)
}

/// Whether a request is synthetic traffic: the `x-jimhillr-synthetic: 1`
/// header or the `jimhillr-evals` user agent (as in telemetry).
pub fn is_synthetic(header: impl Fn(&str) -> Option<String>) -> bool {
    header("x-jimhillr-synthetic").is_some_and(|value| value.trim() == "1")
        || header("user-agent")
            .is_some_and(|agent| agent.to_ascii_lowercase().contains(SYNTHETIC_AGENT))
}

/// The row kept for `feedback`, with the random row `id` and the time it
/// arrived. The product is the database's own, so it isn't a column.
#[must_use]
pub fn insert(feedback: &UserFeedback, id: &str, now_ms: i64) -> Insert {
    let mut row = Insert::row(&FEEDBACK)
        .value("id", id)
        .value("build", feedback.build.as_str())
        .value("page", feedback.page.as_str())
        .value("topic", feedback.topic.as_str())
        .value("created_at", now_ms);
    if let Some(rating) = feedback.rating {
        row = row.value("rating", i64::from(rating));
    }
    if let Some(note) = &feedback.note {
        row = row.value("note", note.as_str());
    }
    row
}

/// The status and words for a write `product_db` refused.
#[must_use]
pub fn write_failed(error: &product_db::Error) -> (u16, &'static str) {
    match error {
        product_db::Error::OverBudget { .. } => (503, "no more feedback today, try tomorrow"),
        _ => (500, "the feedback couldn't be kept"),
    }
}

/// A row id from 16 random bytes, as 32 lowercase hex characters.
#[must_use]
pub fn row_id(bytes: &[u8; 16]) -> String {
    use std::fmt::Write as _;
    bytes.iter().fold(String::with_capacity(32), |mut id, b| {
        let _ = write!(id, "{b:02x}");
        id
    })
}

#[cfg(test)]
mod tests;
