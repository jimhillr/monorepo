---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-23
---

Kickoffs are in Eastern time, but how fresh the page is comes in UTC and in another format: "Updated 2026-12-23 18:34 UTC", "These are from 2026-12-23 18:34 UTC", "Live scores are paused until midnight UTC", "updated Dec 23 at 17:01 UTC" ([audit 2026-12-23](../docs/audits/2026-12-23-bear_down-live-ux.md), finding 7; BEAR-008). A fan has to convert it to know whether a noon final is in. Say these as kickoffs are said ("Wed, Dec 23 · 1:34 PM ET") from one function in `bear_down_core`, used by `web/src/data.rs` `timestamp`, `odds.rs`, `live.rs`, `said_then.rs` and the static pages. Keep UTC in the JSON files.
