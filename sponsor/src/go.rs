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
/// separators, at most two decimals, at most $9,999,999.99 (the limits are
/// checked by [`pick`]).
#[must_use]
pub fn dollars_to_cents(text: &str) -> Option<i64> {
    read_dollars(text.trim().trim_start_matches('$').as_bytes())
}

/// The digits of [`dollars_to_cents`], byte by byte so Kani can prove it
/// (`src/verification.rs`).
pub(crate) fn read_dollars(text: &[u8]) -> Option<i64> {
    let mut read = 0;
    let mut whole = 0;
    let mut decimals = None;
    for byte in text {
        match (byte, &mut decimals) {
            (b'.', None) => {
                decimals = Some(0);
                continue;
            }
            (b'0'..=b'9', None) if whole < 7 => whole += 1,
            (b'0'..=b'9', Some(count)) if *count < 2 => *count += 1,
            _ => return None,
        }
        read = read * 10 + i64::from(byte - b'0');
    }
    match (whole, decimals) {
        (0, _) => None,
        (_, None | Some(0)) => Some(read * 100),
        (_, Some(1)) => Some(read * 10),
        _ => Some(read),
    }
}

/// What the Other box holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Typed {
    Nothing,
    Cents(i64),
    /// Something that isn't an amount in dollars.
    Unreadable,
}

impl Typed {
    fn read(text: &str) -> Self {
        if text.is_empty() {
            return Self::Nothing;
        }
        dollars_to_cents(text).map_or(Self::Unreadable, Self::Cents)
    }
}

/// Why an amount was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mistake {
    NothingPicked,
    NotDollars,
    /// This preset was picked, but the Other box says something else.
    WhichAmount(i64),
    TooSmall,
    TooLarge,
}

impl Mistake {
    /// What to do about it, in words for the page.
    fn words(self, typed: &str, limits: Limits) -> String {
        match self {
            Self::NothingPicked => "Pick an amount.".to_owned(),
            Self::NotDollars => "Enter an amount in dollars, like 15 or 15.50.".to_owned(),
            Self::WhichAmount(cents) => {
                let preset = Money::usd(cents).display().replace(".00", "");
                format!(
                    "Which amount did you mean? {preset} was picked, but the Other box says {typed}. For the amount in the box, press the button again. For {preset}, empty the box and pick {preset}."
                )
            }
            Self::TooSmall => {
                let min = Money::usd(limits.min_cents).display();
                format!("The smallest sponsorship is {min}.")
            }
            Self::TooLarge => {
                let max = Money::usd(limits.max_cents).display();
                format!("For more than {max}, please get in touch instead.")
            }
        }
    }
}

/// The cents a person asked for, or which field to fix and why.
///
/// A preset sent with something else typed in the Other box is never
/// guessed at: the page has no JavaScript, so typing an amount doesn't
/// pick Other, and the preset may only be the one picked when it opened.
pub(crate) fn pick(
    amount: Option<Choice>,
    typed: Typed,
    limits: Limits,
) -> Result<i64, (Field, Mistake)> {
    let (cents, field) = match (amount, typed) {
        (None, _) => return Err((Field::Amount, Mistake::NothingPicked)),
        (Some(Choice::Other), Typed::Cents(cents)) => (cents, Field::Other),
        (Some(Choice::Other), _) => return Err((Field::Other, Mistake::NotDollars)),
        (Some(Choice::Preset(cents)), Typed::Nothing) => (cents, Field::Amount),
        (Some(Choice::Preset(cents)), Typed::Cents(same)) if same == cents => {
            (cents, Field::Amount)
        }
        (Some(Choice::Preset(cents)), _) => {
            return Err((Field::Other, Mistake::WhichAmount(cents)));
        }
    };
    if cents < limits.min_cents {
        return Err((field, Mistake::TooSmall));
    }
    if cents > limits.max_cents {
        return Err((field, Mistake::TooLarge));
    }
    Ok(cents)
}

/// [`pick`] on a form, with the reason in words.
fn cents(picked: &Picked, limits: Limits) -> Result<i64, (Field, String)> {
    let typed = picked.other.trim();
    pick(picked.amount, Typed::read(typed), limits)
        .map_err(|(field, mistake)| (field, mistake.words(typed, limits)))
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
        let label = format!("Sponsor our free apps (picked: {})", self.app.name);
        self.request(&label, (&thanks, &back), limits)
    }

    /// The form's app, link, amount and cadence, unchanged, as a request.
    pub(crate) fn request(
        &self,
        label: &str,
        urls: (&str, &str),
        limits: Limits,
    ) -> Result<CheckoutRequest, CheckoutError> {
        let attribution = Attribution {
            app: self.app.id.clone(),
            placement: self.placement,
        };
        CheckoutRequest::new(attribution, self.amount, self.cadence, label, urls, limits)
    }
}

/// Whether a checkout's address is Stripe's hosted page, the only place
/// `/go` may send anyone (docs/threat.md R6).
#[must_use]
pub fn is_stripe_checkout(url: &str) -> bool {
    url.starts_with("https://checkout.stripe.com/")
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
        assert_eq!(dollars_to_cents("12."), Some(1200));
        assert_eq!(dollars_to_cents("9999999.99"), Some(999_999_999));
        for bad in [
            "", ".5", "12.345", "-5", "1,000", "1e3", "12345678", "abc", ".", "1.2.3", "1.2.",
        ] {
            assert_eq!(dollars_to_cents(bad), None, "{bad}");
        }
    }

    /// Every address that isn't Stripe's page, however close it looks.
    #[test]
    fn only_stripes_checkout_page_is_followed() {
        assert!(is_stripe_checkout(
            "https://checkout.stripe.com/c/pay/cs_test_a1#fid"
        ));
        for other in [
            "",
            "/thanks",
            "//checkout.stripe.com/c/pay",
            "http://checkout.stripe.com/c/pay",
            "https://checkout.stripe.com",
            "https://checkout.stripe.com.evil.example/c/pay",
            "https://checkout.stripe.com@evil.example/c/pay",
            "https://checkout.stripe.com:444/c/pay",
            "https://evil.example/https://checkout.stripe.com/",
            " https://checkout.stripe.com/c/pay",
            "javascript:alert(1)",
        ] {
            assert!(!is_stripe_checkout(other), "{other}");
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
