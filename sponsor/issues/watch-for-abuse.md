---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Sponsorship portal / Phase 2: the portal"
order: 47
added: 2026-12-12
---

Catch and alert on malicious use of the portal before the live key (Jim, 2026-12-09; PH-402; [threat.md](../docs/threat.md) R4). Through operate's watchdog and paging ([operate decision 0002](../../operate/docs/decisions/0002-observability.md); needs [operate-phase-1-watchdog-worker.md](../../operate/docs/issues/operate-phase-1-watchdog-worker.md) and phase 2 first): count `/go` answers by status in Analytics Engine (no identifier), and alert on a burst of 429s or 400s, on checkouts far above the 7-day normal (card testing), and on any 502 (a key or Stripe error). Stripe's side (failed payments, `radar.early_fraud_warning`, disputes) needs either the money run's read key ([cost issue](../../cost/issues/sponsor-portal-phase-2-attributed-revenue.md), which also builds the dispute breaker) or a webhook endpoint with its own signing secret; pick the one with fewer secrets and write why in the PR. Test each alert with a synthetic event, never by loading the deployed Worker (PERF-201). $0 on the free plans.
