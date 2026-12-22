---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Cheapest way to watch
order: 60
added: 2026-12-22
---

Jim, 2026-12-22: "Dont assume a user will buy everything we say to. they are using the information to buy the most economical option.. so most games for [minimum] cost. We should probably add features to help them do that and flex games matter." The guide's plans cover every remaining game. Add a choice for fans who'd rather skip some: for a budget, or for each service left out, the plan that shows the most games and which games it misses, so a fan can see what dropping Peacock or ESPN costs them in games, not just dollars. Flexes matter more there: a cheaper plan with fewer services is likelier to lose a game that moves, so each such plan should carry the flex warnings that `flex_risk` already gives for the plan as bought (`GameRisk::lost`). Design first in the "Cheapest way to watch" plan (docs/plans/2026-12-cheapest-way-to-watch.md): how the page asks (a budget, a slider of services, or a short list of cheaper plans), and how the solver finds the most games for a price (its search covers every game today).
