---
kind: fix
priority: priority
tags: [agent-generated]
epic: Incident 2026-12-05 auto-merge-bypassed-gate
order: 50
added: 2026-12-05
---

Incident: [2026-12-05 auto-merge bypassed the gate](../../operate/docs/incidents/2026-12-05-auto-merge-bypassed-gate.md). Plan: [break-glass DR plan](../../reliability/docs/plans/2026-12-break-glass-dr.md).

AGENTS.md says live deploys come only from commits on main, apart from a documented break-glass procedure. Twice a merger fix was deployed from a PR branch by a manual run of push-main: #1095 (run https://github.com/jimhillr/monorepo/actions/runs/46684669393) and #1131 (run https://github.com/jimhillr/monorepo/actions/runs/47488452114).

Push-main now has a `guard` job (`chores deploy-ref`): a ref not on main is refused unless `break_glass` is set with a reason and a PR whose head is that commit, approved by Jim (only his approval counts), and the job summary records it ([procedure 3](../../reliability/docs/runbooks/break-glass-deploy-unlanded-commit.md)). The branch-dispatch hole is closed by the main-only `production` environment that holds the deploy token ([runbook](../../standards/docs/runbooks/move-deploy-token-to-production.md), verified 2026-12-13: a run from another branch was refused the `production` environment).

What is left: nothing notices a live commit that never reaches main. Add a daily check that reads each deployed project's live /version.json, compares its commit with main, and opens a FIX issue (or fails a scheduled run that the evals triage reports) for any commit not on main for more than a day, naming the break-glass run that put it there.

Done when a live commit off main for a day shows up as an issue without anyone looking.
