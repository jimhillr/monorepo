---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-06
---

The public site shows generated placeholder recipes as if they were real (Jim, 2026-12-06: "This week's menu was not useable"). Until [real-recipes-week-by-week](real-recipes-week-by-week.md) replaces them all, the plan page and the recipe page should say plainly when a recipe is `Status: placeholder` (for example "Not a real recipe yet: this day is still being written") and the plan page should leave placeholders out of the shopping list, with a Playwright test in web/tests/. Draft recipes show as normal. Pairs with the [kitchen-tested mark](kitchen-tested-mark.md).
