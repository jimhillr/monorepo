---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Site-only API protection / Phase 1: limits sized to the page"
order: 15
added: 2026-12-24
---

Every full page load asks for a new site pass, even when the one from a moment ago is good for another 14 minutes, because the page keeps it in memory only ([sitepass.rs](../web/src/sitepass.rs)). So a fan who reloads often spends their address's 60 passes an hour ([clients.rs](../live/src/clients.rs)) faster than an open page would, runs Turnstile again each time and waits for it before the first live score. Keep the pass in `sessionStorage` until it is no longer fresh, read it on load, and drop it when the Worker refuses it (`forget`). It is good only for the address that got it and for 15 minutes, and the tab's own storage ends with the tab. Add it to [privacy.toml](../docs/privacy.toml) in the same change, since it is a new thing stored on the device, and correct "in memory only" in [live/README.md](../live/README.md) and in [cost decision 0006](../../cost/docs/decisions/0006-site-only-apis-bounded-per-client.md). $0.
