---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Evals roadmap / Phase 2: Cover every project"
order: 20
added: 2026-12-26
---

Write iam's `docs/requirements.md` and `evals.toml` in the format of [standards/docs/evals.md](../../standards/docs/evals.md), with `IAM` as the prefix (add its row to [naming.md](../../standards/docs/naming.md#requirement-prefixes) first), for who may do what on our systems.

Candidates, from [decision 0001](../docs/decisions/0001-iam-domain.md): every permission is declared in the repo, none changes without a person's approval, and a change made by hand is found within a day. Most of the tools are still to-dos here, so mark in each requirement what holds today. Draft must, should and could requirements from the README, plans and decisions, and open the PR on its own, labeled `needs-human`: Jim approves requirements.

**Requirements alone don't move pane's Eval coverage light.** It counts only requirements met on production evidence, so give every must an eval in a production stage that passes: nothing in this project deploys to a `DEPLOY_URL`, and `cd` evals run only after such a deploy, so [production evidence without a deploy](../../evals/issues/production-evidence-without-a-deploy.md) has to land before any of these can turn green. Until then its evals run in `ci`. Part of the [evals roadmap](../../evals/docs/roadmap.md).
