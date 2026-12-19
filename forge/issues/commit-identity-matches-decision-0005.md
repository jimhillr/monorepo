---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

Forge decision [0005](../docs/decisions/0005-machine-identities.md) point 3 says every agent commit is authored and committed as `jimhillr-agt <agt@jimhillr.com>` and every landed commit is committed as `jimhillr-gate <gate@jimhillr.com>`. On main (the last 15 commits up to `c1c737f`, 2026-12-05) the author is `Claude <noreply@anthropic.com>` and the committer `jimhillr-gate <jimhillr-gate@users.noreply.jimhillr.com>`. AGENTS.md ("Agent commits are clearly an agent's") allows `Claude <noreply@anthropic.com>` for local commits, so the decision and the repo rules disagree, and the gate's address differs from both. Ask Jim which identity he wants (the decision's, or today's), then either amend 0005 point 3 and AGENTS.md to match today's practice, or change `forge/commit` and the agents' git config to the decision's strings; keep it to one place that states the identities. See the [audit report](../docs/audits/2026-12-05-operate-decision-drift.md).
