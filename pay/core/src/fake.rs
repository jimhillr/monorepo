use std::cell::RefCell;

use crate::{
    CheckoutRedirect, CheckoutRequest, Money, Receipt, ReceiptKind, ReceiptPage, Seat, SeatError,
};

/// A seat for tests and local runs: every checkout "succeeds" at once and
/// becomes a settled receipt with a 2.9% + 30¢ fee, so the money run and
/// the portal can be tested without a vendor or a key.
#[derive(Debug, Default)]
pub struct FakeSeat {
    receipts: RefCell<Vec<Receipt>>,
    /// The time stamped on the next receipt, in Unix seconds.
    pub now: i64,
}

impl FakeSeat {
    #[must_use]
    pub fn new(now: i64) -> Self {
        Self {
            receipts: RefCell::default(),
            now,
        }
    }

    /// The fee a US card pays at Stripe today, rounded to the nearest cent.
    #[must_use]
    pub fn fee_for(gross: Money) -> Money {
        // 2.9% in integer maths: cents * 29 / 1000, rounded half up.
        let percent = (gross.cents * 29 + 500) / 1000;
        Money {
            cents: percent + 30,
            ..gross
        }
    }
}

#[allow(clippy::unused_async_trait_impl)] // The port is async; the fake has nothing to wait on.
impl Seat for FakeSeat {
    fn name(&self) -> &'static str {
        "fake"
    }

    async fn create_checkout(
        &self,
        request: &CheckoutRequest,
    ) -> Result<CheckoutRedirect, SeatError> {
        let mut receipts = self.receipts.borrow_mut();
        let id = format!("fake_{}", receipts.len() + 1);
        let gross = request.amount();
        let fee = Self::fee_for(gross);
        receipts.push(Receipt {
            seat: self.name().to_owned(),
            id: format!("{id}_txn"),
            kind: ReceiptKind::Payment,
            payment_id: Some(id.clone()),
            attribution: Some(request.attribution().clone()),
            gross,
            fee,
            net: Money {
                cents: gross.cents - fee.cents,
                ..gross
            },
            created: self.now,
        });
        Ok(CheckoutRedirect {
            url: format!("{}?fake={id}", request.success_url()),
            id,
        })
    }

    async fn settled(&self, since: i64, after: Option<&str>) -> Result<ReceiptPage, SeatError> {
        let receipts = self.receipts.borrow();
        let start = after
            .and_then(|a| receipts.iter().position(|r| r.id == a))
            .map_or(0, |i| i + 1);
        Ok(ReceiptPage {
            receipts: receipts[start..]
                .iter()
                .filter(|r| r.created >= since)
                .cloned()
                .collect(),
            next: None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AppId, Attribution, Cadence, Limits, Placement};

    #[test]
    fn fee_is_stripe_us_card() {
        assert_eq!(FakeSeat::fee_for(Money::usd(1000)), Money::usd(59));
        assert_eq!(FakeSeat::fee_for(Money::usd(500)), Money::usd(45));
    }

    #[test]
    fn a_checkout_becomes_an_attributed_receipt() -> Result<(), Box<dyn std::error::Error>> {
        let seat = FakeSeat::new(1_765_000_000);
        let attribution = Attribution {
            app: AppId::new("bear-down")?,
            placement: Placement::Banner,
        };
        let request = CheckoutRequest::new(
            attribution.clone(),
            Money::usd(1000),
            Cadence::Once,
            "Sponsor Bear Down",
            ("https://s.example/ok", "https://s.example/no"),
            Limits::default(),
        )?;
        let redirect = pollster::block_on(seat.create_checkout(&request))?;
        assert_eq!(redirect.url, "https://s.example/ok?fake=fake_1");
        let page = pollster::block_on(seat.settled(0, None))?;
        let [receipt] = page.receipts.as_slice() else {
            return Err("expected one receipt".into());
        };
        assert_eq!(receipt.attribution.as_ref(), Some(&attribution));
        assert_eq!(receipt.net, Money::usd(941));
        let rest = pollster::block_on(seat.settled(0, Some("fake_1_txn")))?;
        assert_eq!(rest.receipts, []);
        Ok(())
    }
}
