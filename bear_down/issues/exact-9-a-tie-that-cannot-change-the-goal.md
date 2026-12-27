---
kind: todo
priority: priority
tags: [agent-generated]
epic: Exact clinching
order: 25
blocked_by: [bear_down/issues/exact-2-every-finish-of-a-last-week.md]
added: 2026-12-27
---

Found 2026-12-27 on the Bears' 2 seed row. `reaches` in `bear_down/clinch/src/rules.rs` answers "not settled" whenever a tie the team is in comes down to a step we can't settle, even when the team reaches the goal whichever way that tie goes. On the 2026 snapshot, beating the Lions and one Vikings loss wins the North at 13-4 or better; only the 49ers can finish ahead of a North champion (the best finishes elsewhere are 12 wins or fewer), so the Bears are the 1 or the 2 seed in every finish. But a finish with the Bears and 49ers level at 13-4 goes to strength of victory, counts as unsettled, and keeps "the 2 seed or better" from being proven: the row says "Win out to clinch" and the 2 seed's list of ways asks for a Lions loss it doesn't need. Nothing wrong is published, the answer is only too cautious. Make the judgment of a finish a range: when a tie is unsettled, take the best and the worst seed the team can get over the ways the tie can go (each tied team first), and say the goal is reached when the worst seed reaches it and missed when the best doesn't. The checker's settled leaf uses the same range. Hold it against every finish of a last week ([exact-2](exact-2-every-finish-of-a-last-week.md)): the range always holds the real seed. Named test: on the 2026 snapshot the 2 seed's ways equal the division's ("beat the Lions and any Vikings loss"). Report how many rows on the last five weeks of 2004 to 2026 get a smaller number or a shorter way. This is separate from [exact-3](exact-3-strength-of-victory-and-schedule.md), which settles the tie itself. Not in `bear_down/core`.
