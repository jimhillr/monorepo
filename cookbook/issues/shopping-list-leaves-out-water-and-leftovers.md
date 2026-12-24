---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-23
---

The week's shopping list asks you to buy tap water and the week's own leftovers. Week 52 on cookbook.jimhillr.com (2026-12-23) lists "10 1/2 cups water" under Pantry, "1 leftover ham bone" and "2 cups cooked ham" under Meat and seafood next to the spiral ham they come from. 34 ingredient lines across `content/` are plain water (`core/src/shopping/aisle.rs` files "water" under pantry). COOK-003 says the list sends you to the shop for the right amounts. Leave plain water off the list (keep it with the staples or drop it; keep coconut water and the like), and leave off ingredients a recipe marks as leftover or cooked from earlier in the same week, with a cargo test on week 52 tagged to COOK-003. See the [requirements-reality audit](../docs/audits/2026-12-23-cookbook-requirements-reality.md).
