---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Odds on events / Phase 7: Own compute seat"
order: 70
added: 2026-12-14
---

Design, and keep switched off, Bear Down's own compute seat ([decision 0019](../docs/decisions/0019-odds-computed-on-events-served-by-the-api.md) point 7, seat b): a Cloudflare Container running `bear_down` that the live Worker's `Scoreboard` Durable Object starts when a game goes final, which computes the guides and writes them to D1 (decision 0019 point 3). Start only when one trigger fires: [forge decision 0009](../../forge/docs/decisions/0009-private-github.md) moves CI off forge runners, the repository goes private, or [gameday-reliable-trigger](gameday-reliable-trigger.md) can't get its permission. It needs Workers Paid ($5 a month, Jim's budget call under cost decision 0002) and a D1 write credential the Container gets per run from the broker, declared and approved in pane (iam decision 0001). First write the plan: how the Container writes D1 without a standing token, its row in the [vendor register](../../reliability/docs/vendors.md), and the cost at 5x and 100x (the compute stays about 220 of the 375 included vCPU-minutes a month whatever the fans).
