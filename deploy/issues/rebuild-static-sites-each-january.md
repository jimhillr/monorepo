---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Copyright on every site and product"
order: 140
added: 2026-12-28
---

A site built ahead with no script and no Worker shows the copyright year of its last deploy (COPY-103 in [copyright.md](../../standards/docs/copyright.md)). Redeploy each of them once, early on 1 January UTC, from main as it is, as a job on our own [job engine](../../operate/docs/decisions/0003-job-engine.md). A site opts in with a line in its own files, never a shared list. Until the job exists, any deploy in January does it.
