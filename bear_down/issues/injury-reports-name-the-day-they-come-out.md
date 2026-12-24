---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-24
---

Give the right day in the line for a team with no one listed. [The injuries page](../cli/src/injuries_page.rs) says "its final report comes out the day before its game (Dec 28)", but the report comes two days before a Saturday, Sunday or Monday game, as the page's key now says, and the date shown is the game's. Say "its final report comes out Sat, Dec 26", from the same rule as `final_report_read` in [injuries.rs](../cli/src/injuries.rs), and no date while the league hasn't set the game's day. Do it after [pull request 2139](https://github.com/jimhillr/monorepo/pull/2139) lands: it changes the same sentence and adds `day_not_set`.
