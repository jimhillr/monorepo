---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Deterministic reviews / Phase 1: facts report command"
order: 10
added: 2026-12-15
---

Add a `review-facts` subcommand (its own module) as [standards decision 0045](../../standards/docs/decisions/0045-deterministic-project-reviews.md) points 1, 2 and 4 describe: for one project (`--project`) or all, write `docs/reviews/facts/<project>.md` and `<project>.json` with the Identity, Activity, Work, Pull requests, Health, Cost, Live, Docs and Last review sections in a fixed order, each fact with its source and the commit read; end with `## Flags` from rules and thresholds in a new `docs/reviews/flags.toml`. Read files through a source trait (a local checkout now, the forge read API for the job in phase 2) so the same code runs in both. Scorecard values come from pane's API when it exists and read "not yet measured" until then; never recompute them. No secret values, no end-user data, no risk-domain values while the repository is public. Done when fixture tests prove the same inputs give byte-identical output and `c review-facts --project chores` runs in a sandbox.
