use std::collections::HashMap;

use pay_core::{
    AppId, Attribution, Currency, Money, Placement, Receipt, ReceiptKind, ReceiptPage, SeatError,
};
use serde::Deserialize;

use crate::{SEAT, shape};

/// A parsed page of balance transactions, plus the monthly charges whose
/// attribution must still be read from their invoice: `(index into
/// page.receipts, invoice id)`.
#[derive(Debug, Default)]
pub struct BalancePage {
    pub page: ReceiptPage,
    pub invoices: Vec<(usize, String)>,
}

#[derive(Deserialize)]
struct List {
    data: Vec<Transaction>,
    has_more: bool,
}

#[derive(Deserialize)]
struct Transaction {
    id: String,
    amount: i64,
    currency: String,
    fee: i64,
    net: i64,
    created: i64,
    #[serde(rename = "type")]
    kind: String,
    reporting_category: Option<String>,
    source: Option<Source>,
}

/// `source` is an id, or the object itself when expanded.
#[derive(Deserialize)]
#[serde(untagged)]
enum Source {
    Object(SourceObject),
    Id(String),
}

#[derive(Deserialize)]
struct SourceObject {
    id: String,
    #[serde(default)]
    metadata: HashMap<String, String>,
    /// On a refund or dispute: the charge it reverses.
    charge: Option<IdOrObject>,
    /// On a charge that paid an invoice (a monthly sponsorship).
    invoice: Option<IdOrObject>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum IdOrObject {
    Id(String),
    Object { id: String },
}

impl IdOrObject {
    fn id(self) -> String {
        match self {
            Self::Id(id) | Self::Object { id } => id,
        }
    }
}

/// The attribution the portal wrote in a metadata map, if it is there.
fn attribution(metadata: &HashMap<String, String>) -> Option<Attribution> {
    Some(Attribution {
        app: AppId::new(metadata.get("app")?).ok()?,
        placement: Placement::from_tag(metadata.get("placement").map(String::as_str)),
    })
}

fn kind(t: &Transaction) -> ReceiptKind {
    match (t.kind.as_str(), t.reporting_category.as_deref()) {
        ("charge" | "payment", _) => ReceiptKind::Payment,
        ("refund" | "payment_refund", _) => ReceiptKind::Refund,
        (_, Some("dispute" | "dispute_reversal")) => ReceiptKind::Dispute,
        ("payout", _) => ReceiptKind::Payout,
        _ => ReceiptKind::Other,
    }
}

/// Parses one page of `GET /v1/balance_transactions?expand[]=data.source`.
/// Stripe lists newest first; `next` is the last id when there is more.
///
/// # Errors
/// When the body isn't a balance transaction list, or a movement is in a
/// currency we don't take.
pub fn parse_balance_page(body: &str) -> Result<BalancePage, SeatError> {
    let list: List = serde_json::from_str(body).map_err(shape)?;
    let next = if list.has_more {
        list.data.last().map(|t| t.id.clone())
    } else {
        None
    };
    let mut out = BalancePage::default();
    for t in list.data {
        let currency = Currency::from_code(&t.currency).ok_or_else(|| {
            shape(format!(
                "{} is in {}, which we don't take",
                t.id, t.currency
            ))
        })?;
        let kind = kind(&t);
        let money = |cents| Money { cents, currency };
        let (payment_id, attribution, invoice) = match t.source {
            Some(Source::Object(s)) => match kind {
                ReceiptKind::Payment => (Some(s.id), attribution(&s.metadata), s.invoice),
                ReceiptKind::Refund | ReceiptKind::Dispute => {
                    (s.charge.map(IdOrObject::id), None, None)
                }
                ReceiptKind::Payout | ReceiptKind::Other => (None, None, None),
            },
            Some(Source::Id(id)) if kind == ReceiptKind::Payment => (Some(id), None, None),
            Some(Source::Id(_)) | None => (None, None, None),
        };
        if attribution.is_none()
            && let Some(invoice) = invoice
        {
            out.invoices.push((out.page.receipts.len(), invoice.id()));
        }
        out.page.receipts.push(Receipt {
            seat: SEAT.to_owned(),
            id: t.id,
            kind,
            payment_id,
            attribution,
            gross: money(t.amount),
            fee: money(t.fee),
            net: money(t.net),
            created: t.created,
        });
    }
    out.page.next = next;
    Ok(out)
}

/// Reads the attribution a subscription carries from `GET /v1/invoices/<id>`
/// (`subscription_details.metadata`, copied there by Stripe).
///
/// # Errors
/// When the body isn't an invoice.
pub(crate) fn parse_invoice_attribution(body: &str) -> Result<Option<Attribution>, SeatError> {
    #[derive(Deserialize)]
    struct Invoice {
        subscription_details: Option<Details>,
    }
    #[derive(Deserialize)]
    struct Details {
        #[serde(default)]
        metadata: HashMap<String, String>,
    }
    let invoice: Invoice = serde_json::from_str(body).map_err(shape)?;
    Ok(invoice
        .subscription_details
        .and_then(|d| attribution(&d.metadata)))
}
