---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Private GitHub / Phase 5: deploys off runners"
order: 50
added: 2026-12-06
---

Release from the deploy Worker, not push-main.yml ([plan](../docs/plans/2026-12-private-github.md), [deploy plan](../../deploy/docs/plans/2026-11-multi-forge-deploys.md)). The trusted run stores each project's built artifact in R2 by SHA; the deploy Worker uploads it through Cloudflare's API under its lease and writes /version.json; OpenTofu runs on our runner under the same lease; pane redeploys the same way. Workers Builds (3,000 free minutes a month) is the second seat for Worker deploys. Done when push-main.yml, nightly-cd.yml and pane-redeploy.yml are deleted (about 1,700 minutes a day).
