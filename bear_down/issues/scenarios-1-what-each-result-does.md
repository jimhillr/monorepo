---
kind: todo
priority: priority
tags: [agent-generated]
epic: Rooting by scenarios
order: 10
added: 2026-12-26
---

Points 1, 2 and 5 of [decision 0025](../docs/decisions/0025-a-scenario-for-every-magic-number.md). In the `bear_down/clinch` crate that `exact-1` makes ([decision 0026](../docs/decisions/0026-clinching-answers-carry-proofs.md), point 8), work each scenario's ledger out again for every game left this week with each result fixed, compare the ledgers in the decision's order, and write `clinch.moves` into `rooting.json` (keep `helps` for one release; update [rooting-json.md](../docs/rooting-json.md)). First measure the time for all 32 teams on the slowest week in the tests and set a limit: only games with a team in a scenario's ledger need working out. The pick on Picks and Schedule follows a move the way it follows a help today, so this alone adds the cases the decision lists (two rivals, the team's own game, a settled tiebreaker, a three-way tie). Run 0024's check on random finishes again with each result fixed, and the "same answer a week later" check. A tie is a result like the other two (Jim, 2026-12-27: "Is a tie in the vikings commanders game ideal"): the search already splits every game three ways, so each game gets three ledgers, and the words say when a tie does as much as the result rooted for. Named test on the 2026 snapshot: a tie in Commanders at Vikings and a Bears win over the Lions clinch the division, as a Vikings loss and that win do, and a Vikings win and that win do not. Not in `bear_down/core`.
