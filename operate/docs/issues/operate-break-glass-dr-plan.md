---
kind: todo
priority: priority
tags: [agent-generated]
epic: Incident 2026-12-05 auto-merge-bypassed-gate
order: 60
added: 2026-12-05
---

Incident: [2026-12-05 auto-merge bypassed the gate](../incidents/2026-12-05-auto-merge-bypassed-gate.md).

We used break-glass twice for the gate (#1095 and #1131), each worked out live in a thread. The only written procedure, deploy/docs/runbooks/break-glass-deploy.md, covers rolling back a Cloudflare deploy, not the gate or main.

Write the disaster recovery plan for the reliability domain (reliability/docs/, which [PR #1016](https://github.com/jimhillr/monorepo/pull/1016) adds; until it lands, put it in operate/docs/plans/ and move it) with one break-glass procedure for each of these: the gate is stopped and can't clear itself; the gate or merger is broken and its fix can't land; a deploy must go out from a commit not yet on main; main must be rewound or a forge's main repaired by hand; one forge is down. Each says who may do it (Jim only, unless it says otherwise), when it is allowed, the exact steps and links, the record it leaves (incident record and chores deploy record-break-glass), and how to get back to normal: the commit landed through the gate, mains equal, temporary settings removed. It also needs a Cost at scale section.

Done when the plan is accepted and each procedure has been walked once in a sandbox drill (operate-quarterly-incident-drill).
