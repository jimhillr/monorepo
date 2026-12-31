---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Biggest threats
order: 40
added: 2026-12-30
---

Keep a team's biggest threats (BEAR-030) up to date when a game ends. Today `bear_down threats --site` writes `/threats/<team>.json` only at a deploy, so on a game day the Threats place shows the rows from before the games until the next deploy, while Picks follows each final within minutes. The place says which week its list is for and when it was worked out, so it isn't wrong, only late. Work the rows out again where the odds are worked out after a final (the Container of decision 0018), or start a deploy of the static files then, whichever costs less: before week 13 all 32 teams take about 3 minutes on four cores and before week 17 half a minute. Measure it on the Container first. Nothing is played out at random, and the list stays an estimate in the words of `swing::BASIS`. Done when a list read ten minutes after a final counts that game as played. Jim, 2026-12-30: no real-time updates until the run is much quicker, so [the weekly run](threats-weekly-run-from-week-1.md) comes first.
