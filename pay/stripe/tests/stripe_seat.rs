//! The Stripe seat against hand-written fixtures in the shape of Stripe's
//! documented responses (API version 2024-06-20). Replace them with
//! recorded test-mode responses once `STRIPE_PORTAL_TEST_KEY` exists.

use std::cell::RefCell;

use pay_core::{
    AppId, Attribution, Cadence, CheckoutRequest, HttpRequest, HttpResponse, Limits, Method, Money,
    Placement, ReceiptKind, Seat, SeatError, SecretKey, Transport, TransportError,
};
use pay_stripe::{STRIPE_VERSION, StripeSeat};

/// Answers each request with the first canned response whose URL prefix
/// matches, and keeps every request for the test to check.
#[derive(Debug, Default)]
struct Canned {
    answers: Vec<(&'static str, u16, &'static str)>,
    sent: RefCell<Vec<HttpRequest>>,
}

#[allow(clippy::unused_async_trait_impl)] // Fixtures answer at once.
impl Transport for &Canned {
    async fn send(&self, request: HttpRequest) -> Result<HttpResponse, TransportError> {
        let answer = self
            .answers
            .iter()
            .find(|(prefix, _, _)| request.url.starts_with(prefix))
            .map(|(_, status, body)| HttpResponse {
                status: *status,
                body: (*body).to_owned(),
            })
            .ok_or_else(|| TransportError(format!("no fixture for {}", request.url)));
        self.sent.borrow_mut().push(request);
        answer
    }
}

fn request() -> Result<CheckoutRequest, Box<dyn std::error::Error>> {
    Ok(CheckoutRequest::new(
        Attribution {
            app: AppId::new("bear-down")?,
            placement: Placement::Footer,
        },
        Money::usd(1000),
        Cadence::Once,
        "Sponsor Bear Down",
        (
            "https://sponsor.example/bear-down/thanks",
            "https://sponsor.example/bear-down",
        ),
        Limits::default(),
    )?)
}

#[test]
fn creates_a_checkout_session() -> Result<(), Box<dyn std::error::Error>> {
    let canned = Canned {
        answers: vec![(
            "https://api.stripe.com/v1/checkout/sessions",
            200,
            include_str!("fixtures/checkout_session.json"),
        )],
        ..Canned::default()
    };
    let seat = StripeSeat::new(SecretKey::new("rk_test_x"), &canned, "abc123");
    let redirect = pollster::block_on(seat.create_checkout(&request()?))?;
    assert_eq!(redirect.id, "cs_test_a1B2c3D4");
    assert_eq!(
        redirect.url,
        "https://checkout.stripe.com/c/pay/cs_test_a1B2c3D4"
    );

    let requests = canned.sent.borrow();
    let [req] = requests.as_slice() else {
        return Err("expected one request".into());
    };
    assert_eq!(req.method, Method::Post);
    assert_eq!(req.header("authorization"), Some("Bearer rk_test_x"));
    assert_eq!(req.header("stripe-version"), Some(STRIPE_VERSION));
    assert_eq!(
        req.header("content-type"),
        Some("application/x-www-form-urlencoded")
    );
    assert!(req.body.contains("client_reference_id=bear-down.footer"));
    Ok(())
}

#[test]
fn reports_stripe_errors_without_the_key() -> Result<(), Box<dyn std::error::Error>> {
    let canned = Canned {
        answers: vec![(
            "https://api.stripe.com/",
            403,
            include_str!("fixtures/error.json"),
        )],
        ..Canned::default()
    };
    let seat = StripeSeat::new(SecretKey::new("rk_live_secret"), &canned, "abc123");
    let Err(error) = pollster::block_on(seat.create_checkout(&request()?)) else {
        return Err("expected an error".into());
    };
    let text = error.to_string();
    assert!(
        matches!(error, SeatError::Vendor { status: 403, .. }),
        "{text}"
    );
    assert!(
        text.contains("does not have the required permissions"),
        "{text}"
    );
    assert!(!text.contains("rk_live_secret"), "{text}");
    assert!(!format!("{seat:?}").contains("rk_live_secret"));
    Ok(())
}

#[test]
#[allow(clippy::too_many_lines)] // One canned Stripe page and the receipts it should give.
fn reads_settled_movements_with_attribution() -> Result<(), Box<dyn std::error::Error>> {
    let canned = Canned {
        answers: vec![
            (
                "https://api.stripe.com/v1/balance_transactions?created%5Bgte%5D=1764000000&limit=100&expand%5B%5D=data.source&starting_after=txn_1",
                200,
                include_str!("fixtures/balance_page_2.json"),
            ),
            (
                "https://api.stripe.com/v1/balance_transactions",
                200,
                include_str!("fixtures/balance_page_1.json"),
            ),
            (
                "https://api.stripe.com/v1/invoices/in_1",
                200,
                include_str!("fixtures/invoice.json"),
            ),
        ],
        ..Canned::default()
    };
    let seat = StripeSeat::new(SecretKey::new("rk_live_read"), &canned, "abc123");

    let first = pollster::block_on(seat.settled(1_764_000_000, None))?;
    assert_eq!(first.next.as_deref(), Some("txn_1"));
    let kinds: Vec<_> = first.receipts.iter().map(|r| r.kind).collect();
    assert_eq!(
        kinds,
        [
            ReceiptKind::Dispute,
            ReceiptKind::Refund,
            ReceiptKind::Payment
        ]
    );
    let [dispute, refund, payment] = first.receipts.as_slice() else {
        return Err("expected three receipts".into());
    };
    assert_eq!(dispute.payment_id.as_deref(), Some("ch_1"));
    assert_eq!(dispute.net, Money::usd(-2500));
    assert_eq!(refund.payment_id.as_deref(), Some("ch_2"));
    assert_eq!(refund.gross, Money::usd(-500));
    assert_eq!(payment.payment_id.as_deref(), Some("ch_1"));
    assert_eq!(payment.fee, Money::usd(59));
    assert_eq!(
        payment.attribution,
        Some(Attribution {
            app: AppId::new("bear-down")?,
            placement: Placement::Footer
        })
    );

    let second = pollster::block_on(seat.settled(1_764_000_000, first.next.as_deref()))?;
    assert_eq!(second.next, None);
    let [monthly, payout] = second.receipts.as_slice() else {
        return Err("expected two receipts".into());
    };
    assert_eq!(
        monthly.attribution,
        Some(Attribution {
            app: AppId::new("cookbook")?,
            placement: Placement::Banner
        }),
        "a monthly charge reads its attribution through the invoice"
    );
    assert_eq!(payout.kind, ReceiptKind::Payout);
    assert_eq!(payout.net, Money::usd(-900));
    assert_eq!(payout.payment_id, None);

    let requests = canned.sent.borrow();
    assert!(
        requests
            .iter()
            .all(|r| r.method == Method::Get && r.body.is_empty())
    );
    assert_eq!(requests.len(), 3);
    Ok(())
}

#[test]
fn refuses_other_currencies() {
    let body = include_str!("fixtures/balance_page_2.json").replace("\"usd\"", "\"eur\"");
    let Err(error) = pay_stripe::parse_balance_page(&body) else {
        unreachable!("expected an error");
    };
    assert!(error.to_string().contains("which we don't take"));
}
