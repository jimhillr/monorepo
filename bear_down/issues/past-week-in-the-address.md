---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-19
---

Choosing a week under **Past weeks** changes the page but not the address: a past week can't be bookmarked or sent to a friend, reloading goes back to this week, and the browser's Back button leaves the site instead of returning to this week. Picking a team does change it (`?team=DET`). Put the week in the address too (`?week=2026-13`, with `pushState` so Back returns), open on it when the link has one, and add a Playwright test. While on a past week the guide still links "This week's injury reports", which is right in words but sits under the past week's odds; consider hiding the section links there. Found by the [2026-12-19 live-ux audit](../docs/audits/2026-12-19-bear_down-live-ux.md).
