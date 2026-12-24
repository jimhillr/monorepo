---
kind: fix
priority: priority
tags: [agent-generated]
epic: "Sponsorship portal / Phase 2: the portal"
order: 46
added: 2026-12-19
---

From the [secrets actor's decision-drift audit](../docs/audits/2026-12-19-secrets-decision-drift.md) (finding 1). [Secrets decision 0003](../../secrets/docs/decisions/0003-declared-secrets-named-by-kind.md) point 5 says a service treats a value starting `jimhillr-unset-` as missing, fails closed on the routes that need it, and has `/readyz` name the unset secret. The portal fails closed on `/go`, but `/readyz` (with `/livez`, `/healthz` and `/startupz`) always answers `200 ok` ([worker_glue.rs](../src/worker_glue.rs)), so a live portal whose Stripe seat is `on` but whose key is missing, a placeholder or not a restricted key looks healthy while every sponsor sees "opens soon". A placeholder is also logged as "not a Stripe restricted key; roll and replace" ([key.rs](../src/key.rs)), which sends a person to roll a key that was never set, and that line is logged on every request, not once. Make `/readyz` answer `503` naming `STRIPE_PORTAL_KEY` (never its value) when `seats.toml` has the Stripe seat `on` and no usable key is set; make `portal_key` treat a `jimhillr-unset-` value as unset with its own log line; keep `/livez` at 200. Tests for each case in `key.rs` and `routes.rs`. Done when the tests pass and the live `/readyz` says ready with the test key. $0.
