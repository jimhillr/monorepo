---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Site-only API protection / Phase 4: push"
order: 40
added: 2026-12-23
---

Turn pushed live scores on for every fan. Push is built and deployed on trial (`LIVE_PUSH = "try"` in [live/wrangler.toml](../live/wrangler.toml), [live/README.md](../live/README.md)): while a game is on, only a page opened at `https://bear-down.jimhillr.com/?push=on` uses the socket, and every other page asks every 15 seconds as before. First prove it on a real game day.

**The proof must need no person (Jim, 2026-12-25), and that needs design first.** The checks: scores keep moving with no "Delayed", a page holds one open `/v1/live/socket` and doesn't repeat `scoreboard.json`, scores come back after a network change and after the tab was hidden, and a page without push is unchanged. The page's side of these is tested against a stand-in (`web/tests/live-socket.spec.ts`). An agent can't try them on the live Worker, because Cloudflare's check gives its browser no site pass and we don't work around it. The way to design: a setting between `try` and `on` that offers push to a small share of fans' pages during one game window, with counts only in the admin's `/api/problems` (sockets opened, files pushed, how sockets closed, and pages that went back to asking), and limits past which the Worker offers push to nobody by itself. It changes what some fans' pages do, so ask Jim before turning the share on. Read the counts after the window.

Then, with Jim's yes to push for everyone, set `LIVE_PUSH = "on"`, say in the [user guide](../docs/user/rooting-guide.md) that scores arrive by themselves instead of "it checks about every 15 seconds", update BEAR-T7 in [threat.toml](../docs/threat.toml), and after the first game window with it on read the Durable Object requests and duration on Cloudflare's usage page against the [plan's numbers](../../cost/docs/plans/2026-12-site-only-api-protection.md#can-a-connection-stay-open-for-an-hour-and-what-does-it-cost). To go back, set `LIVE_PUSH = "off"`: the deploy drops every socket and pages go back to asking within a minute. $0.
