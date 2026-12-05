---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

[Decision 0001](../docs/decisions/0001-web-ui-data-source.md) has no `## Cost at scale` section, which every decision needs ([cost.md](../../cost/docs/cost.md#cost-at-scale-plans-and-decisions)). Its options table counts users (1x, 5x and 100x homer visitors), not projects, and leaves out Claude Code effort; one paragraph covers projects only for option A, not the chosen B. Add the section for option B: Now, 5x and 100x projects (count `ls */docs/cost.toml | wc -l`), money a month ($0), the tightest free limit (the RapidAPI quota, per key, so it doesn't grow with projects but does with visitors; then Workers requests and Durable Object requests, shared by the account), and the Claude effort of the six web UI issues. Keep the users table, which answers a different question. Found by the homer actor's cost-drift audit: [report](../docs/audits/2026-12-05-homer-cost-drift.md).
