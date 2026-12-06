---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Tracing accuracy
order: 60
added: 2026-12-05
---

Add the `tracing-check` mode with the choices `points` (default), `curves` and `compare` ([the tracing accuracy plan](../docs/plans/2026-12-tracing-accuracy.md), design section 4). The `curves` check is built and scored (`webapp/src/tracing_check/curves.rs`) but compiled only for tests: drop the `#[cfg(test)]` on its modules in `tracing_check/mod.rs` when wiring it in, and say in the PR what it adds to the release download. Declare it in one place, shaped like decision 0018's modes (key, plain name and description, choices, default), and read it through one function so a later move to Blue Eel's management app changes only that function. Until then it is set on the device: a link with `?modes` shows a Check picker in the settings panel, saved under the Student name like Technique; without the link the panel is unchanged (SPRK-010). `compare` lets today's check decide and shows a panel under the canvas with both verdicts, each judgement's measure and its reason. Nothing is sent anywhere (SPRK-006: extend the privacy Playwright test to cover every choice). Add the user guide section 'How to compare the two checks' for domain experts, and Playwright tests for the link, the picker and the panel. Jim chose the on-device switch first (2026-12-05, the plan's question 1).
