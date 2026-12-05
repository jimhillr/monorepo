---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

The `plan-page-live` eval (`asset_contains = "Week 1 Plan"`) checks for text the plan page never shows: `web/src/components/plan.rs` renders "Meal Plan for Week {week}", and "Week 1 Plan" is only the title line of `content/week-1.md`, which is embedded in the wasm bundle. So it passes as long as the bundle holds the raw Markdown, even if the plan page broke. `recipe-page-live` has the same shape. Point both at text the page renders, or drop them in favour of the `@smoke` Playwright evals that already open /recipe/1 and /plan/1 in production, and say which in `evals.toml`. See the [requirements-reality audit](../docs/audits/2026-11-29-cookbook-requirements-reality.md).
