---
kind: todo
priority: priority
tags: [agent-generated]
epic: Incident 2026-12-08 gate-split-main
order: 20
added: 2026-12-08
---

Jim, 2026-12-08: an approved, green pull request should land within 60 seconds. The merger has a webhook route (`POST /v1/webhooks/github`, "Webhooks" in [forge/merger/README.md](../merger/README.md)) that reads GitHub as soon as an approval or a green `CI result` arrives; it is off until Jim does [turn-on-gate-webhook](../../issues/human/turn-on-gate-webhook.md). Once it is on, measure approval to landing for a week (the method in [gate latency](../docs/research/2026-12-gate-latency.md)), add the result to that note, and close this when the median is under 60 seconds. If it isn't, the next step is to land from the webhook's own invocation instead of waiting for the alarm.
