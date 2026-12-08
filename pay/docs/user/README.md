# pay: user guide

## Who it's for

Developers of our apps and services who need to take a payment: today the
sponsorship portal, later an API's HTTP 402 answer or Bogan's cart. People
who sponsor an app never see this library; they see the portal and
Stripe's own checkout page.

## Getting started

Add the crates by path from your project's `Cargo.toml`:

```toml
pay_core = { path = "../pay/core" }
pay_stripe = { path = "../pay/stripe" }
```

Implement `pay_core::Transport` once for your runtime (in a Worker, with
`worker::Fetch`), then make a seat with the key your job is allowed to
hold:

```rust,ignore
let seat = pay_stripe::StripeSeat::new(SecretKey::new(key), transport, version);
```

## How to ...

- **Start a sponsorship checkout.** Build a `CheckoutRequest` with
  `CheckoutRequest::new(attribution, Money::usd(cents), Cadence::Once or
  Cadence::Monthly, "Sponsor <App>", (success_url, cancel_url),
  Limits::default())`. It refuses amounts under $5 or over $1,000 and
  non-https URLs. Call `seat.create_checkout(&request)` and redirect to the
  returned `url`.
- **Read where a link came from.** `Placement::from_tag(query.get("from"))`
  never fails: no tag is `direct`, an unknown one is `other`.
- **Read settled money for the ledger.** Call `seat.settled(since, None)`
  and keep passing the page's `next` until it is `None`. Each `Receipt`
  has gross, fee and net in cents, and either its attribution (payments)
  or the `payment_id` it reverses (refunds and disputes).
- **Test without a vendor.** Use `FakeSeat`, which settles every checkout
  at once with Stripe's US card fee.

## Getting help

Ask in the project's Claude thread, or open an issue file in
[`cost/issues/`](../../../cost/issues/) with the epic "Sponsorship
portal".
