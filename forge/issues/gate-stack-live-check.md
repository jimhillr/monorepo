---
kind: todo
priority: priority
tags: [agent-generated]
epic: Stacked pull requests
order: 10
added: 2026-12-08
---

Confirm [decision 0011](../docs/decisions/0011-stacked-pull-requests.md) live once the merger deploys: on the next stack whose PRs Jim approves together, `GET /v1/coordinator` shows the upper change with `waits_for` naming the lower head, the upper PR gets one comment, the lower lands first, and the upper lands next with no push to its branch (same head, no new CI run). Done when one live stack of two or more PRs lands bottom first with no agent re-merge.
