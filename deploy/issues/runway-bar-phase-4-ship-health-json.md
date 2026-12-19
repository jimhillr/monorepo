---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Runway bar / Phase 4: ship health.json"
order: 40
added: 2026-12-13
---

Ship each product's `health.json` (from `cost health`) as a static asset at `/health.json` in every app build, and rebuild and redeploy each adopted app once a day from the head of main so the level is at most a day old; `version.json` keeps naming the deployed commit and adds the health data's `as_of`. A missing file ships nothing and the bar shows `unknown`. Needs runway bar phases 2 and 3. [Decision](../../design_system/docs/decisions/0004-runway-bar-and-graceful-degradation.md), [plan](../../design_system/docs/plans/2026-12-runway-bar-and-degradation.md).
