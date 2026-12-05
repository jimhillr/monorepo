---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

A plan page lists the staples twice, in different words: **Kitchen Staples** ("Assumed on hand for this week's recipes": Olive oil, Kosher salt, Black pepper, Garlic) and then, inside **Shopping List**, a second **Staples** group ("You may already have these": 14 cloves garlic, 14 tablespoons olive oil, Salt and pepper), seen on `/plan/49` (`web/src/components/plan.rs`). A reader can't tell whether to buy garlic. Show the staples once: either the week's list with the quantities the recipes need, or the shopping list leaving out what the week's staples cover. Keep COOK-003's totals test passing and add one that no item appears in both places. Found by the cookbook actor's live-ux audit: [report](../docs/audits/2026-12-05-cookbook-live-ux.md).
