---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Runway bar / Phase 4: ship health.json"
order: 41
added: 2026-12-23
---

Refresh each product site's `/health.json` once a day from the job engine, with the capacity meters in it. Every deploy already ships a fresh file ([cost/docs/health.md](../../cost/docs/health.md#how-it-reaches-each-site)), but it has two gaps: a site that hasn't deployed for 3 days shows a gray bar, and the file has no capacity meters, so the bar can't warn that an app is near a free limit.

**Not a daily rebuild in GitHub Actions.** Scheduled work runs on the job engine, not in a forge ([decision 0003](../docs/decisions/0003-job-engine.md)), and rebuilding every app each day would fill GitHub's job queue to change one small file.

**Start when** `cost health` runs on the engine after the daily usage and billing checks ([jobs-free-tier-usage](jobs-free-tier-usage.md) moves it there).

1. The engine writes each product's file into that product's own storage. That is a new write permission, so it needs Jim's approval ([iam/AGENTS.md](../../iam/AGENTS.md)).
2. The product's own Worker answers `/health.json` from it, and falls back to the deployed file. The product never calls the engine ([planes](../../standards/docs/planes.md)), and the bar still reads only its own origin (DEG-106).
3. A site on Cloudflare Pages has no Worker to answer with. Move it to a Worker first, or have the [job runner](../job_runner/README.md) redeploy its last release with the new file. Choose per site, starting with those that show the bar (Blue Eel, then Bear Down).
4. Before the meters go public, check that no meter names a vendor or an amount we don't want in public: today they are named like `<vendor>_billed_<period>`.

Done when a site left alone for 4 days still shows its level, and `as_of` in its live `/health.json` is under 26 hours old. [Design](../../design_system/docs/decisions/0004-runway-bar-and-graceful-degradation.md), [plan](../../design_system/docs/plans/2026-12-runway-bar-and-degradation.md).
