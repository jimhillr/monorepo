---
kind: todo
priority: priority
tags: [agent-generated]
epic: Incident 2026-12-08 gate-split-main
order: 20
added: 2026-12-08
---

Jim, 2026-12-08: an approved, green pull request should land within 60 seconds. Today the coordinator notices an approval or a finished `CI result` only on its next GitHub read (odd minutes, fresh updates first), so a ready change waits up to about 2 minutes before its lease, and landing takes seconds after that ([gate latency](../docs/research/2026-12-gate-latency.md)). Add a GitHub webhook (`pull_request_review`, `check_suite`/`check_run` completed, `pull_request` synchronize) to the merger Worker, verified by its HMAC secret, that triggers an immediate read of just that pull request and sets the Durable Object's alarm. The minute cron stays as the backstop. Needs a webhook secret Jim sets (a settings entry and runbook) and the App's webhook URL, so it is planned with Jim before building.
