---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

A recipe page doesn't say which day it is for or link to its week: `/recipe/339` shows the recipe, its tags (`beverage`, `italian`, `day-339`), and Previous day, Next day and Back to Home (`web/src/components/recipe.rs`). Someone who opens a shared recipe link can't tell it is Wednesday 2 December or get to that week's shopping list, which is what COOK-006 says most visits are for. Add a line with the weekday and date (from `schedule.rs`, the same date the plan shows), a link to its week's plan, and leave the internal `day-N` tag off the page. Found by the cookbook actor's live-ux audit: [report](../docs/audits/2026-12-05-cookbook-live-ux.md).
