---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Exact clinching
order: 50
blocked_by: [bear_down/issues/exact-4-which-games-matter-and-how.md]
added: 2026-12-26
---

Point 10 of [decision 0026](../docs/decisions/0026-clinching-answers-carry-proofs.md), which changes [0005](../docs/decisions/0005-tiebreakers.md) for real standings. Add the points steps the data supports to the standings code (the points rankings among conference teams and among all teams, then net points), checked against seasons where a tie got that far or against built cases if none did. A finish that reaches them while a game that feeds the tie is not final is Open, and the page says "would come down to points". Net touchdowns and the coin toss stay Open. Count the answers that are "open only on points" by week. This changes `bear_down/core`, so it lands once, outside game hours, and starts one odds computation.
