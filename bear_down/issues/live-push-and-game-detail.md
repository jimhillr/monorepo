---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Real time / Phase 5: Push and game detail"
order: 60
added: 2026-12-06
---

Add game detail and alerts, from the [plan](../docs/plans/2026-12-real-time.md). Push itself (a WebSocket from the live Durable Object, polling kept as the fallback) is built ([cost decision 0006](../../cost/docs/decisions/0006-site-only-apis-bounded-per-client.md)); this needs it on for every page ([live-push-turn-on](live-push-turn-on.md)). Scoring plays and drives in the feed and on the game card; opt-in Web Push alerts worded from the guide ("Packers lose: your playoff odds are up 4 points"), asked for plainly, off by default and never used for anything else. Needs [live-scores-service](live-scores-service.md); the alerts' numbers need the fast guide refresh ([done](../docs/retros/2026-12-22-fast-guide-refresh.md)) or the live estimate (`web/src/live_odds.rs`).

Jim (2026-12-22): yes to Web Push alerts, opt-in, off by default, asked for plainly and used for nothing else, on a free push service.
