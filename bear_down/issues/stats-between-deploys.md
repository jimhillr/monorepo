---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-26
---

Keep Stats current without a deploy. `/stats`, the 32 `/stats/<team>` pages and `stats.json` are written only when the site is built, while nflverse adds each game's stats overnight, so between landings they can miss a week's games, and a page built before a game can't say it is behind. The standings and the injury reports already refresh without a deploy ([between deploys](../docs/rooting-json.md#between-deploys)): do the same here. In the morning look, ask the odds Container for the stats pages (`POST /stats` on `bear_down compute serve`), check and keep each one in the live Worker, and have the pages take a newer one through `/newer.js`. Done when a game's stats show the morning after with no deploy.
