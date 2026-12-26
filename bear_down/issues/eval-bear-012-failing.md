---
kind: fix
priority: priority
tags: [agent-generated]
epic: Eval triage
added: 2026-12-26
---

Eval triage: BEAR-012 (A fan can pick any team) is at risk: the product fails it in production. Filed by the daily `evals-triage.yml` run from `verdicts.json` on the `evals-results` branch.

## Reasons

- live-guide-for-another-team failed in cd at 2026-12-26 16:09:35.959343559 UTC

## Latest failing results

- `live-guide-for-another-team` failed in cd at 2026-12-26 16:09 UTC on commit d1f49aac8560: GET https://bear-down.jimhillr.com/teams/KC.json: body (48338 bytes) doesn't contain `"team":"KC"` (attempt 3 of 3) ([evidence](https://github.com/jimhillr/monorepo/actions/runs/51967723656)). Last passed on commit 9c71ca822654 at 2026-12-13 21:04 UTC.

## What to do

Find why the product fails the requirement in production and fix it, adding a test that would have caught it. If a deploy caused it and the fix will take a while, roll the project back first: run Push Main CI/CD by hand at the last good commit above. Close this issue (delete the file) in the PR that makes the verdict green again; if the eval itself is wrong, fix the eval instead and say why.
