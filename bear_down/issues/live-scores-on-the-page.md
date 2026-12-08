---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Real time / Phase 2: Live scores"
order: 30
added: 2026-12-06
---

Show live scores on the page, from the [plan](../docs/plans/2026-12-real-time.md). Every game card shows the score, quarter and clock from `/live/scoreboard.json`, and the gameday header shows the team's own game. The page polls only while a game is live, the tab is visible and the fan is online, at the interval the Worker's reply names. Follow the plan's trust rules exactly: "Updated N seconds ago, from <source>", **Delayed** past 30 seconds, live scores taken down past 2 minutes (back to "In progress"), final only when the source says final, "Final, being checked" when sources disagree, and "Live scores are paused" when the Worker says so. Add the Worker's origin to the CSP `connect-src`. Add a BEAR requirement for live scores with their age (the next free number) with Playwright tests against a stubbed feed for each state, and a "How to follow a game live" section in the user guide. Needs [live-scores-service](live-scores-service.md).
