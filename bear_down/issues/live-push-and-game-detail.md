---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Real time / Phase 5: Push and game detail"
order: 60
added: 2026-12-06
---

Push live data instead of polling, and add game detail, from the [plan](../docs/plans/2026-12-real-time.md). A WebSocket from the live Durable Object with hibernation (one request per visit instead of 240 an hour; check workers-rs supports it first), with polling kept as the fallback; scoring plays and drives in the feed and on the game card; opt-in Web Push alerts worded from the guide ("Packers lose: your playoff odds are up 4 points"), asked for plainly, off by default and never used for anything else. Bring this forward when the live Worker reaches half its daily cap on two game days. Needs [live-scores-service](live-scores-service.md); the alerts' numbers need the fast guide refresh ([done](../docs/retros/2026-12-22-fast-guide-refresh.md)) or the live estimate (`web/src/live_odds.rs`).

Jim (2026-12-22): yes to Web Push alerts, opt-in, off by default, asked for plainly and used for nothing else, on a free push service. The bring-forward trigger above still decides when this starts.
