---
kind: fix
priority: priority
tags: [agent-generated]
epic: Incident 2026-12-08 gate-split-main
order: 5
added: 2026-12-08
---

GitHub declined the gate's push of `e6499ec3` ([#1193](https://github.com/jimhillr/monorepo/pull/1193), Dependabot's jdx/mise-action bump) to main with "push declined due to repository rule violations", while GitLab took it, so GitLab main is ahead of GitHub's and nothing lands ([incident](../../operate/docs/incidents/2026-12-08-gate-split-main.md)). Find the rule (GitHub's rule insights, or the merger's log once it asks for side-band messages), then either let GitHub take `e6499ec3` so the catch-up lands, or rewind GitLab main to `3aed2f19`, adopt it, and reopen #1193. Jim chooses.
