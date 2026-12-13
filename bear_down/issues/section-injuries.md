---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Real time / Phase 6: Nothing else to open"
order: 90
added: 2026-12-13
---

Add an injuries section ([decision 0018](../docs/decisions/0018-what-a-fan-needs-beyond-the-guide.md)): the chosen team's and its opponent's injury report (player, position, injury, practice participation, game status) from the nflverse `injuries` release, read at build time into a small file of our own, dated, saying it can't see pregame inactives. First check the current season's file is updating. A missing or late file never fails the build; drop any headshot links. Done with tests, a freshness eval and the user guide updated.
