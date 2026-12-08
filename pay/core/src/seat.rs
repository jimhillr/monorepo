use crate::{CheckoutRedirect, CheckoutRequest, ReceiptPage, TransportError};

#[derive(Debug, thiserror::Error)]
pub enum SeatError {
    #[error(transparent)]
    Transport(#[from] TransportError),
    /// The vendor answered with an error; the message is the vendor's own,
    /// with no key or personal data in it.
    #[error("{seat} refused the request ({status}): {message}")]
    Vendor {
        seat: &'static str,
        status: u16,
        message: String,
    },
    /// The vendor answered in a shape we don't understand.
    #[error("{seat} answered in an unexpected shape: {detail}")]
    Shape { seat: &'static str, detail: String },
}

/// A payment vendor behind the port (REL-104 seats: Stripe, Polar, `BTCPay`).
///
/// `async fn` in a public trait has no `Send` bound; that is on purpose,
/// because Workers run each request on one thread and the Worker `fetch`
/// future isn't `Send`.
#[allow(async_fn_in_trait)]
pub trait Seat {
    /// The seat's name, as `seats.toml` and the ledger's `source` spell it.
    fn name(&self) -> &'static str;

    /// Starts a hosted checkout with the request's attribution written on
    /// the payment, and says where to send the person.
    ///
    /// # Errors
    /// When the vendor can't be reached or refuses.
    async fn create_checkout(
        &self,
        request: &CheckoutRequest,
    ) -> Result<CheckoutRedirect, SeatError>;

    /// Reads settled movements created at or after `since` (Unix seconds),
    /// one page at a time: pass the previous page's `next` as `after`.
    ///
    /// # Errors
    /// When the vendor can't be reached, refuses, or answers in a shape we
    /// don't understand.
    async fn settled(&self, since: i64, after: Option<&str>) -> Result<ReceiptPage, SeatError>;
}
