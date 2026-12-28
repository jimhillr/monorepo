---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-25
---

Point 5 of [decision 0024](../docs/decisions/0024-rules-first-then-ratings-then-odds.md), after the picks (done). While games are on, lead with what today's scores would settle: the seeding if they hold (there today) and what each game would do to the magic numbers. Then drop the live odds, the "still at stake" percentages and the odds half of **What if**, with the live chance of a game behind them: only what follows from the rules stays ([decision 0028](../docs/decisions/0028-only-what-can-be-checked.md)). Read the numbers from `clinch.moves`, which holds each scenario's ledger after either result (point 6 of [decision 0025](../docs/decisions/0025-a-scenario-for-every-magic-number.md)), so no search runs in the page. Say what each game does on its own; don't add several live games together.
