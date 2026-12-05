---
kind: fix
priority: priority
tags: [agent-generated]
epic: Incident 2026-12-05 auto-merge-bypassed-gate
order: 50
added: 2026-12-05
---

Incident: [2026-12-05 auto-merge bypassed the gate](../../../operate/docs/incidents/2026-12-05-auto-merge-bypassed-gate.md).

AGENTS.md says live deploys come only from commits on main, apart from a documented break-glass procedure. Twice now a merger fix was deployed from a PR branch by a manual run of push-main: #1095 (run https://github.com/jimhillr/monorepo/actions/runs/46684669393) and #1131 (run https://github.com/jimhillr/monorepo/actions/runs/47488452114). The workflow accepts any `ref`, so a live service can run a commit that is on no main, and nothing records it or checks that it lands later.

Close the gap in push-main: refuse a `ref` that isn't on main on both forges unless a `break_glass` input is set; with it, require a reason and the approving PR, run `chores deploy record-break-glass`, and open a follow-up that stays open until that commit is on main. A daily check compares each live /version.json commit with main and opens a FIX issue for any commit not on main for more than a day.

Done when a manual run with a PR ref and no break_glass input fails, and a break-glass run leaves a record and a follow-up.
