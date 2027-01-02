//! Kani proofs for the flow that takes money (FV rules in
//! [formal-verification.md](../../standards/docs/formal-verification.md)).
//! Each holds for every input up to its stated bound. Run them with
//! `cargo kani` from `sponsor/`. The form's text (`go::parse`) and the
//! words on the page are unit tests: they need the string machinery that
//! Kani runs out of memory on.

use pay_core::{AppId, Cadence, Limits, Money, Placement};

use crate::catalog::{App, Catalog};
use crate::go::{Choice, Go, Typed, pick, read_dollars};

fn any_limits() -> Limits {
    Limits {
        min_cents: kani::any(),
        max_cents: kani::any(),
    }
}

fn app(id: &str) -> App {
    let Ok(id) = AppId::new(id) else {
        unreachable!("a valid slug")
    };
    App {
        id,
        name: String::new(),
        project: String::new(),
        url: String::new(),
        blurb: String::new(),
        theme: String::new(),
        theme_css: None,
    }
}

/// Proves: `read_dollars`
///
/// The cents read are the digits typed: the ones before the point are the
/// dollars and the ones after it the cents, with nothing else accepted.
/// Bound: 6 bytes, enough for `100.50`; longer amounts are unit tests.
#[kani::proof]
#[kani::unwind(8)]
fn typed_dollars_are_read_as_typed() {
    let buf: [u8; 6] = kani::any();
    let len: usize = kani::any_where(|len| *len <= 6);
    let text = &buf[..len];
    let Some(cents) = read_dollars(text) else {
        return;
    };
    let point = text.iter().position(|b| *b == b'.').unwrap_or(len);
    assert!(point > 0);
    let mut dollars = 0;
    for byte in &text[..point] {
        assert!(byte.is_ascii_digit());
        dollars = dollars * 10 + i64::from(byte - b'0');
    }
    let decimals = text.get(point + 1..).unwrap_or(&[]);
    assert!(decimals.len() <= 2);
    assert!(decimals.iter().all(u8::is_ascii_digit));
    let digit = |at: usize| decimals.get(at).map_or(0, |b| i64::from(b - b'0'));
    assert_eq!(cents, dollars * 100 + digit(0) * 10 + digit(1));
}

/// Proves: `pick`
///
/// An accepted amount is the one the person picked or typed and is inside
/// the limits; a preset with a different amount typed beside it is never
/// accepted. Every amount and every pair of limits, no bound.
#[kani::proof]
fn the_amount_is_the_one_asked_for_and_inside_the_limits() {
    let limits = any_limits();
    let amount = match kani::any_where(|n: &u8| *n < 3) {
        0 => None,
        1 => Some(Choice::Other),
        _ => Some(Choice::Preset(kani::any())),
    };
    let typed = match kani::any_where(|n: &u8| *n < 3) {
        0 => Typed::Nothing,
        1 => Typed::Unreadable,
        _ => Typed::Cents(kani::any()),
    };
    if let Ok(cents) = pick(amount, typed, limits) {
        assert!(limits.min_cents <= cents && cents <= limits.max_cents);
        match amount {
            Some(Choice::Preset(preset)) => {
                assert_eq!(cents, preset);
                assert!(typed == Typed::Nothing || typed == Typed::Cents(preset));
            }
            Some(Choice::Other) => assert_eq!(typed, Typed::Cents(cents)),
            None => unreachable!("nothing was picked"),
        }
    }
}

/// Proves: `Catalog::find`
///
/// Whatever id the form sends, the app found is the one in the catalog
/// with exactly that id, and one that is there is always found. Bound: two
/// apps and ids of up to 3 bytes; the search looks at each app alone.
#[kani::proof]
#[kani::unwind(5)]
fn only_an_app_in_the_catalog_is_found() {
    let catalog = Catalog {
        apps: vec![app("a"), app("a-b")],
    };
    let buf: [u8; 3] = kani::any();
    let len: usize = kani::any_where(|len| *len <= 3);
    kani::assume(buf[..len].is_ascii());
    let Ok(id) = core::str::from_utf8(&buf[..len]) else {
        unreachable!("ASCII is always UTF-8")
    };
    match catalog.find(id) {
        Some(found) => assert_eq!(found.id.as_str(), id),
        None => assert!(id != "a" && id != "a-b"),
    }
}

/// Proves: `Go::request`
///
/// The checkout asked of Stripe has the form's own amount, cadence, app and
/// link, and an amount outside the limits never gets that far. Every amount
/// and every pair of limits; the app and the addresses are examples.
#[kani::proof]
#[kani::unwind(34)]
fn the_checkout_is_what_the_form_said() {
    let limits = any_limits();
    let go = Go {
        app: app("a-b"),
        placement: Placement::Footer,
        amount: Money::usd(kani::any()),
        cadence: if kani::any() {
            Cadence::Once
        } else {
            Cadence::Monthly
        },
    };
    let urls = ("https://s.example/a-b/thanks", "https://s.example/a-b");
    let inside = limits.min_cents <= go.amount.cents && go.amount.cents <= limits.max_cents;
    match go.request("Sponsor", urls, limits) {
        Ok(request) => {
            assert!(inside);
            assert_eq!(request.amount(), go.amount);
            assert_eq!(request.cadence(), go.cadence);
            assert_eq!(request.attribution().app, go.app.id);
            assert_eq!(request.attribution().placement, go.placement);
        }
        Err(_) => assert!(!inside),
    }
}
