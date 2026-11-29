---
added: 2026-11-28
kind: todo
priority: backlog
tags: [agent-generated]
epic: "forge / Phase 1"
order: 10
---

# Phase 1: a neutral CI environment layer and step summary

Scripts and CLIs read `GITHUB_SHA`, `GITHUB_RUN_ID`, `GITHUB_SERVER_URL`, `GITHUB_REPOSITORY` and `GITHUB_STEP_SUMMARY`, the last in 11 places. Add one helper that maps each host's variables to `CI_SHA`, `CI_RUN_URL`, `CI_REPO` and `CI_SUMMARY`. The summary goes to the step summary where one exists, and otherwise to a `summary.md` job artifact.

Callers: `coverage.sh`, `evals.sh`, `feedback.sh`, `threat-live.sh`, `pr-summary-check.sh`, `mint.sh`, `tofu.sh`, the `evals`, `cost` and `threat` crates, and `controlled_chaos` telemetry.
