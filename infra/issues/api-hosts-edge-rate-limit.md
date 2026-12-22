---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-14
---

Point 14 of the [pass model amendment](../../cost/docs/decisions/0005-product-api-access-and-endpoint-revenue.md#amendment-2026-12-14-every-call-carries-a-pass) to cost decision 0005, accepted by Jim on 2026-12-14: put every product API host on its zone's per-IP rate limiting rule. Today [`limited_hosts`](../src/stacks/rate_limit.rs) is a hand-written list holding only `api.bear-down` (Bear Down's API host since 2026-12-22). Build it from each product's `docs/api.toml` `host` (plus any legacy host still serving), so a new `api.<product>` host can't deploy without the rule, and add a test that every `host` in an `api.toml` is in its zone's rule expression. Keep one rule per zone (the Free plan's limit). $0, about 1 session. Size the rule before adding `api.blue-eel` (sparkhill/docs/api.toml): its learner routes allow 300 calls a minute per IP for a classroom behind one school router (SPK-T9), more than the rule's 20 per 10 seconds.
