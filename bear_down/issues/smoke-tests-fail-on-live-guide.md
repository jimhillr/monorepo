---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-06
---

Two `@smoke` Playwright tests fail on every production deploy of bear_down, seen on game day runs [47703236066](https://github.com/jimhillr/monorepo/actions/runs/47703236066) and [47705522059](https://github.com/jimhillr/monorepo/actions/runs/47705522059) (2026-12-06). The deploy only warns, so the site still ships, but a smoke check that always fails hides a real break. `web/tests/prerender.spec.ts` expects one level-2 heading in `#prerender` and now finds two ("Week 13: games to root for" and "Watch every game"), so scope the locator to the first heading or by name. `web/tests/times.spec.ts` looks for the fixed game "Seahawks at 49ers" on Nov 29, which the live guide no longer lists; run it against the committed sample guide only, or pick the first game on the page and check its kickoff format. Done when both pass against the live site.
