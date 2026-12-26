---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Seasonal touches / Phase 2: everyone sees them"
order: 20
added: 2026-12-25
---

Once Jim has previewed the seasonal touch on Blue Eel and likes it, ask him which apps show it to everyone. Blue Eel's `seasonal_touches` flag set to **On for everyone** reaches only people who are signed in, so visitors need the app's own switch as well (as `RUNWAY_BAR` in `sparkhill/blue_eel/src/health.rs` does), and the touch then moves out of the grown-ups' download. Flip [decision 0006](../docs/decisions/0006-seasonal-touches.md) to Accepted if it isn't yet.
