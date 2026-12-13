---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-13
---

Rest of phase 1 of the [product API access plan](../../cost/docs/plans/2026-12-product-api-access.md) ([cost decision 0005](../../cost/docs/decisions/0005-product-api-access-and-endpoint-revenue.md)). The [`pay_gate`](../gate/) crate has the site pass (mint and check, two keys, constant-time tag), the Turnstile `siteverify` body and answer checks with a fake answer, and the `site_only` and `pass_unavailable` bodies; Bear Down's live Worker uses it. Still to add, before the first `site-or-402` endpoint: the endpoint registry types (`site`, `site-or-402`, sources, shares) for `docs/api.toml` (phase 2), the shared 402 answer from the [portal plan](../../cost/docs/plans/2026-12-sponsorship-portal.md#one-402-for-every-api) without `free_allowance`, and a fuzz target for `pass::check` in a `fuzz/` crate (FUZZ-001 to FUZZ-003 in the [fuzz standard](../../standards/docs/fuzzing.md); property: a minted pass always checks, and any other input never panics and never checks under a key it wasn't tagged with). $0, about 1 session.
