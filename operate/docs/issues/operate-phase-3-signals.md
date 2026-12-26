---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Operate 0002 / Phase 3: signals"
order: 30
added: 2026-11-28
---

Add the watchdog's other rules ([operate decision 0002](../decisions/0002-observability.md), as amended by [decision 0005](../decisions/0005-three-alarm-levels.md); each starts as a warning): errors per project five times higher after its latest `deploy` event (Analytics Engine), free-tier stops that would hit today, weekly CD, Infra apply and production eval failures, and Cloudflare Notifications (Pages deployment failed and other free ones) through IaC with a webhook to the watchdog's `/notify` route, checked against a secret Infra Mint makes. What watches the watchdog is in [before the first high page](operate-before-the-first-high-page.md).
