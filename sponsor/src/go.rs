//! `POST /go`: the sponsorship form, checked and turned into a
//! [`CheckoutRequest`]. Plain Rust, so `cargo test` covers every rule.

use pay_core::{Attribution, Cadence, CheckoutError, CheckoutRequest, Limits, Money, Placement};

use crate::catalog::{App, Catalog};

/// The amounts the form offers, in cents. The first is not the default:
/// [`DEFAULT_CENTS`] is.
pub const PRESETS: [i64; 4] = [500, 1000, 2500, 5000];
/// The amount picked when the page opens.
pub const DEFAULT_CENTS: i64 = 1000;
/// The longest form body we read.
pub const MAX_BODY: usize = 2048;

/// What went wrong with a form, in words a person can act on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GoError {
    /// No such app: answer 404.
    UnknownApp,
    /// The amount or cadence is missing or wrong: show the page again.
    Form(Box<FormError>),
}

/// A form to show again, with the reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormError {
    pub app: App,
    pub placement: Placement,
    pub why: String,
}

/// A checked form: which app, which link, how much and how often.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Go {
    pub app: App,
    pub placement: Placement,
    pub amount: Money,
    pub cadence: Cadence,
}

/// Reads `12`, `12.5` or `12.50` dollars as cents. No signs, no
/// separators, at most two decimals, at most $1,000,000.
#[must_use]
pub fn dollars_to_cents(text: &str) -> Option<i64> {
    let text = text.trim().trim_start_matches('$');
    let (whole, frac) = text.split_once('.').unwrap_or((text, ""));
    if whole.is_empty() || whole.len() > 7 || frac.len() > 2 {
        return None;
    }
    if !whole
        .bytes()
        .chain(frac.bytes())
        .all(|b| b.is_ascii_digit())
    {
        return None;
    }
    let whole: i64 = whole.parse().ok()?;
    let frac: i64 = match frac.len() {
        0 => 0,
        1 => frac.parse::<i64>().ok()? * 10,
        _ => frac.parse().ok()?,
    };
    Some(whole * 100 + frac)
}

/// Checks the form body of `POST /go`.
///
/// # Errors
/// [`GoError::UnknownApp`] for an app not in the catalog, otherwise
/// [`GoError::Form`] with the reason to show on the page.
pub fn parse(body: &str, catalog: &Catalog, limits: Limits) -> Result<Go, GoError> {
    let mut app = None;
    let mut from = None;
    let mut amount = None;
    let mut other = None;
    let mut cadence = None;
    for (key, value) in form_urlencoded::parse(body.as_bytes()) {
        match key.as_ref() {
            "app" => app = Some(value.into_owned()),
            "from" => from = Some(value.into_owned()),
            "amount" => amount = Some(value.into_owned()),
            "other" => other = Some(value.into_owned()),
            "cadence" => cadence = Some(value.into_owned()),
            _ => {}
        }
    }
    let app = app
        .and_then(|id| catalog.find(&id).cloned())
        .ok_or(GoError::UnknownApp)?;
    let placement = Placement::from_tag(from.as_deref());
    let fail = |why: &str| {
        GoError::Form(Box::new(FormError {
            app: app.clone(),
            placement,
            why: why.to_owned(),
        }))
    };

    let cents = match amount.as_deref() {
        Some("other") => dollars_to_cents(other.as_deref().unwrap_or_default())
            .ok_or_else(|| fail("Enter an amount in dollars, like 15 or 15.50."))?,
        Some(preset) => preset
            .parse::<i64>()
            .ok()
            .filter(|c| PRESETS.contains(c))
            .ok_or_else(|| fail("Pick an amount."))?,
        None => return Err(fail("Pick an amount.")),
    };
    if cents < limits.min_cents {
        return Err(fail(&format!(
            "The smallest sponsorship is {}.",
            Money::usd(limits.min_cents).display()
        )));
    }
    if cents > limits.max_cents {
        return Err(fail(&format!(
            "For more than {}, please get in touch instead.",
            Money::usd(limits.max_cents).display()
        )));
    }
    let cadence = match cadence.as_deref() {
        Some("once") => Cadence::Once,
        Some("monthly") => Cadence::Monthly,
        _ => return Err(fail("Pick one time or monthly.")),
    };
    Ok(Go {
        app,
        placement,
        amount: Money::usd(cents),
        cadence,
    })
}

impl Go {
    /// The checkout request for the seat, returning people to `origin`.
    ///
    /// # Errors
    /// When `origin` isn't https or the amount is outside `limits` (both
    /// already checked by [`parse`] and the deploy's vars).
    pub fn checkout(&self, origin: &str, limits: Limits) -> Result<CheckoutRequest, CheckoutError> {
        let origin = origin.trim_end_matches('/');
        let id = self.app.id.as_str();
        let thanks = format!("{origin}/{id}/thanks");
        let back = format!("{origin}/{id}?from={}", self.placement.tag());
        CheckoutRequest::new(
            Attribution {
                app: self.app.id.clone(),
                placement: self.placement,
            },
            self.amount,
            self.cadence,
            &format!("Sponsor our free apps (picked: {})", self.app.name),
            (&thanks, &back),
            limits,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn catalog() -> Result<Catalog, String> {
        Catalog::committed()
    }

    #[test]
    fn reads_dollars() {
        assert_eq!(dollars_to_cents("12"), Some(1200));
        assert_eq!(dollars_to_cents(" $12.5 "), Some(1250));
        assert_eq!(dollars_to_cents("0.07"), Some(7));
        for bad in ["", ".5", "12.345", "-5", "1,000", "1e3", "12345678", "abc"] {
            assert_eq!(dollars_to_cents(bad), None, "{bad}");
        }
    }

    #[test]
    fn a_preset_monthly_sponsorship() -> Result<(), Box<dyn std::error::Error>> {
        let go = parse(
            "app=bear-down&from=footer&amount=2500&cadence=monthly",
            &catalog()?,
            Limits::default(),
        )
        .map_err(|e| format!("{e:?}"))?;
        assert_eq!(go.app.id.as_str(), "bear-down");
        assert_eq!(go.placement, Placement::Footer);
        assert_eq!(go.amount, Money::usd(2500));
        assert_eq!(go.cadence, Cadence::Monthly);
        let request = go.checkout("https://sponsor.example/", Limits::default())?;
        assert_eq!(
            request.success_url(),
            "https://sponsor.example/bear-down/thanks"
        );
        assert_eq!(
            request.cancel_url(),
            "https://sponsor.example/bear-down?from=footer"
        );
        assert_eq!(request.label(), "Sponsor our free apps (picked: Bear Down)");
        Ok(())
    }

    #[test]
    fn another_amount_and_an_unknown_tag() -> Result<(), String> {
        let go = parse(
            "app=cookbook&from=tiktok&amount=other&other=12.50&cadence=once",
            &catalog()?,
            Limits::default(),
        )
        .map_err(|e| format!("{e:?}"))?;
        assert_eq!(go.amount, Money::usd(1250));
        assert_eq!(go.placement, Placement::Other);
        Ok(())
    }

    fn reason(body: &str) -> Result<String, String> {
        match parse(body, &catalog()?, Limits::default()) {
            Err(GoError::Form(e)) => Ok(e.why),
            other => Err(format!("expected a form error, got {other:?}")),
        }
    }

    #[test]
    fn explains_what_to_fix() -> Result<(), String> {
        assert_eq!(reason("app=cookbook&cadence=once")?, "Pick an amount.");
        assert_eq!(
            reason("app=cookbook&amount=700&cadence=once")?,
            "Pick an amount."
        );
        assert_eq!(
            reason("app=cookbook&amount=other&other=2&cadence=once")?,
            "The smallest sponsorship is $5.00."
        );
        assert_eq!(
            reason("app=cookbook&amount=other&other=5000&cadence=once")?,
            "For more than $1000.00, please get in touch instead."
        );
        assert_eq!(
            reason("app=cookbook&amount=1000&cadence=weekly")?,
            "Pick one time or monthly."
        );
        Ok(())
    }

    #[test]
    fn unknown_apps_are_not_found() -> Result<(), String> {
        let r = parse(
            "app=nope&amount=1000&cadence=once",
            &catalog()?,
            Limits::default(),
        );
        assert_eq!(r, Err(GoError::UnknownApp));
        let r = parse("amount=1000&cadence=once", &catalog()?, Limits::default());
        assert_eq!(r, Err(GoError::UnknownApp));
        Ok(())
    }
}
