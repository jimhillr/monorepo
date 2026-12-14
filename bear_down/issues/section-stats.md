---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Real time / Phase 6: Nothing else to open"
order: 100
added: 2026-12-13
---

Add team and player stats ([decision 0018](../docs/decisions/0018-what-a-fan-needs-beyond-the-guide.md)): the chosen team's season and game stats against the league and its leaders in passing, rushing, receiving and defense, from the nflverse `stats_team` and `stats_player` releases at build time, keeping only fields a fan reads (no fantasy columns). Dated, with stat corrections picked up by the next build; a missing file never fails the build. Done with tests, an eval and the user guide updated.
