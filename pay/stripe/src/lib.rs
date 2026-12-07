//! The Stripe seat of the sponsorship portal
//! ([cost decision 0001](../../../cost/docs/decisions/0001-sponsorship-portal-and-payments.md)).
//!
//! A thin, hand-written client: no Stripe SDK and no Stripe JavaScript.
//! It does two things, each with its own restricted key:
//!
//! - **Create a hosted Checkout Session** with the app and placement written
//!   on the session, on the payment (so on its charge) or on the
//!   subscription. Key: `STRIPE_PORTAL_KEY`, Checkout Sessions write only.
//! - **Read settled balance transactions** (gross, fee, net) with their
//!   attribution, for the money run. Key: `STRIPE_LEDGER_READ_KEY`, read
//!   only.
//!
//! Requests go through a [`pay_core::Transport`] the caller supplies, and
//! pin [`STRIPE_VERSION`] so a dashboard upgrade can't change the shapes we
//! parse.

mod balance;
mod form;

use pay_core::{
    CheckoutRedirect, CheckoutRequest, HttpRequest, HttpResponse, Method, ReceiptPage, Seat,
    SeatError, SecretKey, Transport,
};
use serde::Deserialize;

pub use balance::{BalancePage, parse_balance_page};
pub use form::checkout_form;

/// The Stripe API version every request pins.
pub const STRIPE_VERSION: &str = "2024-06-20";

/// Where the Stripe API lives.
pub const API_BASE: &str = "https://api.stripe.com";

const SEAT: &str = "stripe";

/// The part of a Checkout Session we read.
#[derive(Deserialize)]
struct Session {
    id: String,
    url: Option<String>,
}

/// Stripe behind the [`Seat`] port.
#[derive(Debug)]
pub struct StripeSeat<T> {
    key: SecretKey,
    transport: T,
    api_base: String,
    /// The portal's version, written on each checkout for support.
    portal_version: String,
}

impl<T: Transport> StripeSeat<T> {
    #[must_use]
    pub fn new(key: SecretKey, transport: T, portal_version: &str) -> Self {
        Self {
            key,
            transport,
            api_base: API_BASE.to_owned(),
            portal_version: portal_version.to_owned(),
        }
    }

    fn request(&self, method: Method, path: &str, body: String) -> HttpRequest {
        let mut headers = vec![
            (
                "Authorization".to_owned(),
                format!("Bearer {}", self.key.expose()),
            ),
            ("Stripe-Version".to_owned(), STRIPE_VERSION.to_owned()),
        ];
        if method == Method::Post {
            headers.push((
                "Content-Type".to_owned(),
                "application/x-www-form-urlencoded".to_owned(),
            ));
        }
        HttpRequest {
            method,
            url: format!("{}{path}", self.api_base),
            headers,
            body,
        }
    }

    async fn call(&self, request: HttpRequest) -> Result<String, SeatError> {
        let HttpResponse { status, body } = self.transport.send(request).await?;
        if (200..300).contains(&status) {
            Ok(body)
        } else {
            Err(vendor_error(status, &body))
        }
    }

    /// The attribution kept on a subscription, read through the invoice a
    /// monthly charge paid (a charge from an invoice carries no metadata of
    /// its own).
    async fn invoice_attribution(
        &self,
        invoice: &str,
    ) -> Result<Option<pay_core::Attribution>, SeatError> {
        let path = format!("/v1/invoices/{}", form::encode_path(invoice));
        let body = self
            .call(self.request(Method::Get, &path, String::new()))
            .await?;
        balance::parse_invoice_attribution(&body)
    }
}

impl<T: Transport> Seat for StripeSeat<T> {
    fn name(&self) -> &'static str {
        SEAT
    }

    async fn create_checkout(
        &self,
        request: &CheckoutRequest,
    ) -> Result<CheckoutRedirect, SeatError> {
        let body = checkout_form(request, &self.portal_version);
        let answer = self
            .call(self.request(Method::Post, "/v1/checkout/sessions", body))
            .await?;
        let session: Session = serde_json::from_str(&answer).map_err(shape)?;
        let url = session.url.ok_or_else(|| shape("the session has no url"))?;
        Ok(CheckoutRedirect {
            id: session.id,
            url,
        })
    }

    async fn settled(&self, since: i64, after: Option<&str>) -> Result<ReceiptPage, SeatError> {
        let mut query = form::Query::new();
        query.push("created[gte]", &since.to_string());
        query.push("limit", "100");
        query.push("expand[]", "data.source");
        if let Some(after) = after {
            query.push("starting_after", after);
        }
        let path = format!("/v1/balance_transactions?{}", query.finish());
        let body = self
            .call(self.request(Method::Get, &path, String::new()))
            .await?;
        let mut page = parse_balance_page(&body)?;
        for (index, invoice) in std::mem::take(&mut page.invoices) {
            if let Some(receipt) = page.page.receipts.get_mut(index) {
                receipt.attribution = self.invoice_attribution(&invoice).await?;
            }
        }
        Ok(page.page)
    }
}

fn shape(detail: impl std::fmt::Display) -> SeatError {
    SeatError::Shape {
        seat: SEAT,
        detail: detail.to_string(),
    }
}

/// Stripe's own error message, or the status alone when the body isn't
/// Stripe's error shape. Stripe's messages name no key or card detail.
fn vendor_error(status: u16, body: &str) -> SeatError {
    #[derive(Deserialize)]
    struct Envelope {
        error: Detail,
    }
    #[derive(Deserialize)]
    struct Detail {
        message: Option<String>,
    }
    let message = serde_json::from_str::<Envelope>(body)
        .ok()
        .and_then(|e| e.error.message)
        .unwrap_or_else(|| "no message".to_owned());
    SeatError::Vendor {
        seat: SEAT,
        status,
        message,
    }
}
