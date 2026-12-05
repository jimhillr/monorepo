---
kind: todo
priority: priority
tags: [agent-generated]
epic: Incident 2026-12-05 auto-merge-bypassed-gate
order: 30
added: 2026-12-05
---

Incident: [2026-12-05 auto-merge bypassed the gate](../../../operate/docs/incidents/2026-12-05-auto-merge-bypassed-gate.md).

The gate stops when a forge's main holds a commit it never landed, and only a person may clear the stop. But there was no way to clear it: a fix to the merger can't land through a stopped gate, so the restart needed a one-off ADOPT_MAIN setting in [PR #1131](https://github.com/jimhillr/monorepo/pull/1131), deployed from the PR by break-glass. That took about an hour and a deploy of code that wasn't on main.

Give the gate a standing, reviewed way to clear a stop without a deploy. Options to weigh (cost and downsides of each in the PR): an admin endpoint behind Cloudflare Access that only Jim can call, `POST /v1/adopt {sha}` or `POST /v1/rewind {sha}`; or a value Jim sets in the merger's KV from the dashboard. Either way it takes the exact 40-hex commit to adopt (or to roll a forge back to), checks it is a fast-forward of the ledger, and writes an audit record. Document it as a runbook in forge/docs/runbooks/ and link it from the stop page.

Done when a stop in a sandbox is cleared by that procedure in under 5 minutes, with no deploy.
