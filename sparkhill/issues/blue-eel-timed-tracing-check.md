---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

The tap on the check button is Blue Eel's key interaction, but no `@perf` Playwright test times it (PERF-301), and none runs on a slow phone (PERF-302). Measured with Playwright from the tap to "Great job!": 41-47 ms at normal speed and 74-110 ms with 4x CPU throttling, for b and m. Add a `@perf @req:<the speed requirement>` test that marks the tap and the feedback with `performance.mark`, reads the measure, and asserts a budget (for example 150 ms, 300 ms at 4x), plus a two-or-more letter word, whose check costs most ([blue-eel-tracing-check-scales](blue-eel-tracing-check-scales.md)). The requirement is SPRK-013, whose Accept already names the 150 ms and 300 ms budgets; add the test to `e2e/speed.spec.ts` with its own `@eval:` tag and its eval in `evals.toml`, warning until a week after it lands. Evidence: [the perf-budget audit](../docs/audits/2026-11-29-performance-perf-budget.md).
