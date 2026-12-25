---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Deploy, deliver, distribute"
order: 27
added: 2026-12-24
---

Phase 2 of [deploy decision 0005](../docs/decisions/0005-safe-to-deliver.md), items 6 and 8. Depends on [splitting deploy from deliver](three-d-20-split-deploy-from-deliver.md). Let the `cd` stage run against a version that serves 0%: `evals run` takes a version ID and sends `Cloudflare-Workers-Version-Overrides` on every `http` eval request, and `standards/scripts/evals.sh` passes it to Playwright as an extra request header beside `BASE_URL`. Every request keeps the `jimhillr-evals` user agent so telemetry drops it. Record in the results which version answered (from `/version.json` through the override) and fail the run when it isn't the candidate, so a check can never pass against the wrong version. List, per target, the `must` requirements with no `cd` eval in the same output (item 7). Done when a seeded bad version at 0% on a sandbox Worker fails its smoke evals while the plain host still passes.
