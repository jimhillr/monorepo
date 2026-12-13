---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-13
---

Jim, 2026-12-13: "I don't really want runtime checks. Do we have an observability solution in which we could watch for time and keep a metric and set an alarm?" Keep the gate's 60-second landing target ([gate-webhook-landing](gate-webhook-landing.md)) as a metric instead of more webhook logic. When the coordinator lands a change, write one Analytics Engine data point (a dataset bound to `forge/merger`, free on Workers Free) with the forge, PR number, the time it could first land (approved head, out of draft, checks green as the gate saw them) and seconds to the landing commit. The watchdog in [operate decision 0002](../../operate/docs/decisions/0002-observability.md) (built in [operate-phase-1-watchdog-worker](../../operate/docs/issues/operate-phase-1-watchdog-worker.md)) then queries it and alerts through the pager when a landing takes over 60 seconds or the day's median is over 30. The 2026-12-12 sample that started this is in [gate latency](../docs/research/2026-12-gate-latency.md): median 10 s, and #1470 took 124 s because a re-run check, not `CI result`, passed last and the webhook ignored it. Done when the metric is written, the alarm is a watchdog rule, and the gate latency note points at the query.
