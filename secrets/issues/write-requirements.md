---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Evals roadmap / Phase 2: Cover every project"
order: 10
added: 2026-12-26
---

Write secrets's `docs/requirements.md` and `evals.toml` in the format of [standards/docs/evals.md](../../standards/docs/evals.md), with `SECR` as the prefix (add its row to [naming.md](../../standards/docs/naming.md#requirement-prefixes) first), for secret management.

Start from SECR-001 to SECR-005, proposed in the [zero-trust plan](../docs/plans/2026-12-zero-trust-dev-plane.md#proposed-formal-requirements-for-follow-up-standalone-pr), and check each against what has shipped since. Add what the plan leaves out: no secret value in git, logs or state, and every credential handed out expires. Draft must, should and could requirements from the README, plans and decisions, and open the PR on its own, labeled `needs-human`: Jim approves requirements.

**Requirements alone don't move pane's Eval coverage light.** It counts only requirements met on production evidence, so give every must an eval in a production stage that passes: the service is live at <https://secrets.jimhillr.com>, so `http` evals can check after each deploy that a caller with no credential is refused. Part of the [evals roadmap](../../evals/docs/roadmap.md).
