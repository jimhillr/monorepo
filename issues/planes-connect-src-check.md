---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Add an audit check (a `chores` command, warnings first) that every product-plane and shared-plane CSP `connect-src` (each `_headers` file and CSPs built in code, as in `cahokia/web/src/main.rs`) lists only `'self'` and vendor hosts its project's `docs/cost.toml` or `standards/radar/detectors.toml` [[allow]] names, never one of our own Workers, Pages projects or `*.jimhillr.com` hosts. Today it would flag bear_down and controlled_chaos (the telemetry Worker). It complements the dev-plane name check in [planes-dev-plane-call-check](planes-dev-plane-call-check.md), which shared-plane calls pass. Give it a rule ID in `standards/docs/planes.md`. Found by the [planes actor](../standards/docs/audits/2026-11-29-planes-pattern-drift.md#4-nothing-would-catch-a-new-off-origin-call).
