---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
replaced_by: [secrets/issues/mint-in-pane-1-change-log.md]
---

The live secret management service has none of the controls plan 4.1, 4.6 and 4.8 promise for mints: every mint logged to a D1 audit log that pane can show (today only `console_log`, kept a few days by Workers logs), the write budgets enforced before minting (today one cap of 30 mints an hour per host, shared by all sessions), and a page to Jim on a new caller or unusual rate. All sessions share one `AGENT_KEY`, so a mint can't be traced to a session, and `/stop` accepts any host name. Add a D1 mint log (caller, host, expiry, never the token), per-session key ids and the alerts, or say in the plan which wait for phase 2's OIDC callers. Report: [secrets/docs/audits/2026-11-29-secrets-decision-drift.md](../audits/2026-11-29-secrets-decision-drift.md#4-the-broker-has-no-audit-log-or-alerts).

Now phase 1 of the [mint and approve in pane plan](../plans/2026-12-mint-and-approvals-in-pane.md): [mint-in-pane-1-change-log.md](../../issues/mint-in-pane-1-change-log.md).
