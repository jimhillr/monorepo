---
kind: todo
priority: priority
tags: [agent-generated]
epic: Incident 2026-12-08 gate-split-main
order: 20
added: 2026-12-08
---

Jim, 2026-12-08: an approved, green pull request should land within 60 seconds. The merger has a webhook route (`POST /v1/webhooks/github`, "Webhooks" in [forge/merger/README.md](../merger/README.md)) that reads GitHub as soon as an approval or a green `CI result` arrives; Jim turned it on at 22:40 UTC on 2026-12-08. Once it is on, measure approval to landing for a week (the method in [gate latency](../docs/research/2026-12-gate-latency.md)), add the result to that note, and close this when the median is under 60 seconds. If it isn't, the next step is to land from the webhook's own invocation instead of waiting for the alarm.

First sample, 2026-12-09 03:27 to 03:56 UTC, approval to the gate's squash commit on main: #1370 10 s, #1364 11 s, #1372 13 s, #1366 14 s, #1371 68 s (median 13 s).

Second sample, 2026-12-12, #1462 to #1478: median 10 s, 12 of 13 under 60 s; the one outlier (#1470, 124 s) waited for the cron because the webhook ignored a passing check other than `CI result`, a metric and alarm for it are [gate-landing-time-metric](gate-landing-time-metric.md) ("Sample, 2026-12-12" in [gate latency](../docs/research/2026-12-gate-latency.md)). Close this after one more sample on or after 2026-12-16.
