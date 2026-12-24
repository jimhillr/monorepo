---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Self-service privacy requests (risk 0005)"
order: 30
added: 2026-12-24
---

Add one **Privacy requests** light to pane ([risk decision 0005](../../risk/docs/decisions/0005-privacy-requests-are-self-service.md) section 6; Jim, 2026-12-24: "Pane should also include a dashboard light for if any privacy issues are currently present"). Add a third Workers RPC method to the inbox, `health()`, returning counts and dates only (open in `needs_person`, open in `urgent`, the nearest due date, the last pass of the whole-workflow test), never an address or text. Add a `service` row to [`standards/repo-health.toml`](../../standards/repo-health.toml) as Account deletions has. Green: nothing needs a person and the test passed within 90 days. Yellow: something needs a person and none is within 7 days of its date, or the test last passed 60 to 90 days ago. Red: something urgent is open, a request is within 7 days of its date or past it, the test hasn't passed in 90 days, or the inbox didn't answer. The light links to pane's privacy page. Also add a `review` row for [requests-law.md](../../design_system/docs/privacy/requests-law.md), yellow at 150 days and red at 180, like the Google search audit. Needs [the lanes](../../design_system/issues/privacy-inbox-lanes.md); the test's date reads "never" until [the test](../../operate/issues/jobs-privacy-workflow.md) lands, which shows yellow, not red, for its first 90 days.
