---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-23
---

Six dinners cannot be cooked on the day a reader opens them, and nothing beside the times says so: Brined Grilled Pork Chops (154, brine 8 to 24 hours), Jerk Chicken (170, 4 hours or overnight), Cuban Mojo Pork (174, 4 hours or overnight), Grilled London Broil (188, 6 hours or overnight), Tandoori Chicken Drumsticks (208, 4 hours or overnight) and Chicken Marbella (273, overnight). `/recipe/188` says "Prep: 10 min, Cook: 16 min". Some headnotes mention it and some do not, and the week's plan never does, so Jim finds out at step 1. Add an optional field to [content-format.md](../docs/content-format.md) (such as `Start Ahead: the night before`), show it with the times on the recipe and in the book, and mark that day in the plan's list ("start Friday night"). Have CI flag a recipe whose steps say "overnight" or wait 4 hours or more without the field. Found by the cookbook actor's live-ux audit: [report](../docs/audits/2026-12-23-cookbook-live-ux.md).
