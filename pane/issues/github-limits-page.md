---
kind: todo
priority: priority
tags: [agent-generated]
epic: "GitHub limits (forge decision 0019)"
order: 60
added: 2026-12-20
---

Jim, 2026-12-20: "The API does have a rate limit as well, so we just need to watch that as well." Add a "GitHub limits" page to pane that shows the ledger from [github-limits-ledger](../../forge/issues/github-limits-ledger.md) ([forge decision 0019](../../forge/docs/decisions/0019-github-inside-its-documented-limits.md), "What pane shows").

For each identity (gate, reviewer, agent, pane's own App, and `GITHUB_TOKEN` when CI reports it): calls used and GitHub's limit this hour with the reset time, and a bar with our budget line; content calls this minute and hour, pushes this minute and tokens made this hour, each against its budget; any stop, with who, since when, until when, GitHub's reason and request id; the last 20 limit answers; and the date the limits research was last re-read. Green under budget, amber over budget, red while stopped. Pane's Worker reads the JSON from the merger's `/v1/limits` and secret management's status when the page is opened and keeps it for a minute, so viewing the page costs GitHub nothing. No token, key or secret value appears. Add the page to pane's user guide.

Cost now, at 5x and at 100x: none.
