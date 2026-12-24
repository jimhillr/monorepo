# pay

Shared-plane payment libraries for the sponsorship portal
([cost decision 0001](../cost/docs/decisions/0001-sponsorship-portal-and-payments.md),
[plan](../cost/docs/plans/2026-12-sponsorship-portal.md)). Plane `shared`,
kind `library`.

| Crate | What it is |
| --- | --- |
| [`pay_core`](core/) | The `Seat` port, `Money` in integer cents, `Attribution { app, placement }` with a closed `Placement` list, validated `CheckoutRequest`, settled `Receipt`s, a `Transport` the caller implements, and `FakeSeat` for tests. No I/O. |
| [`pay_gate`](gate/) | Who may call a product API ([cost decision 0005](../cost/docs/decisions/0005-product-api-access-and-endpoint-revenue.md)): the site pass, `v1.<payload>.<tag>` with an HMAC-SHA-256 tag and a 15-minute expiry, good only for the client (IPv4 address or IPv6 /64) that got it, checked against the current and previous key in constant time; the per-client limits (reads a minute and a day, passes an hour, set by each product), counted in memory under a daily random salt with no address kept ([cost decision 0006](../cost/docs/decisions/0006-site-only-apis-bounded-per-client.md)); the Turnstile `siteverify` body and the checks on its answer (success, the site's hostname, the `api-pass` action); the `site_only` 403 body. No I/O: the caller's Worker brings the clock, the random bytes and the fetch. Bear Down's live Worker is the first user; `feedback_worker` and the telemetry Worker count senders by the same client. |
| [`pay_stripe`](stripe/) | The Stripe seat: creates a hosted Checkout Session with the attribution on the session, the payment and the subscription, and reads settled balance transactions (gross, fee, net) with their attribution. A thin hand-written client, pinned to Stripe API version 2024-06-20; no SDK, no JavaScript. |

All three build for `wasm32-unknown-unknown`, so a Worker can use them,
and none depends on a runtime: requests go through the caller's
`Transport` (the Worker `fetch` in the portal, canned fixtures in tests),
or the caller makes them itself (`pay_gate`).

## Develop

```bash
mise run ci     # fmt, clippy (host and wasm32), build, tests
mise run test   # tests only
```

The Stripe tests answer from hand-written fixtures in
[`stripe/tests/fixtures/`](stripe/tests/fixtures/), shaped like Stripe's
documented responses. Replace them with recorded test-mode responses once
`STRIPE_PORTAL_TEST_KEY` exists
([runbook](../standards/docs/runbooks/make-stripe-restricted-keys.md)).

## Keys

The libraries never read a secret themselves: the caller passes a
`SecretKey`, which can't be printed. Which key does what is in the
[restricted keys runbook](../standards/docs/runbooks/make-stripe-restricted-keys.md).
Nothing here can refund or pay out; refunds are Jim's own clicks.

## Next

Polar and BTCPay seats (phase 4) and the `pay402` crate (phase 5) join
this workspace; the portal Worker itself is the `sponsor` project (phase
2). Issues: [cost/issues/](../cost/issues/) (epic "Sponsorship portal").
