---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-19
---

The odds tiles round 99.631% playoff odds to **100%** (`percent()` in `core/src/words/mod.rs`, shared by the app and the prerendered pages, uses no decimals from 10% up; on 2026-12-23 the Broncos read 100% at 99.996% while Standings said "In the hunt"), while the Bears' own game on the same page says it is worth **+0.61% playoff odds**. A fan reads that as the page contradicting itself, and 100% reads as clinched when it isn't. Show odds from 99.5% up to under 100% with one decimal ("99.6%") or as ">99%" (small odds already get more decimals), and only say 100% or 0% when the simulation found no other outcome (or the standings say clinched or eliminated). Add unit tests for 0.99631 and 0.9999. Found by the [2026-12-19 live-ux audit](../docs/audits/2026-12-19-bear_down-live-ux.md).
