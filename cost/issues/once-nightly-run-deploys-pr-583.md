---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Free tiers
order: 10
added: 2026-11-26
---

Once the nightly run deploys every project (PR #583), make the deploy read the job engine's `free-tier-usage` report first and stop on a red row, so a nightly deploy never runs past a budget.
