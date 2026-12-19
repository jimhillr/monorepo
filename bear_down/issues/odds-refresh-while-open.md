---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Odds on events / Phase 4: Page reads the API"
order: 41
added: 2026-12-19
---

The page reads `/v1/odds/<team>.json` once, when it opens or the fan picks a team (`web/src/odds.rs`), so a tab left open through a Sunday keeps the odds it opened with. Once a final reaches D1 without a deploy ([fast-guide-refresh](fast-guide-refresh.md), [odds-compute-container-seat](odds-compute-container-seat.md)), re-read the API when the live feed shows a game going final, a few minutes later and then until the key changes, and swap the new guide in without moving the fan's place ([decision 0019](../docs/decisions/0019-odds-computed-on-events-served-by-the-api.md) point 6). Keep the extra Worker requests inside the decision's per-fan budget (about 32 a month), and add a Playwright test that a final in the stubbed feed brings a newer key in.
