---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Cued MVP / Phase 5: Safe to open"
order: 130
blocked_by: [cued/issues/mvp-watchlist-and-watched.md]
added: 2026-12-31
---

Make Cued safe to open to anyone with a jimhillr account (Jim, 2026-12-30): limits per account on searches a minute and on rows written a day, a search queue so a burst never passes a title source's limit, and the newest-agreement check before first use ([agreements](../../standards/docs/agreements.md)), which never blocks seeing, exporting or deleting data. Add load evals for search and for ticking a long show, and raise `product_db` budgets only as far as those show is needed, with the cost in the PR.
