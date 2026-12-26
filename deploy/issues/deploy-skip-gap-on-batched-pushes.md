---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-05
replaced_by: [forge/issues/deploys-5-every-other-deploy.md]
---

A merged change can silently never deploy. `standards/scripts/deploy-check.sh` skips a project when a newer commit on main affects it (by `affected.sh` from HEAD to main's tip, `# affected-by:` lines included), trusting that commit's own push run to deploy it. But that run decides its projects from its own push range, so it may not include the project: on 2026-12-05 #1172 (b9462f1) [run 47567638856](https://github.com/jimhillr/monorepo/actions/runs/47567638856) skipped bear_down/cloudflare and telemetry with "main moved to 70012f7 ... that commit's run deploys it", but the gate pushed 70012f7 together with 5b293ad, so 70012f7 had no run and 5b293ad's [run 47569531602](https://github.com/jimhillr/monorepo/actions/runs/47569531602) deployed neither. Voting stayed off the live site until a manual `workflow_dispatch` redeploy. Fix: skip only when the run that will deploy the newer commit is known to include the project (for example, decide with the same range and rules as `mise-projects.yml`, or skip only when the newer commit is main's tip and its run lists the project), and add a case to the deploy-check test with two commits pushed at once. Then check whether other projects missed a deploy the same way (each live `/version.json` against the newest main commit that affects it).

Seen again on 2026-12-09 without a batched push: #1359 (d4f928a, the sponsor restyle) [run 48199471641](https://github.com/jimhillr/monorepo/actions/runs/48199471641) skipped sponsor with "main moved to 037cd28c, which changes sponsor; that commit's run deploys it". 037cd28c (#1354) changed only `issues/human/` and a `standards/docs/runbooks/` file, so `affected.sh` counted it for sponsor but the push plan of its own [run 48199611999](https://github.com/jimhillr/monorepo/actions/runs/48199611999) didn't list sponsor, and nothing deployed it. Redeployed by hand from main with the `push-main.yml` `workflow_dispatch` (project `sponsor`), [run 48202817475](https://github.com/jimhillr/monorepo/actions/runs/48202817475). So the fix must make deploy-check and the push plan agree on "affects" in both cases, not only for batched pushes.

Smaller since 2026-12-23 ([retro](../docs/retros/2026-12-23-deploys-that-never-had-a-turn.md)): a run steps aside for a newer commit only while the live version is under 30 minutes old, so both cases above now deploy unless the project was deployed in the last half hour. That window is what is left to close.

Replaced by [deploys from our own runner](../../forge/issues/deploys-5-every-other-deploy.md), which sweep `main` for a missed landing instead of trusting another run.
