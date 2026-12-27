---
kind: todo
priority: priority
tags: [agent-generated]
epic: Provable picks
order: 10
added: 2026-12-27
---

Point 3 of [decision 0027](../docs/decisions/0027-a-pick-is-proven-from-stated-axioms.md), and sections 6 and 7 of [the proof](../docs/user/how-we-pick-proof.md). A command in the `bear_down` CLI reads nflverse `games.csv` and writes one small committed file: the curve (home edge and slope, with standard errors), the home range for even records (the 95% ranges of the 25-season curve and of the last five seasons', from the lowest end to the highest: 51.3% to 59.3%), the seasons used, and the counts behind them. It uses the last 25 finished seasons, week 10 on, without ties and neutral sites. A test refits from the data and fails when the file doesn't match, and another holds the numbers in the decision (3,143 games; 0.273 and 2.498; 7-6 at home to 6-7 is 61%). Write down when it is run: once a year, after the Super Bowl and before week 1, as a step in the runbook with no hidden schedule. A season under way never changes the file. It never reads the betting lines that are in `games.csv`.
