---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Biggest threats
order: 20
added: 2026-12-29
---

Step 2 of [a team's biggest threats](../docs/plans/2026-12-biggest-threats.md#what-a-fan-sees): show a team's rivals in one list, biggest threat first, from the rows of step 1 (`bear_down_clinch::swing::rows`, `bear_down threats`). Before [the rows are quick for every team](threats-3-rows-for-every-team-in-ten-minutes.md), work the list out only in the weeks where all 32 teams fit the 10 minutes, and say so on the page in the others. Show Jim a picture first, at phone size, and settle with it where the list goes, how many rivals show before a tap, and the words. He counts vertical space and wants this kind of thing quick and easy. Each row: the rival, its total in points of title chance, a bar in three parts (the 1 seed, the division, a wild card), and this week's game with the side we want. The numbers behind a row are one tap away. Wherever the list shows, it says it is an estimate and not a proof, in the words of `swing::BASIS`, until [the tables are a proof](provable-7-exact-tables-from-week-1.md); the plan says how that sits with [decision 0028](../docs/decisions/0028-only-what-can-be-checked.md). Add a 'Disagree? Tell us why' box that asks which rival is too high or too low: a new topic in `FEEDBACK_CONFIG` (`live/src/fans.rs`), with `docs/privacy.toml` and `docs/threat.toml`. Write the requirement in `docs/requirements.md` with its tests, prerender the list, and bring the user guide in line. Never a link to GitHub, no betting lines, and the page says a pick is a side in a game and the list is why.
