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

/// The amount a person picked: one of [`PRESETS`], or the Other box.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    Preset(i64),
    Other,
}

/// What a person picked and typed, so the form can show it again. `None`
/// is something they didn't pick, or that the form doesn't offer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picked {
    pub amount: Option<Choice>,
    /// The Other box as typed: escape it before showing it.
    pub other: String,
    pub cadence: Option<Cadence>,
}

impl Default for Picked {
    /// What is picked when the page opens.
    fn default() -> Self {
        Self {
            amount: Some(Choice::Preset(DEFAULT_CENTS)),
            other: String::new(),
            cadence: Some(Cadence::Once),
        }
    }
}

/// The part of the form a mistake is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    /// The amounts to pick from.
    Amount,
    /// The box beside Other.
    Other,
    /// One time or every month.
    Cadence,
}

/// A form to show again as it was sent, with the reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormError {
    pub app: App,
    pub placement: Placement,
    pub picked: Picked,
    pub field: Field,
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

/// The cents a person asked for, or which field to fix and why.
///
/// A preset sent with something else typed in the Other box is never
/// guessed at: the page has no JavaScript, so typing an amount doesn't
/// pick Other, and the preset may only be the one picked when it opened.
fn cents(picked: &Picked, limits: Limits) -> Result<i64, (Field, String)> {
    let typed = picked.other.trim();
    let (cents, field) = match picked.amount {
        None => return Err((Field::Amount, "Pick an amount.".to_owned())),
        Some(Choice::Other) => {
            let cents = dollars_to_cents(typed).ok_or_else(|| {
                let why = "Enter an amount in dollars, like 15 or 15.50.";
                (Field::Other, why.to_owned())
            })?;
            (cents, Field::Other)
        }
        Some(Choice::Preset(cents))
            if typed.is_empty() || dollars_to_cents(typed) == Some(cents) =>
        {
            (cents, Field::Amount)
        }
        Some(Choice::Preset(cents)) => {
            let preset = Money::usd(cents).display().replace(".00", "");
            return Err((
                Field::Other,
                format!(
                    "Which amount did you mean? {preset} was picked, but the Other box says {typed}. For the amount in the box, press the button again. For {preset}, empty the box and pick {preset}."
                ),
            ));
        }
    };
    if cents < limits.min_cents {
        let min = Money::usd(limits.min_cents).display();
        return Err((field, format!("The smallest sponsorship is {min}.")));
    }
    if cents > limits.max_cents {
        let max = Money::usd(limits.max_cents).display();
        return Err((
            field,
            format!("For more than {max}, please get in touch instead."),
        ));
    }
    Ok(cents)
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
    let mut picked = Picked {
        amount: match amount.as_deref() {
            Some("other") => Some(Choice::Other),
            preset => preset
                .and_then(|p| p.parse().ok())
                .filter(|cents| PRESETS.contains(cents))
                .map(Choice::Preset),
        },
        other: other.unwrap_or_default(),
        cadence: match cadence.as_deref() {
            Some("once") => Some(Cadence::Once),
            Some("monthly") => Some(Cadence::Monthly),
            _ => None,
        },
    };
    let checked = cents(&picked, limits).and_then(|cents| {
        let why = "Pick one time or monthly.";
        let cadence = picked.cadence.ok_or((Field::Cadence, why.to_owned()))?;
        Ok((cents, cadence))
    });
    let (cents, cadence) = match checked {
        Ok(checked) => checked,
        Err((field, why)) => {
            // The mistake is in the typed amount, so show it as the pick.
            if field == Field::Other {
                picked.amount = Some(Choice::Other);
            }
            return Err(GoError::Form(Box::new(FormError {
                app,
                placement,
                picked,
                field,
                why,
            })));
        }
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

    fn refused(body: &str) -> Result<FormError, String> {
        match parse(body, &catalog()?, Limits::default()) {
            Err(GoError::Form(e)) => Ok(*e),
            other => Err(format!("expected a form error, got {other:?}")),
        }
    }

    fn reason(body: &str) -> Result<String, String> {
        refused(body).map(|e| e.why)
    }

    fn accepted(body: &str) -> Result<i64, String> {
        parse(body, &catalog()?, Limits::default())
            .map(|go| go.amount.cents)
            .map_err(|e| format!("{e:?}"))
    }

    #[test]
    fn a_typed_amount_never_starts_a_checkout_for_the_preset() -> Result<(), String> {
        for preset in PRESETS {
            for typed in ["75", "75.50", "2", "5000", "abc", "%24"] {
                let e = refused(&format!(
                    "app=bear-down&amount={preset}&other={typed}&cadence=monthly"
                ))?;
                assert_eq!(e.field, Field::Other);
                assert_eq!(e.picked.amount, Some(Choice::Other));
                assert_eq!(e.picked.cadence, Some(Cadence::Monthly));
            }
        }
        assert_eq!(
            reason("app=bear-down&amount=1000&other=75&cadence=once")?,
            "Which amount did you mean? $10 was picked, but the Other box says 75. For the amount in the box, press the button again. For $10, empty the box and pick $10."
        );
        Ok(())
    }

    #[test]
    fn either_answer_to_which_amount_goes_through() -> Result<(), String> {
        // The form comes back with Other picked: sending it as it is.
        assert_eq!(
            accepted("app=bear-down&amount=other&other=75&cadence=once")?,
            7500
        );
        // Or emptying the box and picking the preset.
        for blank in ["", "+", "%09"] {
            assert_eq!(
                accepted(&format!(
                    "app=bear-down&amount=1000&other={blank}&cadence=once"
                ))?,
                1000
            );
        }
        // The same amount twice is one answer.
        assert_eq!(
            accepted("app=bear-down&amount=1000&other=10.00&cadence=once")?,
            1000
        );
        Ok(())
    }

    #[test]
    fn a_mistake_keeps_what_was_picked() -> Result<(), String> {
        for typed in ["2", "5000", "abc", ""] {
            let e = refused(&format!(
                "app=cookbook&from=footer&amount=other&other={typed}&cadence=monthly"
            ))?;
            assert_eq!(e.field, Field::Other, "{typed}");
            assert_eq!(e.placement, Placement::Footer);
            assert_eq!(
                e.picked,
                Picked {
                    amount: Some(Choice::Other),
                    other: typed.to_owned(),
                    cadence: Some(Cadence::Monthly),
                }
            );
        }
        let e = refused("app=cookbook&amount=2500&other=")?;
        assert_eq!(e.field, Field::Cadence);
        assert_eq!(e.picked.amount, Some(Choice::Preset(2500)));
        assert_eq!(e.picked.cadence, None);
        let e = refused("app=cookbook&amount=700&cadence=monthly")?;
        assert_eq!(e.field, Field::Amount);
        assert_eq!(e.picked.amount, None);
        assert_eq!(e.picked.cadence, Some(Cadence::Monthly));
        Ok(())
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
