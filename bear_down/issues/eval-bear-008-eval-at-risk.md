---
kind: todo
priority: priority
tags: [agent-generated]
epic: Eval triage
added: 2026-12-26
---

Eval triage: BEAR-008 (The page says how fresh it is) is at risk because of its evals, not a production failure. Filed by the daily `evals-triage.yml` run from `verdicts.json` on the `evals-results` branch.

## Reasons

- live-info-under-load has no ci results yet
- live-odds-at-forged-pass-under-load has no ci results yet
- live-odds-at-with-a-pass-under-load has no ci results yet
- live-odds-current-forged-pass-under-load has no ci results yet
- live-odds-current-with-a-pass-under-load has no ci results yet
- live-site-odds-forged-pass-under-load has no ci results yet
- live-site-odds-with-a-pass-under-load has no ci results yet
- live-visit-counted-under-load has no ci results yet

## What to do

Fix the eval, not the product: make an erroring eval run, make a flaky one reliable, or get a stale one running again (check the stage that should produce it). If the eval is wrong about the requirement, change it in the project's `evals.toml` and say why. Delete this file in the PR that makes the verdict green.
