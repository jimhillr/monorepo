---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Deploy, deliver, distribute"
order: 34
added: 2026-12-24
---

Phase 4 of [deploy decision 0005](../../deploy/docs/decisions/0005-safe-to-deliver.md), item 14. Nothing reads server error rates today, and none are split by version. Add one shared piece of code (beside the status crate of [deploy decision 0002](../../deploy/docs/decisions/0002-status-endpoints.md)) that every Worker calls once per response to write an Analytics Engine data point: target, version ID (from the version metadata binding), the route's name (never the path or its values), and the status class; a missing static file counts as its own route name. No request content, no IP address, no user agent; add the dataset to each target's `docs/privacy.toml` and risk files as holding nothing personal, and a test that the written point has only those four fields. Requests marked as ours (`jimhillr-evals`, `x-jimhillr-synthetic`) are counted apart. Add `chores` read of the error rate per version through the Analytics Engine SQL API for the delivery controller and the watchdog. Check the Analytics Engine allowance on Workers Paid first and write it into `standards/radar/limits.toml`; if one point per response doesn't fit at 100x, sum per route per minute before writing. Wire it into telemetry itself and one product Worker; each other Worker is a one-line follow-up. Done when two versions of a sandbox Worker in a split show separate error rates.
