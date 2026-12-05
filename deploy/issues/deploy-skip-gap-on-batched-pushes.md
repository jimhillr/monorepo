---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-05
---

A merged change can silently never deploy. `standards/scripts/deploy-check.sh` skips a project when a newer commit on main affects it (by `affected.sh` from HEAD to main's tip, `# affected-by:` lines included), trusting that commit's own push run to deploy it. But that run decides its projects from its own push range, so it may not include the project: on 2026-12-05 #1172 (b9462f1) [run 47567638856](https://github.com/jimhillr/monorepo/actions/runs/47567638856) skipped bear_down/cloudflare and telemetry with "main moved to 70012f7 ... that commit's run deploys it", but the gate pushed 70012f7 together with 5b293ad, so 70012f7 had no run and 5b293ad's [run 47569531602](https://github.com/jimhillr/monorepo/actions/runs/47569531602) deployed neither. Voting stayed off the live site until a manual `workflow_dispatch` redeploy. Fix: skip only when the run that will deploy the newer commit is known to include the project (for example, decide with the same range and rules as `mise-projects.yml`, or skip only when the newer commit is main's tip and its run lists the project), and add a case to the deploy-check test with two commits pushed at once. Then check whether other projects missed a deploy the same way (each live `/version.json` against the newest main commit that affects it).
