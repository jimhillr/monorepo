---
kind: fix
priority: priority
tags: [agent-generated]
epic: Eval triage
added: 2026-12-18
---

Eval triage: BEAR-013 (The cheapest way to watch every game) is at risk: the product fails it in production. Filed by the daily `evals-triage.yml` run from `verdicts.json` on the `evals-results` branch.

## Reasons

- live-watch-games-have-outlets failed in cd at 2026-12-17 18:08:08.418967625 UTC

## Latest failing results

- `live-watch-games-have-outlets` failed in cd at 2026-12-17 18:08 UTC on commit ed7f5cf48ea1: GET https://bear-down.jimhillr.com/watch-freshness.json: body (218 bytes) doesn't contain `"games_without_outlet":[]` (attempt 3 of 3) ([evidence](https://github.com/jimhillr/monorepo/actions/runs/50118856187)). Last passed on commit b767b48baf74 at 2026-12-14 13:43 UTC.

## What to do

Find why the product fails the requirement in production and fix it, adding a test that would have caught it. If a deploy caused it and the fix will take a while, roll the project back first: run Push Main CI/CD by hand at the last good commit above. Close this issue (delete the file) in the PR that makes the verdict green again; if the eval itself is wrong, fix the eval instead and say why.
