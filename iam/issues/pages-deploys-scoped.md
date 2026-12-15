---
kind: todo
priority: backlog
tags: [agent-generated]
epic: iam / Per-project deploy tokens
order: 40
added: 2026-12-12
---

Project deploy tokens for Pages sites hold account-wide Pages Write, so one site's build can replace another site ([iam decision 0002](../docs/decisions/0002-deploy-token-per-project.md), Consequences). Cloudflare has no per-project Pages scope. Check whether it has one now; if not, plan moving the Pages sites (bear_down, cahokia, controlled_chaos, cookbook, design_system, jimhillr/www, me, sparkhill) to Workers static assets, like pane and sponsor, so each token gets Workers Editor on its own Worker only. A plan with Cost at scale. $0.
