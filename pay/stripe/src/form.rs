use pay_core::{Cadence, CheckoutRequest};

/// A form-encoded body or query string, in the bracket style Stripe reads
/// (`metadata[app]=bear-down`).
pub(crate) struct Query(form_urlencoded::Serializer<'static, String>);

impl Query {
    pub(crate) fn new() -> Self {
        Self(form_urlencoded::Serializer::new(String::new()))
    }

    pub(crate) fn push(&mut self, key: &str, value: &str) {
        self.0.append_pair(key, value);
    }

    pub(crate) fn finish(mut self) -> String {
        self.0.finish()
    }
}

/// Percent-encodes one path segment, such as an object id.
pub(crate) fn encode_path(segment: &str) -> String {
    form_urlencoded::byte_serialize(segment.as_bytes()).collect()
}

/// The body of `POST /v1/checkout/sessions` for one sponsorship.
///
/// The app and placement go in three places, so they survive whichever
/// object the money run reads: the session (`metadata`,
/// `client_reference_id`), and the payment intent (copied once to its
/// charge) for a one-time gift, or the subscription (read through each
/// month's invoice) for a monthly one. No customer data is asked for beyond
/// what Stripe's own page needs to take a card.
#[must_use]
pub fn checkout_form(request: &CheckoutRequest, portal_version: &str) -> String {
    let attribution = request.attribution();
    let app = attribution.app.as_str();
    let placement = attribution.placement.tag();
    let amount = request.amount();

    let mut q = Query::new();
    let (mode, carrier) = match request.cadence() {
        Cadence::Once => ("payment", "payment_intent_data"),
        Cadence::Monthly => ("subscription", "subscription_data"),
    };
    q.push("mode", mode);
    q.push("line_items[0][quantity]", "1");
    q.push(
        "line_items[0][price_data][currency]",
        amount.currency.code(),
    );
    q.push(
        "line_items[0][price_data][unit_amount]",
        &amount.cents.to_string(),
    );
    q.push(
        "line_items[0][price_data][product_data][name]",
        request.label(),
    );
    if request.cadence() == Cadence::Monthly {
        q.push("line_items[0][price_data][recurring][interval]", "month");
    }
    q.push("success_url", request.success_url());
    q.push("cancel_url", request.cancel_url());
    q.push("client_reference_id", &attribution.reference());
    q.push("metadata[app]", app);
    q.push("metadata[placement]", placement);
    q.push("metadata[portal]", portal_version);
    q.push(&format!("{carrier}[metadata][app]"), app);
    q.push(&format!("{carrier}[metadata][placement]"), placement);
    q.finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    use pay_core::{AppId, Attribution, Limits, Money, Placement};

    fn request(cadence: Cadence) -> Result<CheckoutRequest, Box<dyn std::error::Error>> {
        Ok(CheckoutRequest::new(
            Attribution {
                app: AppId::new("bear-down")?,
                placement: Placement::MoneyPage,
            },
            Money::usd(1000),
            cadence,
            "Sponsor Bear Down",
            (
                "https://sponsor.example/bear-down/thanks",
                "https://sponsor.example/bear-down",
            ),
            Limits::default(),
        )?)
    }

    fn pairs(body: &str) -> Vec<(String, String)> {
        form_urlencoded::parse(body.as_bytes())
            .into_owned()
            .collect()
    }

    fn get<'a>(pairs: &'a [(String, String)], key: &str) -> Option<&'a str> {
        pairs
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }

    #[test]
    fn one_time_gift_carries_attribution_to_the_charge() -> Result<(), Box<dyn std::error::Error>> {
        let p = pairs(&checkout_form(&request(Cadence::Once)?, "abc123"));
        assert_eq!(get(&p, "mode"), Some("payment"));
        assert_eq!(
            get(&p, "line_items[0][price_data][unit_amount]"),
            Some("1000")
        );
        assert_eq!(get(&p, "line_items[0][price_data][currency]"), Some("usd"));
        assert_eq!(
            get(&p, "line_items[0][price_data][product_data][name]"),
            Some("Sponsor Bear Down")
        );
        assert_eq!(
            get(&p, "line_items[0][price_data][recurring][interval]"),
            None
        );
        assert_eq!(get(&p, "client_reference_id"), Some("bear-down.money-page"));
        assert_eq!(get(&p, "metadata[app]"), Some("bear-down"));
        assert_eq!(get(&p, "metadata[portal]"), Some("abc123"));
        assert_eq!(
            get(&p, "payment_intent_data[metadata][app]"),
            Some("bear-down")
        );
        assert_eq!(
            get(&p, "payment_intent_data[metadata][placement]"),
            Some("money-page")
        );
        assert_eq!(get(&p, "subscription_data[metadata][app]"), None);
        Ok(())
    }

    #[test]
    fn monthly_sponsorship_is_a_subscription() -> Result<(), Box<dyn std::error::Error>> {
        let p = pairs(&checkout_form(&request(Cadence::Monthly)?, "abc123"));
        assert_eq!(get(&p, "mode"), Some("subscription"));
        assert_eq!(
            get(&p, "line_items[0][price_data][recurring][interval]"),
            Some("month")
        );
        assert_eq!(
            get(&p, "subscription_data[metadata][app]"),
            Some("bear-down")
        );
        assert_eq!(get(&p, "payment_intent_data[metadata][app]"), None);
        Ok(())
    }

    #[test]
    fn encodes_brackets_and_paths() {
        let body = {
            let mut q = Query::new();
            q.push("metadata[app]", "a b&c");
            q.finish()
        };
        assert_eq!(body, "metadata%5Bapp%5D=a+b%26c");
        assert_eq!(encode_path("in_1/../x"), "in_1%2F..%2Fx");
    }
}
