---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Any week"
order: 20
added: 2026-12-28
blocked_by: []
---

Refresh the weeks still to come (BEAR-025, `/ahead`) when a game ends, not only when the site deploys. Today `bear_down ahead` runs in `deploy:data`, so on a game day they follow the results through `bear-down-gameday.yml`, which [retire-gameday-workflow](retire-gameday-workflow.md) deletes. Have the odds Container work them out after this week's guides, keep them in D1 beside those under the same inputs key, and let the app read the newer one (`web/src/odds.rs`). Measure a build from week 1 too, when there are 17 weeks to come at about half a minute each: simulate the far weeks less, or keep the ones whose inputs key hasn't changed. Done when a final reaches the picks for next week without a deploy, and the standings after a week show at that week's own address (`/standings/2026-16`, `cli/src/static_weeks.rs`) without one either, and a week 1 deploy takes no more than three minutes longer than one without them.
