---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-13
---

Phase 1 of the [product API access plan](../../cost/docs/plans/2026-12-product-api-access.md) ([cost decision 0005](../../cost/docs/decisions/0005-product-api-access-and-endpoint-revenue.md)). Add a `pay_gate` crate to this workspace, building for `wasm32-unknown-unknown` with no runtime: mint and check the site pass (`v1.<payload>.<tag>`, HMAC-SHA-256, 15-minute expiry, random 128-bit id, two keys for rotation, constant-time compare), a `Turnstile` port (`siteverify` request and answer, hostname and action checks) with a fake, the endpoint registry types (`site`, `site-or-402`, sources, shares) and the `site_only` 403 and shared 402 answers (the 402 body from the [portal plan](../../cost/docs/plans/2026-12-sponsorship-portal.md#one-402-for-every-api), without `free_allowance`). Unit tests for expiry, wrong audience, tampered tag and the previous key; a fuzz target for the pass parser ([fuzz standard](../../standards/docs/fuzzing.md)). Add the pass to the cryptography inventory as post-quantum safe. $0, about 2 sessions.
