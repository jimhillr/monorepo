---
kind: todo
priority: priority
tags: [agent-generated]
epic: Eval triage
added: 2026-12-26
---

Eval triage: AUTH-009 (Anyone can delete their account from any app, and change their mind for 90 days) is a `must` with no production evidence, so its verdict is unknown. Filed by the daily `evals-triage.yml` run from `verdicts.json` on the `evals-results` branch.

## Reasons

- no production-stage results yet

## What to do

Add a production-stage eval for it in the project's `evals.toml` (`cd` `http` with a `body_contains` check, a `smoke` Playwright test, or a `human-check`), or make the existing one produce results after a deploy. Format in `standards/docs/evals.md`. Delete this file in the PR that gives it a production verdict.
