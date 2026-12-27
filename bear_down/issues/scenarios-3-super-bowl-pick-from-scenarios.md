---
kind: todo
priority: priority
tags: [agent-generated]
epic: Rooting by scenarios
order: 30
added: 2026-12-26
blocked_by: [bear_down/issues/scenarios-2-check-sides-on-past-seasons.md]
---

Point 4 of [decision 0025](../docs/decisions/0025-a-scenario-for-every-magic-number.md). Make the Super Bowl pick from the scenarios a game counts toward: one side when they agree, and on a split game Jim's order (2026-12-26): the side that helps more scenarios, then the higher goal when it is in reach and the nearer goal stays safe, else the nearer goal. No estimates in the pick. The order itself and `decided_by` are built (`clinch/src/moves.rs`), as is the note on a split game; what is left here is to settle the two lines with the counts from scenarios-2, order Picks as the decision says, and say "Doesn't count toward anything the Bears can clinch" on the rest. Named test, passing since scenarios-1 (Jim, 2026-12-27: "root for commanders or vikings? Because vikings helps us with #1 seed but that is pretty unlikely to happen?"): for the Bears at 12-3, Commanders at Vikings comes out Commanders, since a Vikings loss counts toward the division and the wild-card seeds, with the small note that the No. 1 seed's strength of victory prefers the Vikings. Update BEAR-001, BEAR-004, BEAR-005 and BEAR-024 in [requirements.md](../docs/requirements.md) with their evals, and the [user guide](../docs/user/rooting-guide.md).
