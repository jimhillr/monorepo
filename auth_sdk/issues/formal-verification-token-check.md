---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Formal verification / Phase 2: 5% of every risk-critical crate"
order: 30
added: 2026-12-19
---

Prove the sign-in flow's decision in `token_check` ([formal-verification.md](../../standards/docs/formal-verification.md) FV-002, FV-003): at least 4 of its 70 non-test functions. First `Unverified::check`: for every `now`, expiry, not-before and leeway, a token is accepted only when it is unexpired within the leeway, its issuer and audience match the policy and it holds the required permission; and `Unverified::verified(false)` never yields a `Verified`. Then `bearer` (only the `Bearer` scheme, no empty token) and `find_key` (only an RS256 key with the asked `kid`). Build claims directly rather than through JSON so `serde_json` stays out of the proof, and keep each harness under 2 minutes.
