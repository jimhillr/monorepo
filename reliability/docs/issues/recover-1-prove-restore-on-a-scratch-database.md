---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Recover broken data"
order: 10
added: 2026-12-24
---

First to-do of [reliability decision 0005](../decisions/0005-recover-a-product-whose-data-is-broken.md), once Jim has accepted it. On a scratch database with generated data, prove what the decision's Context says about the database: a point-in-time restore is in place and returns a bookmark that undoes it; the history from before a restore is still reachable after it; an export loads into a new database with the same row counts; how long export, load and restore take at 10 MB, 100 MB and 1 GB. Write the answers and the exact commands into the [runbook](../runbooks/recover-broken-data.md), and fix the decision where a claim proved wrong. It can share the throwaway Worker of [deploy's spike](../../../deploy/issues/three-d-10-prove-versions-on-a-worker.md). Done when steps 2 and 3 of the runbook hold commands that were run.
