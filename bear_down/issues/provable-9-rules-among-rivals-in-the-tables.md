---
kind: todo
priority: priority
tags: [agent-generated]
epic: Provable picks
order: 25
blocked_by: [bear_down/issues/provable-7-exact-tables-from-week-1.md]
added: 2026-12-28
---

Step 6 of [proven picks from week 1](../docs/plans/2026-12-picks-from-week-one.md#what-the-tables-have-to-work-out): the tables of `bear_down_clinch::swing` judge a rival of another division against our team alone, which proves about a tenth of the games before week 1. The real rules look at all the tied teams at once: a sweep when one team beat every other or lost to every other, head to head when two are left, the best conference record, one team from each division at a time, and starting again when a team drops out. Sampled on 2024, working those out up to conference record takes the games proven before week 1 from 31 of 320 to 80, every step before strength of victory to 200, and carrying the same tie the same way after both results to 225. The tables can't hold it as they are: a table sums a division over how many games each team won elsewhere and forgets which, and a division would have to keep each level team's place, conference record and order, about 500 cases where there are 5. Find a way to add up the close finishes with the games among the level teams known, for one team first: the level teams are few (before week 1 seven close finishes in ten have two or more, and one in five has four or more), the games between two divisions of a pair are 16 and those of a place's loop are 4, so a sum over which teams are level, with their games among themselves, may be small enough where a sum over every division's cases isn't. Start with a design in the plan and its cost for one team before week 1. Then common games between divisions, which matter less. Checks: the same as every finish of small seasons, and the same as the tree wherever it finishes. No simulation and no week number in the rule (Jim, 2026-12-28).
