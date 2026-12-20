---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

The merger is main's only writer, but its `GET /health` answers `{"status":"ok"}` from a constant. When a cron run fails, `scheduled` only logs `merger run failed` to Workers logs (kept 3 days) and returns, so a lost `MERGE_TOKEN`, a GitLab API change or a run that hits its 40-call cap looks healthy, and nobody notices until approved MRs stop merging. Keep the last run's time, outcome and counts (calls, writes, the MR it acted on) where `fetch` can read them. A one-row SQLite Durable Object like secret management's `BudgetObject` is on Workers Free. Have the health route report `fail` when the last good run is over 15 minutes old, which becomes decision 0002's `/readyz` check `cron:lastRun` and the watchdog's page. Found by the [services audit](../../../standards/docs/audits/2026-11-29-services-pattern-drift.md#5-the-merger-looks-healthy-when-it-has-stopped), finding 5.
