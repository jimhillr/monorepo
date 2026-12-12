---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Sponsorship portal / Phase 2: the portal"
order: 48
added: 2026-12-12
---

Defense in depth for [threat.md](../docs/threat.md) R6: in `src/worker_glue.rs`, answer 502 instead of redirecting when the session url Stripe returns isn't on `https://checkout.stripe.com/`, with a unit test of the check in plain Rust (a new `fn` in `src/go.rs` or `pay_stripe`). Update SPON-T7 in [threat.toml](../docs/threat.toml). $0.
