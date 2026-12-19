//! The payment seat port for the sponsorship portal
//! ([cost decision 0001](../../../cost/docs/decisions/0001-sponsorship-portal-and-payments.md)).
//!
//! Every payment vendor (Stripe now; Polar and `BTCPay` later) is one
//! [`Seat`] behind the same port, so the portal never names a vendor. The
//! types here do no I/O: adapters such as `pay_stripe` talk to their vendor
//! through a [`Transport`] the caller supplies (the Worker's `fetch` in the
//! portal, recorded fixtures in tests).

mod attribution;
mod checkout;
mod fake;
mod money;
mod receipt;
mod seat;
mod transport;
#[cfg(kani)]
mod verification;

pub use attribution::{AppId, AppIdError, Attribution, Placement};
pub use checkout::{Cadence, CheckoutError, CheckoutRedirect, CheckoutRequest, Limits};
pub use fake::FakeSeat;
pub use money::{Currency, Money};
pub use receipt::{Receipt, ReceiptKind, ReceiptPage};
pub use seat::{Seat, SeatError};
pub use transport::{HttpRequest, HttpResponse, Method, SecretKey, Transport, TransportError};
