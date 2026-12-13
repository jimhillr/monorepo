---
kind: todo
priority: priority
tags: [agent-generated]
epic: Live scores site pass
order: 30
added: 2026-12-13
---

Step 4 of gating the live scoreboard ([cost decision 0005](../../cost/docs/decisions/0005-product-api-access-and-endpoint-revenue.md)): once the page reads scores with a pass in production ([live-scores-page-pass](live-scores-page-pass.md)), and not during an NFL game window, set `LEGACY_OPEN` to anything but `true` in [live/wrangler.toml](../live/wrangler.toml), so `/live/scoreboard.json` answers 403 `site_only` like any other call without a pass. Change the `live-scoreboard-answers` eval to expect that 403, and drop the fallback from the page. Until then the open address is the free feed BALLDONTLIE's terms (section 6) forbid, so this is the step that matters. $0, under half a session.
