---
kind: todo
priority: priority
tags: [agent-generated]
epic: Rooting by scenarios
order: 20
added: 2026-12-26
---

"How we will know it is right" in [decision 0025](../docs/decisions/0025-a-scenario-for-every-magic-number.md). On the last five weeks of 2004 to 2026, over random finishes, count for every move how often the team reached the scenario with the result rooted for and with the other; a side that does worse is a bug to fix. Count how often a game splits (scenarios on both sides) and how each split was settled under point 4 (most scenarios, reward or safety), how often a team that went for the reward then missed the nearer goal, and how often two higher goals outvote a playoff spot that isn't safe. Try the other lines too ("a game to spare"; help of 1 and 3). Write the counts into the decision's section and bring them to Jim before scenarios-3 starts. A first count is a test already (`a_side_reaches_its_goal_more_often` in `clinch/src/moves_tests.rs`). While it was built, 4,000 random finishes each for the last three weeks of 2017, 2019, 2020, 2021, 2023 and 2024 and for 2026 before week 16's Sunday could tell 976 number sides apart, and 14 did worse. Those come from "wins needed" being about what is certain and not what is likely, and from two rivals playing each other: start there.
