---
added: 2026-11-29
kind: todo
priority: priority
tags: [agent-generated]
epic: "deploy / Status endpoints"
order: 40
---

# Status phase 4: the watchdog probes every target

Decision 0002 point 7. The observability watchdog (standards decision 0023) reads every target's /readyz each 5 minutes and /healthz hourly, plus the third-party services a target's /infoz lists, and pages after two failures in a row or an hour of warn. One cron trigger, about 3,000 Workers requests a day.
