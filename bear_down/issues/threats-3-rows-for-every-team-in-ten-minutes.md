---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Biggest threats
order: 30
added: 2026-12-30
---

Step 3 of [a team's biggest threats](../docs/plans/2026-12-biggest-threats.md#what-the-build-found): work out the rows of `bear_down_clinch::swing::rows` for all 32 teams in at most 10 minutes on four cores in any week. Today one team takes 19 minutes before week 1 of 2026, 32 seconds before week 9 and 2 seconds before week 16, and every team is worked out on its own, so all 32 fit only from about the middle of a season on. Nearly all the time is building a division's table again (`Table::new`, about 3 seconds before week 1) for each game in it. Three ways, in the order to try them: let the teams of a conference share the tables of a game, which don't depend on the team; build a table only for the place it is read from (the team's own division, the other one of its pair, or its place in the other pair); and add up a rival's games in the same part of a table together, since every sum is a straight line in each game, keeping the game of the week apart. The rows mustn't change: the checks of `clinch/src/swing/rivals_tests.rs` stay as they are. Nothing is played out at random and no week number in the rule. Measure one team and all 32 before weeks 1, 5, 9 and 13 and put the times in the plan. The list on the site (BEAR-030) shows only the weeks that fit: `MOST_WEEKS_LEFT` in `cli/src/threats.rs` opens it with six weeks left, where all 32 teams take 3 minutes 9 seconds. When the rows are quick enough, raise it until the list is open from week 1, and change the user guide's "opens after week 12" with it.
