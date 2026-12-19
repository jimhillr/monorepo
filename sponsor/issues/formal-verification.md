---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Formal verification / Phase 2: 5% of every risk-critical crate"
order: 50
added: 2026-12-19
---

Bring the sponsorship portal to its 5% floor ([formal-verification.md](../../standards/docs/formal-verification.md) FV-002): at least 2 of its 39 non-test functions on Kani harnesses in `src/verification.rs`, with the `kani` check-cfg added to `Cargo.toml`. Start with the flow that takes money (FV-003): the amount a person picks reaches `CheckoutRequest::new` unchanged and inside the `seats.toml` limits, and the app they pick is one in `apps.toml`, whatever the form sends. Keep the Worker glue out of the proof; prove the pure functions it calls.
