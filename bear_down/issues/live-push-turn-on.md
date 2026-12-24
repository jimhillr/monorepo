---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Site-only API protection / Phase 4: push"
order: 40
added: 2026-12-23
---

Turn pushed live scores on for every fan. Push is built and deployed on trial (`LIVE_PUSH = "try"` in [live/wrangler.toml](../live/wrangler.toml), [live/README.md](../live/README.md)): while a game is on, only a page opened at `https://bear-down.jimhillr.com/?push=on` uses the socket, and every other page asks every 15 seconds as before. First prove it on a real game day (the first is Thursday 2026-12-24, Texans at Eagles, then Friday's three games from 18:00 UTC): with `?push=on` open on a phone and a computer, scores keep moving with no "Delayed", the browser's network panel shows one open `/v1/live/socket` and no repeated `scoreboard.json`, scores come back after switching from Wi-Fi to mobile data and after the tab was hidden, and a page without `?push=on` is unchanged. Then set `LIVE_PUSH = "on"`, say in the [user guide](../docs/user/rooting-guide.md) that scores arrive by themselves instead of "it checks about every 15 seconds", update BEAR-T7 in [threat.toml](../docs/threat.toml), and after the first game window with it on read the Durable Object requests and duration on Cloudflare's usage page against the [plan's numbers](../../cost/docs/plans/2026-12-site-only-api-protection.md#can-a-connection-stay-open-for-an-hour-and-what-does-it-cost). To go back, set `LIVE_PUSH = "off"`: the deploy drops every socket and pages go back to asking within a minute. $0.
