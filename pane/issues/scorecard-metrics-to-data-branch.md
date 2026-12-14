---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Scorecards / Phase 5: metrics into git"
order: 50
added: 2026-12-14
---

Once forge decision 0009 has made the repository private on every forge, move scorecard metrics from the job engine's Durable Object into the run records on its data branch and make the Durable Object a cache rebuilt from them ([pane decision 0002](../docs/decisions/0002-scorecards.md) point 3). Not before: while the repository is public, values in git would be public.
