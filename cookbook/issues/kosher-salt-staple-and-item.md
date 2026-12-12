---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-12
---

Week 50's plan lists "Kosher salt" under Kitchen Staples and also "8 teaspoons kosher salt" on the shopping list, so one item shows twice. The plan's `## Staples` names it, but `core::shopping` doesn't treat kosher salt as a staple, and `test_every_plan_shows_its_staples_once` compares whole lines ("Kosher salt" against "8 teaspoons kosher salt") so it doesn't catch it. Match a plan staple to shopping-list items by name, move the amount into Kitchen Staples, and make the test compare names. Found while marking placeholder recipes.
