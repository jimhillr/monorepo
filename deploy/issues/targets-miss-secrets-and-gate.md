---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Plan section 5.2 lists the dev-plane targets as `tofu_state`, `forge/gate`, `deploy` and Forgejo, and 5.12 says only `tofu_state` has state. Since then `secrets/service` (`jimhillr-secrets`) has shipped with a SQLite Durable Object (`BudgetObject`), and both it and `forge/merger` (the gate) deploy through Push Main CI/CD with the ordinary app token, like any product. Secret management is a bootstrap piece too: 5.7 point 7 has it mint infra apply tokens, so CD must never deploy it under a token it minted, and a broken gate can't land its own fix. Add both to the targets list and the bootstrap rule (5.7 point 6), give secret management's Durable Object a data-formats entry for the ZDD checks, and add a break-glass line for each to the runbook. Found by the [operate audit](../docs/audits/2026-11-29-operate-decision-drift.md), finding 8.
