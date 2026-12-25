---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-24
---

When the odds Container writes a final to D1, Picks shows the new record at once but Standings, `results.json`, Stats and the prerendered pages wait for the next deploy, so the site can call the Bears 12-3 on one page and 11-3 on another. [retire-gameday-workflow](retire-gameday-workflow.md) would make that the normal case: after it, only a landing or Sunday's Weekly CD rebuilds those pages. Before that workflow goes, have the live Worker or the Container keep the standings and the season's finals current too, or start a data-only deploy after a final. Add a `cd` eval for BEAR-019 that fails when a final over a day old is missing from `/results.json`: today's `live-standings-page` only looks for a heading, so it passes on an old page. Found by the [2026-12-24 audit](../docs/audits/2026-12-24-bear_down-requirements-reality.md).
