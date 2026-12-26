---
kind: todo
priority: priority
tags: [agent-generated]
epic: Eval triage
added: 2026-12-26
---

Eval triage: BEAR-004 (Conflicting effects are named and netted) is at risk because of its evals, not a production failure. Filed by the daily `evals-triage.yml` run from `verdicts.json` on the `evals-results` branch.

## Reasons

- trade-off-says-why-the-pick-stands has no ci results yet

## What to do

Fix the eval, not the product: make an erroring eval run, make a flaky one reliable, or get a stale one running again (check the stage that should produce it). If the eval is wrong about the requirement, change it in the project's `evals.toml` and say why. Delete this file in the PR that makes the verdict green.
