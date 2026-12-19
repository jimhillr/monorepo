---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Formal verification / Phase 2: 5% of every risk-critical crate"
order: 40
added: 2026-12-19
---

Bring `gate` and `stripe` to their 5% floors and finish `core`'s flows ([formal-verification.md](../../standards/docs/formal-verification.md)). `gate`: prove `pass::check` accepts a pass only before its expiry, for its audience and under a known key, and that `origin_is` and `bearer` accept only the site's own origin and the `Bearer` scheme (FV-003). `stripe`: the amounts and attribution it sends match the `CheckoutRequest`. `core`: the attribution reference round trip (`Attribution::from_reference(&a.reference()) == Some(a)`) ran out of memory on 2026-12-19 even split by part, through `format!`, `split_once` and `str::trim` in `Placement::from_tag`; make those byte-level or wait for Kani stubbing, then prove it. HMAC itself is not ours to prove: treat the MAC as given and prove what the code decides from it.
