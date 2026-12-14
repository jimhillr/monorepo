---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Odds on events / Phase 4: Page reads the API"
order: 40
added: 2026-12-14
---

Have the page read its guide from the odds API and keep the build's copy as the fallback ([decision 0019](../docs/decisions/0019-odds-computed-on-events-served-by-the-api.md) point 6). Needs [odds-api-endpoint](odds-api-endpoint.md). The page shows the prerendered guide (or `teams/<team>.json`) at first paint, then fetches `/v1/odds/<team>.json` with its site pass and swaps in a newer key in one frame (no flicker, see [prerender.spec.ts](../web/tests/prerender.spec.ts)); when the API doesn't answer it keeps the copy and says how old it is. The build reads the static copy and the prerender from D1's current rows rather than from its own simulation when the key hasn't changed. A test renders the same guide from the API and from the copy. Update the [user guide](../docs/user/README.md) on how fast odds update after a final.
