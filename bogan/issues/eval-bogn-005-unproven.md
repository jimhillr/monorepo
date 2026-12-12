---
kind: todo
priority: priority
tags: [agent-generated]
epic: Eval triage
added: 2026-12-12
---

Eval triage: BOGN-005 (No white-label or copy-cat listings) is a `must` with no production evidence, so its verdict is unknown. Filed by the daily `evals-triage.yml` run from `verdicts.json` on the `evals-results` branch.

## Reasons

- no production-stage results yet

## Latest failing results

- `first-listing-needs-documented-maker` errored in ci at 2026-12-12 02:58 UTC on commit 8e1668f7536d: no test in the cargo report matched `bogn_005_` ([evidence](https://github.com/jimhillr/monorepo/actions/runs/48922095617)). It has never passed in this stage.

## What to do

Add a production-stage eval for it in the project's `evals.toml` (`cd` `http` with a `body_contains` check, a `smoke` Playwright test, or a `human-check`), or make the existing one produce results after a deploy. Format in `standards/docs/evals.md`. Delete this file in the PR that gives it a production verdict.
