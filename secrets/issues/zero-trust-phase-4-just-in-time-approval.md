---
kind: todo
priority: backlog
tags: [agent-generated]
epic: secrets / Zero-trust dev plane
order: 50
added: 2026-12-07
---

Make operator access just in time, not only zero trust ([risk decision 0003](../../risk/docs/decisions/0003-just-in-time-zero-trust-access.md) rule 2). After phase 1, give every Access application in `infra` that fronts a route able to change a live system (pane writes, secret management's `/admin/*`, the merger and gate admin routes) a short session (at most 8 hours) and an Allow policy with purpose justification and temporary authentication (Jim approves, grant at most 24 hours). First confirm on Cloudflare's docs and pricing that temporary authentication is on the Zero Trust Free plan; if it isn't, record that in the decision and use the shortest session instead. Done when each such route refuses a session older than its limit, checked by `threat live`.
