---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Private GitHub / Phase 2: cheaper CI"
order: 25
added: 2026-12-06
---

Find and remove CI and CD steps that sit waiting on a runner ([plan](../docs/plans/2026-12-private-github.md), "Design principles for CI and CD" point 4; Jim, 2026-12-06: "evaluate if we have any cicd steps that are just sitting and waiting ... and eliminate those situations by breaking up cicd processes"). Measure idle time per step from the minutes ledger (wall time minus time in the step's own process), then fix the worst first: the /version.json poll in .github/workflows/mise-projects.yml (every 10 s for up to 2 min per deploy) moves to the deploy Worker's Workflow; post-deploy smoke and evals start from an event once /version.json names the commit; small needs: chains fold into one binary call; per-job tool installs go (prebuilt binaries). Done when no step in the ledger spends over 20% of its billed time idle.
