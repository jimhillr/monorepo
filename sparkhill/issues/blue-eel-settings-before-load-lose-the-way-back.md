---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-24
---

Saving [Practice settings](../blue_eel/src/pages/practice_settings.rs) opened before Blue Eel has finished loading goes to the front page instead of back to the practice page. A tap on the prerendered page's link loads `/settings` as a new page, and `LastPractice` in [main.rs](../blue_eel/src/main.rs) lives in memory and starts at Home, so the way back is lost. Found on the live site on 2026-12-24.

- Keep the way back when the link is a full page load, for example in this tab's `sessionStorage` (the `tab_set` call in [device.rs](../blue_eel/src/device.rs)), and test it on the pretend device.
- Make the live feedback test in [speed.spec.ts](../blue_eel/e2e/speed.spec.ts) wait for `#main .actor-chip`, the running app's own, before it opens the settings: `.actor-chip` alone, which [settings-panel.ts](../blue_eel/e2e/settings-panel.ts) waits for, can be the prerendered page's.
