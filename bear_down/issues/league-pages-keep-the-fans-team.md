---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-23
---

A fan reading `/?team=DET` who opens Standings and taps Picks lands on the Bears: `/standings`, `/injuries`, `/stats`, `/help` and `/money` link the plain `/`, `/schedule`, `/watch` and `/how-it-works` ([audit 2026-12-23](../docs/audits/2026-12-23-bear_down-live-ux.md), finding 4). Decision [0021](../docs/decisions/0021-one-menu-and-a-place-for-everything.md) says the menu keeps the fan's team; only a starred team survives today. Carry the team in the links to these pages (`Place::href` in `core/src/nav.rs`, for example `/standings?team=DET`) and have the static pages' `pages.js` put it back into the menu; with no script the plain links stay. Store nothing new. Done when Picks, then Standings, then Picks stays on the Lions in a browser test.
