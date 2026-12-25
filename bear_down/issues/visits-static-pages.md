---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Count visitors and visits"
order: 10
added: 2026-12-25
---

Count the pages that don't load the app too: standings, injuries, stats, team pages, help and money are written by the CLI (`cli/src/chrome.rs`) with only `/pages.js`, so a fan who lands on `/standings` from a search and leaves isn't in [decision 0023](../docs/decisions/0023-count-visitors-without-tracking.md)'s counts. Send the same `{"starts":…}` to `/api/visit` from `pages.js`, with the rules of `web/src/visits.rs`: once a load, a visit when it comes from outside the site, nothing under Do Not Track, Global Privacy Control or a saved no to measurement. Add those pages to `web/tests/visits.spec.ts`. `pages.js` is shared with every product that uses the design system's static pages, so keep the sending in Bear Down's own part of it.
