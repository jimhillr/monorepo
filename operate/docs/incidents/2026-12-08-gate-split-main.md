# The gate landed a change on GitLab that GitHub declined, and merges stopped (2026-12-08)

- Status: mitigated. GitHub caught up at 14:06 UTC once the gate App had the Workflows permission; both mains match and the queue landed by 14:08. Resolved when the follow-ups below land.
- Severity: SEV2. Delivery stopped on every forge; no end user affected.
- Opened: 2026-12-08 13:30 UTC, by the thread "Make the merge gate land within 60 seconds", after Jim asked why the approved [#1299](https://github.com/jimhillr/monorepo/pull/1299) hadn't landed. The split began at 13:11:30 UTC.
- Resolved: not yet
- Commander: "Make the merge gate land within 60 seconds"
- Systems: the merger Worker and its coordinator (`jimhillr-forge-merger`, [forge decision 0007](../../../forge/docs/decisions/0007-gate-pushes-to-both-forges.md)), GitHub main and its `Default` ruleset, GitLab main

## Summary

Two gate faults, one after the other. At 13:09 UTC the gate refused [#1299](https://github.com/jimhillr/monorepo/pull/1299) as a conflict it didn't have: the branch had merged main in, and the gate's merge base was the old fork point. At 13:11 UTC it landed Dependabot's [#1193](https://github.com/jimhillr/monorepo/pull/1193) as `e6499ec3`: GitLab took it and GitHub declined it ("push declined due to repository rule violations"). The gate counted the change landed, closed #1193, and from then on only tried to catch GitHub up, about 20 times a minute, so nothing else could land.

## Impact

- **End users:** none. Deploys run from GitHub main, which stayed at `3aed2f19` (#1297).
- **Delivery:** no landing from 13:11:30 UTC (measured, coordinator log). #1299, approved 13:07:49, waits.
- **Main:** GitLab main is `e6499ec3` (#1193), GitHub main `3aed2f19`. The ledger names `e6499ec3`.
- **Money:** $0.
- **Jim's time:** noticed #1299 waiting; asked to read GitHub's rule insights for the declined push.

## Timeline

All times UTC, 2026-12-08, from the coordinator's Workers logs.

| Time | What happened |
| --- | --- |
| 13:01:23 | Lease 350 lands #1297 on both forges as `3aed2f19`. |
| 13:07:49 | Jim approves #1299 (checks green since 08:22). |
| 13:09:21 | Lease 351 for #1299 fails: "this branch and main both changed .github/workflows/mise-projects.yml since 845fdb25". The true merge base is `f547f592` (#1303), which already has that change. No note on the PR. |
| 13:11:25 | Lease 352 lands #1193 (`137eab3b`). GitHub declines main ("push declined due to repository rule violations"); GitLab takes it as `e6499ec3`. |
| 13:11:31 on | Catch-up leases 353 onward push `e6499ec3` to GitHub every 3 to 4 seconds; each is declined. |
| 13:12:13 | The gate closes #1193 as "landed on both forges". It is on GitLab only. |
| 13:28 | Jim asks why #1299 hasn't landed. |
| 13:33 | This record's thread tells Jim the two faults; opens [#1325](https://github.com/jimhillr/monorepo/pull/1325) at 13:44. |
| 13:47 | Jim approves #1325; break-glass deploy [run 48074029264](https://github.com/jimhillr/monorepo/actions/runs/48074029264), live 13:53:58. |
| 13:54:14 | The merger logs GitHub's reason (missing `workflows` permission) and waits a minute between catch-ups. |
| 14:01 | Jim grants the jimhillr-gate App Workflows write and re-approves #1325; second break-glass deploy [run 48076742199](https://github.com/jimhillr/monorepo/actions/runs/48076742199). |
| 14:06:15 | GitHub takes `e6499ec3`; both mains match. Leases 591 to 603 land the queue, #1299 included, by 14:07:34. |

## Root cause

1. Why didn't #1299 land? The gate failed its lease as a conflict (measured).
2. Why a conflict? `merge_base` took the nearest shared commit by distance. The branch merged main through a side branch, so the old fork point `845fdb25` and the merged main `f547f592` were both three steps away, and the fork point came first (measured: reproduced against #1299's history).
3. Why did nothing else land? The coordinator's ledger moved to `e6499ec3`, which GitHub declines, and a forge behind the ledger is caught up before anything else lands (measured).
4. Why did the ledger move? The landing pushed to each forge in turn and counted any forge that took it; a forge that declines by its rules was treated like one that is down (measured, `land_glue.rs`).
5. Why did GitHub decline it? #1193 changes `.github/workflows/`, and GitHub refuses an App push that does so without the `workflows` permission: "GH013 ... refusing to allow a GitHub App to create or update workflow `.github/workflows/mise-projects.yml` without `workflows` permission" (measured, 13:54 UTC, from the side-band messages the break-glass build logs). The gate App was created with Contents write only, and its push token asks only for that. Why #1302, which also changed `mise-projects.yml`, landed at 12:59 is not known yet.

## Fixes

- [This PR's merger change](../../../forge/merger/README.md): the merge base is the newest shared commit, as `git merge-base` picks, and older conflict refusals get one more try; GitHub is pushed first and a declined push lands on no forge; the push asks for `side-band-64k`, so the log names GitHub's rule; a catch-up that reaches no forge waits a minute before the next.

## Follow-ups

- Recover main: Jim grants the jimhillr-gate App "Workflows: write" and the merger asks for it (catch-up resumes and #1299 lands), or GitLab main is rewound to `3aed2f19` and #1193 reopened ([gate-refused-main-recovery](../../../forge/issues/gate-refused-main-recovery.md)).
- Page Jim when the gate is broken for 30 minutes (Jim, 13:54 UTC): the merger now pages from inside ("Paging when the gate is broken" in the [merger README](../../../forge/merger/README.md)); the outside check is [operate-page-gate-broken-30-min](../issues/operate-page-gate-broken-30-min.md).
- Tell the author when a lease fails for a change (a comment on the PR), as the gate already does for a stop.
- Webhook-driven landing for the 60-second target ([gate latency](../../../forge/docs/research/2026-12-gate-latency.md)).
