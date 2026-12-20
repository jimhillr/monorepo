---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Redesign"
order: 10
added: 2026-12-20
---

Make the rooting guide quiet until a game matters ([decision 0021](../docs/decisions/0021-one-menu-and-a-place-for-everything.md), part 3), without taking anything away. In `GameRow` (`web/src/main.rs`) and its mirror in `cli/src/prerender.rs`: put "Disagree? Tell us why" inside the "Why it matters" row, so a card is the matchup, when, the pick and its size, and one row that opens; fold the games with no pick into one closed line under the picks ("9 games that don't matter to the Bears") and the played games into another; make the guide's footer one line (when it was updated, then How it works), with the latest game included and the privacy line behind it or beside the form they are about; and move the Past weeks picker up to the week's name in the scoreboard. Keep `tests/prerender.spec.ts` ("nothing moving") green, update `disagree.spec.ts`, `why.spec.ts`, `archive.spec.ts` and the user guide, and put before and after phone screenshots in the PR. Done when a week with two games that matter shows both without scrolling on a 390 px phone.
