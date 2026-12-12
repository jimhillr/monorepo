---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Holidays / Phase 2: holiday files"
order: 20
added: 2026-12-12
---

Read `content/holidays/<slug>.md` (name, `Date:`, `Priority:`, `Shop ahead:`, intro, `## Recipes` with days relative to the holiday, `## Dates` for table rules) in `data_md`, document it in the [content format](../docs/content-format.md), and let the build accept recipes with no day number because a holiday owns them. Add the test that computes holiday collisions from 2026 to 2075 and fails when colliding holidays share a priority. See the [holiday overrides plan](../docs/plans/2026-12-holiday-overrides.md).
