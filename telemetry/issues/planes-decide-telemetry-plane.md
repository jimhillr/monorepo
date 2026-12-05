---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Write a short decision for telemetry under planes rule 1 (`standards/docs/planes.md`): it is a shared-plane service that bear_down and controlled_chaos call from the browser, its schema is bear_down's A/B test, and no decision states the cost, risk or performance reason a shared-plane service needs (decision 0020 rejected routing products through it). Options, each $0: keep it for dev-plane events only (`cli`, `deploy`) and move it to the dev plane; or turn the validation, redaction and rate limit into a library each product runs on its own origin. Update `standards/reviewers.toml`, this README and pane's `api-telemetry-routes` issue with the answer. Needs Jim. Found by the [planes actor](../../standards/docs/audits/2026-11-29-planes-decision-drift.md#4-telemetry-is-a-shared-plane-service-with-no-stated-reason).
