use serde::{Deserialize, Serialize};

use crate::{Attribution, Money};

/// What a settled money movement was.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ReceiptKind {
    /// Money in from a sponsor.
    Payment,
    /// Money given back (negative gross).
    Refund,
    /// A card dispute, or its reversal when we win (fee included).
    Dispute,
    /// Money moved from the vendor to our bank: a transfer between our own
    /// accounts, never income. The bank statement checks it.
    Payout,
    /// Anything else the vendor moved (an adjustment, a payout fee): booked
    /// by hand once someone has looked at it.
    Other,
}

/// One settled money movement at a seat, as the money run books it: gross
/// in, the vendor's fee, net. It holds no name, email or card detail.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Receipt {
    /// The seat that moved it, such as `stripe`.
    pub seat: String,
    /// The vendor's id for this movement; the ledger's `source` uses it, so
    /// booking the same receipt twice is easy to spot.
    pub id: String,
    pub kind: ReceiptKind,
    /// The payment this movement belongs to (a refund or dispute points at
    /// the payment it reverses), so the money run can carry its attribution.
    pub payment_id: Option<String>,
    /// Which app and link, when the vendor kept it on the payment. `None`
    /// for refunds and disputes (read it from `payment_id`) and for money
    /// the portal didn't start.
    pub attribution: Option<Attribution>,
    /// Signed: negative for a refund or a lost dispute.
    pub gross: Money,
    /// The vendor's fee, as a positive amount we paid.
    pub fee: Money,
    /// `gross - fee`.
    pub net: Money,
    /// When it settled, in seconds since the Unix epoch (UTC).
    pub created: i64,
}

/// One page of receipts, oldest first, and where the next page starts.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ReceiptPage {
    pub receipts: Vec<Receipt>,
    /// Pass back to [`crate::Seat::settled`] to read on; `None` at the end.
    pub next: Option<String>,
}
