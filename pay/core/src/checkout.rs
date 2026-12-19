use serde::{Deserialize, Serialize};

use crate::{Attribution, Money};

/// One gift or a monthly sponsorship.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Cadence {
    Once,
    Monthly,
}

/// The amounts the portal accepts for one payment (`[limits]` in the
/// portal's `seats.toml`). The minimum keeps a dispute fee from costing more
/// than the gift; above the maximum the portal asks people to contact us.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Limits {
    pub min_cents: i64,
    pub max_cents: i64,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            min_cents: 500,
            max_cents: 100_000,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CheckoutError {
    #[error("the amount {} is under the minimum {}", .0.display(), .1.display())]
    TooSmall(Money, Money),
    #[error("the amount {} is over the maximum {}", .0.display(), .1.display())]
    TooLarge(Money, Money),
    #[error("the {0} URL must be https")]
    InsecureUrl(&'static str),
}

/// A validated request for a hosted checkout. Build it with
/// [`CheckoutRequest::new`], so a seat never sees an amount outside the
/// limits or a return URL that isn't https.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckoutRequest {
    attribution: Attribution,
    amount: Money,
    cadence: Cadence,
    /// What the person sees on the checkout page, such as "Sponsor Bear Down".
    label: String,
    success_url: String,
    cancel_url: String,
}

impl CheckoutRequest {
    /// # Errors
    /// When the amount is outside `limits` or a URL is not https.
    #[allow(clippy::too_many_arguments)] // Every input of one checkout, each checked here.
    pub fn new(
        attribution: Attribution,
        amount: Money,
        cadence: Cadence,
        label: &str,
        urls: (&str, &str),
        limits: Limits,
    ) -> Result<Self, CheckoutError> {
        let (success_url, cancel_url) = urls;
        let bound = |cents| Money { cents, ..amount };
        if amount.cents < limits.min_cents {
            return Err(CheckoutError::TooSmall(amount, bound(limits.min_cents)));
        }
        if amount.cents > limits.max_cents {
            return Err(CheckoutError::TooLarge(amount, bound(limits.max_cents)));
        }
        if !success_url.starts_with("https://") {
            return Err(CheckoutError::InsecureUrl("success"));
        }
        if !cancel_url.starts_with("https://") {
            return Err(CheckoutError::InsecureUrl("cancel"));
        }
        Ok(Self {
            attribution,
            amount,
            cadence,
            label: label.to_owned(),
            success_url: success_url.to_owned(),
            cancel_url: cancel_url.to_owned(),
        })
    }

    #[must_use]
    pub fn attribution(&self) -> &Attribution {
        &self.attribution
    }
    #[must_use]
    pub fn amount(&self) -> Money {
        self.amount
    }
    #[must_use]
    pub fn cadence(&self) -> Cadence {
        self.cadence
    }
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }
    #[must_use]
    pub fn success_url(&self) -> &str {
        &self.success_url
    }
    #[must_use]
    pub fn cancel_url(&self) -> &str {
        &self.cancel_url
    }
}

/// Where to send the person: the vendor's hosted checkout page.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckoutRedirect {
    /// The vendor's id for the checkout, kept for support only.
    pub id: String,
    pub url: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AppId, AppIdError, Placement};

    fn attribution() -> Result<Attribution, AppIdError> {
        Ok(Attribution {
            app: AppId::new("cookbook")?,
            placement: Placement::Footer,
        })
    }

    const URLS: (&str, &str) = ("https://s.example/ok", "https://s.example/no");

    #[test]
    fn accepts_amounts_inside_the_limits() -> Result<(), Box<dyn std::error::Error>> {
        let r = CheckoutRequest::new(
            attribution()?,
            Money::usd(500),
            Cadence::Monthly,
            "Sponsor Cookbook",
            URLS,
            Limits::default(),
        )?;
        assert_eq!(r.amount(), Money::usd(500));
        assert_eq!(r.cadence(), Cadence::Monthly);
        Ok(())
    }

    #[test]
    fn refuses_amounts_outside_the_limits() -> Result<(), AppIdError> {
        let new = |cents| {
            CheckoutRequest::new(
                attribution()?,
                Money::usd(cents),
                Cadence::Once,
                "x",
                URLS,
                Limits::default(),
            )
            .map_err(|e| e.to_string())
            .map(|_| ())
            .err()
            .ok_or(AppIdError::Empty)
        };
        assert_eq!(new(499)?, "the amount $4.99 is under the minimum $5.00");
        assert_eq!(
            new(100_001)?,
            "the amount $1000.01 is over the maximum $1000.00"
        );
        Ok(())
    }

    #[test]
    fn refuses_plain_http() -> Result<(), AppIdError> {
        let r = CheckoutRequest::new(
            attribution()?,
            Money::usd(1000),
            Cadence::Once,
            "x",
            ("http://s.example/ok", URLS.1),
            Limits::default(),
        );
        assert_eq!(r, Err(CheckoutError::InsecureUrl("success")));
        Ok(())
    }
}
