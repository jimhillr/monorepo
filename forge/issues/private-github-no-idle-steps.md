---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Private GitHub / Phase 2: cheaper CI"
order: 25
added: 2026-12-06
---

Find and remove CI and CD steps that sit waiting on a runner ([plan](../docs/plans/2026-12-private-github.md), "Design principles for CI and CD" point 4; Jim, 2026-12-06: "evaluate if we have any cicd steps that are just sitting and waiting ... and eliminate those situations by breaking up cicd processes"). Measure idle time per step from the minutes ledger (wall time minus time in the step's own process), then fix the worst first: the /version.json poll in .github/workflows/mise-projects.yml (every 10 s for up to 2 min per deploy) moves to the deploy Worker's Workflow; post-deploy smoke and evals start from an event once /version.json names the commit; small needs: chains fold into one binary call; per-job tool installs go (prebuilt binaries). Done when no step in the ledger spends over 20% of its billed time idle.

Progress (2026-12-23): the `/version.json` check in `mise-projects.yml` is no longer a 2-minute Python poll. It reads once right after `wrangler deploy` (which returns once the new version serves; `/version.json` is never cached) and backs off over at most 30 seconds, in bash with `curl` and `jq`, so the inline Python goes too. `tofu-state-deploy.yml`'s check backs off over 30 seconds instead of 6 x 10. Still to do, in order: measure idle per step from the ledger (the secret-management `/runs` route has no step times yet), move the check and the post-deploy smoke and evals to an event once a deploy Worker exists, fold small `needs:` chains, and drop per-job tool installs (prebuilt CLIs, its own to-do).
