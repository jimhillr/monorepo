---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Evals roadmap / Phase 2: Cover every project"
order: 20
added: 2026-12-26
---

Write product_db's `docs/requirements.md` and `evals.toml` in the format of [standards/docs/evals.md](../../standards/docs/evals.md), with `PRDB` as the prefix (add its row to [naming.md](../../standards/docs/naming.md#requirement-prefixes) first), for the database library.

Candidates, from the [README](../README.md): only a plain statement on one declared table ever runs, a write past the daily budget is refused and changes nothing, and a deleted person's rows are hidden at once, restorable for 90 days, then erased. Draft must, should and could requirements from the README, plans and decisions, and open the PR on its own, labeled `needs-human`: Jim approves requirements.

**Requirements alone don't move pane's Eval coverage light.** It counts only requirements met on production evidence, so give every must an eval in a production stage that passes: nothing in this project deploys to a `DEPLOY_URL`, and `cd` evals run only after such a deploy, so [production evidence without a deploy](../../evals/issues/production-evidence-without-a-deploy.md) has to land before any of these can turn green. Until then its evals run in `ci`. The likely proof is a live product that uses it. Part of the [evals roadmap](../../evals/docs/roadmap.md).
