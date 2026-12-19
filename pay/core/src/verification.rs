//! Kani proofs for the payment port (FV rules in
//! [formal-verification.md](../../../standards/docs/formal-verification.md)).
//! Each harness proves its property for every input up to the stated
//! bound, not just the examples the unit tests pick. Run them with
//! `cargo kani -p pay_core` from `pay/`.

use crate::{AppId, Attribution, Cadence, CheckoutRequest, Limits, Money, Placement};

/// Any ASCII string of at most `N` bytes, written into `buf`.
fn any_ascii<const N: usize>(buf: &mut [u8; N]) -> &str {
    *buf = kani::any();
    let len: usize = kani::any_where(|len| *len <= N);
    let bytes = &buf[..len];
    kani::assume(bytes.is_ascii());
    match core::str::from_utf8(bytes) {
        Ok(text) => text,
        Err(_) => unreachable!("ASCII is always UTF-8"),
    }
}

fn is_slug_byte(b: u8) -> bool {
    b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'
}

/// Proves: `AppId::new`
///
/// Every id it accepts is safe as it is in a URL path, in payment metadata
/// and in a ledger line: 1 to 40 bytes of `a-z`, `0-9` and single inner
/// hyphens, kept unchanged. The bound is 4 bytes, enough for `a--b`; the 40-byte limit is a
/// unit test (`app_ids_are_slugs`).
#[kani::proof]
#[kani::unwind(6)]
#[kani::solver(cadical)]
fn app_id_accepts_only_slugs() {
    let mut buf = [0u8; 4];
    let text = any_ascii(&mut buf);
    if let Ok(id) = AppId::new(text) {
        let bytes = id.as_str().as_bytes();
        assert_eq!(id.as_str(), text);
        assert!((1..=4).contains(&bytes.len()));
        assert!(bytes.iter().all(|b| is_slug_byte(*b)));
        assert!(bytes[0] != b'-' && bytes[bytes.len() - 1] != b'-');
        assert!(bytes.windows(2).all(|pair| pair != b"--"));
    }
}

/// Proves: `CheckoutRequest::new`
///
/// A request a seat receives always has an amount inside the limits and
/// two https return URLs, for every amount in cents, every pair of limits
/// and each kind of return URL.
#[kani::proof]
#[kani::unwind(34)]
fn checkout_requests_stay_inside_the_limits() {
    let limits = Limits {
        min_cents: kani::any(),
        max_cents: kani::any(),
    };
    let amount = Money::usd(kani::any());
    let urls = (any_url(), any_url());
    let attribution = Attribution {
        app: bear_down(),
        placement: Placement::Footer,
    };
    let cadence = if kani::any() {
        Cadence::Once
    } else {
        Cadence::Monthly
    };
    if let Ok(request) = CheckoutRequest::new(attribution, amount, cadence, "Sponsor", urls, limits)
    {
        let cents = request.amount().cents;
        assert!(limits.min_cents <= cents && cents <= limits.max_cents);
        assert!(request.success_url().starts_with("https://"));
        assert!(request.cancel_url().starts_with("https://"));
        assert_eq!(request.amount(), amount);
    }
}

/// One of a few return URLs, https or not. The URL text itself is not what
/// this proof is about, and symbolic strings make it run for minutes.
fn any_url() -> &'static str {
    const URLS: [&str; 4] = [
        "https://sponsor.jimhillr.com/ok",
        "http://sponsor.jimhillr.com/ok",
        "https://",
        "",
    ];
    URLS[kani::any_where(|i: &usize| *i < URLS.len())]
}

fn bear_down() -> AppId {
    match AppId::new("bear-down") {
        Ok(id) => id,
        Err(_) => unreachable!("a valid slug"),
    }
}
