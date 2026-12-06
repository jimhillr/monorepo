---
kind: todo
priority: backlog
tags: [agent-generated]
epic: CI minutes
order: 80
added: 2026-12-06
---

Remove the steps that wait on something else: the post-deploy `version.json` check in mise-projects.yml sleeps up to 12 x 10 s (and is inline Python, against QUAL-408), and gate-land.yml polls every 5 minutes for a lease. Have the gate dispatch gate-land when it hands out a lease, and confirm a deploy's live version from wrangler's output or from a Worker after the job ends ([CI minutes](../research/2026-12-ci-minutes.md)).
