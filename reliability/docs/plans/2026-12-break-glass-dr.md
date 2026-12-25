# Break-glass disaster recovery plan: the gate, main and deploys

- Status: proposed, 2026-12-05
- Asked by: Jim, 2026-12-01 ("close gap that let #1095 deploy live without merging to main" and "documented BREAK-GLASS procedures in the reliability DR plan"), then the [2026-12-05 gate stop](../../../operate/docs/incidents/2026-12-05-auto-merge-bypassed-gate.md), which needed a second improvised break-glass ([#1131](https://github.com/jimhillr/monorepo/pull/1131)).
- Closes: [operate-break-glass-dr-plan](../../../operate/docs/issues/operate-break-glass-dr-plan.md) once accepted and drilled. The deploy guard in the same PR is the first half of [deploy-only-main-shas](../../../deploy/issues/deploy-only-main-shas.md).
- Owner: reliability (recovery targets and drills, [decision 0001](../decisions/0001-reliability-domain.md)); operate runs the incidents; forge owns the gate; deploy owns Push Main CI/CD.

## Goal

The rule is: **only commits on main go live, and only the gate writes main.** Twice now we broke it on purpose to recover the gate, each time worked out live in a thread at night. This plan lists every failure of the gate, main and deploys that has, or could have, a break-glass way out, and gives each one a written procedure that says who may use it, when, the exact steps, the record it leaves, and how we get back to normal. A procedure not on this list is not break-glass; it is an incident to ask Jim about.

Data restores (D1, R2, backups) are the [backups](../../../backups/README.md) project's and are not repeated here. Rolling a Cloudflare service back to an earlier version is in the [deploy break-glass runbook](../../../deploy/docs/runbooks/break-glass-deploy.md); a rollback runs code that was on main, so it doesn't break the rule.

## Rules for every break-glass

1. **Jim decides, and only Jim** (Jim, 2026-12-05: "Only me"). An agent may carry out the steps, never start one on its own say. A break-glass deploy needs Jim's own approval on the exact commit; no other person's counts.
2. **Inside an incident.** Each use is part of an incident record ([operate decision 0001](../../../operate/docs/decisions/0001-incident-process.md)), with the run link and SHAs in the timeline.
3. **Smallest step.** Prefer, in order: wait for a self-clearing stop, roll back to a version from main, adopt, fix forward from a PR, rewind main.
4. **Enforced, not trusted.** Where a tool can check the rule, it does: Push Main CI/CD refuses a commit not on main unless the run is an approved break-glass (`chores deploy-ref`, this PR).
5. **Back to normal is part of the procedure.** It ends when the commit is on main through the gate, both forges' mains are equal, the live `/version.json` names a commit on main, and any temporary setting is gone.

## Procedures

| # | Failure | Runbook | Who | Rehearsed |
| --- | --- | --- | --- | --- |
| 1 | The gate is stopped (a main it never landed) and can't clear itself | [break-glass-gate-stopped](../runbooks/break-glass-gate-stopped.md) | Jim chooses, commander acts | Live, 2026-12-05 (#1131); not drilled |
| 2 | The gate or merger is broken, and its fix can't land | [break-glass-gate-fix-cannot-land](../runbooks/break-glass-gate-fix-cannot-land.md) | Jim approves, commander acts | Live, 2026-12-01 (#1095); not drilled |
| 3 | A deploy must go out from a commit not yet on main | [break-glass-deploy-unlanded-commit](../runbooks/break-glass-deploy-unlanded-commit.md) | Jim only approves, agent runs | Twice live, before the guard; not drilled |
| 4 | Main must be rewound, or a forge's main repaired by hand | [break-glass-repair-main](../runbooks/break-glass-repair-main.md) | Jim only | Never |
| 5 | One forge is down | [break-glass-one-forge-down](../runbooks/break-glass-one-forge-down.md) | Commander | [Drill 0001](../drills/0001-gitlab-outage.md) designed, not run |
| 6 | Every admin of an app has lost their account | [break-glass-admin](../../../auth_sdk/docs/runbooks/break-glass-admin.md) | Jim approves, agent writes the migration | Never on a live app; the migration is tested in auth_sdk/authz |

```mermaid
flowchart TD
  S[Merges or deploys stopped] --> Q1{Forge reachable?}
  Q1 -- no --> P5[5: one forge down]
  Q1 -- yes --> Q2{Gate stopped on an unknown main?}
  Q2 -- yes --> Q3{Keep that commit?}
  Q3 -- yes --> P1[1: adopt it]
  Q3 -- no --> P4[4: rewind main, Jim only]
  Q2 -- no --> Q4{Merger broken?}
  Q4 -- yes --> R[Roll back to last good version]
  R -- still broken --> P2[2: fix forward]
  P1 --> P3[3: deploy the approved PR head]
  P2 --> P3
```

## What this PR closes, and what stays open

- **Closed:** Push Main CI/CD deployed any `ref` (the #1095 and #1131 gap). It now has a `guard` job: a hand-run deploy of a commit not on main is refused unless `break_glass` is set with a reason and a PR whose head is that commit, approved by Jim (`jimhillr`). A run from a branch other than main is refused. The job summary is the record.
- **Closed (2026-12-13):** a run from another branch uses that branch's workflow file and could leave the guard out, so the deploy token is a secret of the `production` environment (and `infra`), which only main may use, set in infra's github stack ([runbook](../../../standards/docs/runbooks/move-deploy-token-to-production.md)). A break-glass or rollback run still starts from main, so it keeps the token and the guard decides. The daily check that every live `/version.json` names a commit on main stays in [deploy-only-main-shas](../../../deploy/issues/deploy-only-main-shas.md). A standing way to clear a stop without a deploy, which would retire procedure 1's deploy step, is [forge-gate-clear-stop](../../../forge/docs/issues/forge-gate-clear-stop.md).

## Drills

Each procedure is walked once in a sandbox before this plan is called done, in the quarterly drill ([operate decision 0001](../../../operate/docs/decisions/0001-incident-process.md)): 1, 2 and 4 against a sandbox merger and a pair of throwaway repositories; 3 with a sandbox project (the guard must refuse a PR ref with no `break_glass`, and accept an approved one); 5 by drill 0001.

## Cost at scale

| Scale | Projects | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | about 30 | $0. The guard is one extra job on hand-run deploys only (about 1 to 2 Actions minutes each, a few a month). | None near: GitHub Actions minutes on a public repo | This PR; one drill thread per procedure, about 5 thread-hours a quarter |
| 5x | about 150 | $0. Same, a few more rollbacks a month. | None near | Same; the procedures don't grow with projects |
| 100x | about 3,000 | $0 for the procedures. Rollbacks would be daily, each one guard job, still within free minutes. | Jim as the only approver of break-glass; needs a second person, not money | A second approver role and handover rules, one more PR |

## Downsides

- A real emergency is slower by one approval and one guard job (about 2 minutes). That is the point, but it is felt at 3 a.m.
- The guard runs on GitHub Actions; if GitHub is down, so is the guard, and so are deploys (procedure 5 says so).
- Procedure 4 has never been done here and needs Jim's own access. Until it's drilled, it is the least trustworthy.

## Questions for Jim

1. Accept this plan and the five procedures? (Drills follow as issues.)

Answered: only Jim may approve a break-glass (Jim, 2026-12-05 19:36 UTC: "Only me"), so the guard counts only `jimhillr`'s approval.
