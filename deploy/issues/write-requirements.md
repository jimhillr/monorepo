---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Evals roadmap / Phase 2: Cover every project"
order: 20
added: 2026-12-26
---

Write deploy's `docs/requirements.md` and `evals.toml` in the format of [standards/docs/evals.md](../../standards/docs/evals.md), with `DPLY` as the prefix (add its row to [naming.md](../../standards/docs/naming.md#requirement-prefixes) first), for what happens after a change lands.

Candidates: a live service runs a commit that is on `main` and says which one at `/version.json`; two deploys of one target never overlap; a rollback puts the previous version back and it stays back. Promise what works today, not the [designs](../docs/roadmap.md) still to be built. Draft must, should and could requirements from the README, plans and decisions, and open the PR on its own, labeled `needs-human`: Jim approves requirements.

**Requirements alone don't move the project's eval coverage.** It counts only requirements met on production evidence, so give every must an eval in a production stage that passes. Nothing in this project deploys to a `DEPLOY_URL`, so a `cd` eval can't prove one, but a [`rule` eval](../../standards/docs/evals.md#rule-evals) can: it checks `main` every day. Part of the [evals roadmap](../../evals/docs/roadmap.md).
