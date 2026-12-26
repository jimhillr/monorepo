---
kind: fix
priority: priority
tags: [agent-generated]
epic: Incident 2026-12-05 auto-merge-bypassed-gate
order: 20
added: 2026-12-05
---

Incident: [2026-12-05 auto-merge bypassed the gate](../../../operate/docs/incidents/2026-12-05-auto-merge-bypassed-gate.md).

The gate stopped at 05:27 UTC and logged the reason every minute, and GET /v1/parity answered 503, but nothing polls it, so nobody knew for about 44 minutes, until Jim said the merge queue felt slow (06:11). Jim's approved Bear Down PRs (#1128, #1129) sat behind the stop.

[PR #1133](https://github.com/jimhillr/monorepo/pull/1133) makes the coordinator comment once on each approved PR the stop holds up. Finish the job: within 5 minutes of any stop, report it as a problem the watchdog pages Jim about ([operate decision 0005](../../../operate/docs/decisions/0005-three-alarm-levels.md), as part of [the gate's low page](../../../operate/docs/issues/operate-page-gate-broken-30-min.md)), with the reason, the commit that caused it, the PRs held and a link to how to clear it (forge-gate-clear-stop). A watchdog outside the merger should also poll /v1/parity, so a stopped or dead merger both page.

Done when a stop in a sandbox pages once, within 10 minutes in working hours, and the page links the clear-stop procedure.
