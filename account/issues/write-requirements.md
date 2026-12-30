---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Evals roadmap / Phase 2: Cover every project"
order: 30
added: 2026-12-26
---

Write account's `docs/requirements.md` and `evals.toml` in the format of [standards/docs/evals.md](../../standards/docs/evals.md), with `ACCT` as the prefix (add its row to [naming.md](../../standards/docs/naming.md#requirement-prefixes) first), for the shared account.

This project holds only decisions and to-dos; the running service is still in `auth_sdk`. Candidates, from [decision 0001](../docs/decisions/0001-change-your-account-email.md) once Jim accepts it: a person can change their email and keep everything, nothing changes until the new address is proven, and the old address is told at once. Deleting an account is already AUTH-009 in [auth_sdk's requirements](../../auth_sdk/docs/requirements.md); leave it there until the service moves. Draft must, should and could requirements from the README, plans and decisions, and open the PR on its own, labeled `needs-human`: Jim approves requirements.

**Requirements alone don't move the project's eval coverage.** It counts only requirements met on production evidence, so give every must an eval in a production stage that passes: nothing deploys from this project yet, so it stays at 0% until the service moves here and its evals pass. That is expected: every project counts (Jim, 2026-12-26). Part of the [evals roadmap](../../evals/docs/roadmap.md).
