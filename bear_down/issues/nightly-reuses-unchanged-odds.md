---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Odds on events / Phase 5: Nightly reuse"
order: 50
added: 2026-12-14
---

Let Nightly CD and other deploys skip the simulation when nothing the odds depend on changed ([decision 0019](../docs/decisions/0019-odds-computed-on-events-served-by-the-api.md) points 1 and 6). Builds on the odds tables ([live/src/odds.rs](../live/src/odds.rs), `bear_down_odds` and `bear_down_odds_current`). Today Nightly CD rebuilds Bear Down's data every night (about 6 minutes on 4 cores with the archive reused, 14 without). Run `bear_down stale` first, as the game-day workflow does, and when the current key in D1 matches the key the inputs make now, build the static copy from D1's current rows instead of simulating, and deploy as usual, so the nightly still proves the deploy path and its secrets (decision 0009). A deploy from Push Main whose change doesn't move the key (the web crate, docs) does the same. Measure a nightly run before and after in the PR.
