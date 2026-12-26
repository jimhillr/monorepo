---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Evals roadmap / Phase 2: Cover every project"
order: 20
added: 2026-12-26
---

Write genai's `docs/requirements.md` and `evals.toml` in the format of [standards/docs/evals.md](../../standards/docs/evals.md), with `GENA` as the prefix (add its row to [naming.md](../../standards/docs/naming.md#requirement-prefixes) first), for the `genai` command and the rules it applies.

Candidates: pacing never offers new threads past a usage limit or during an overage, it never offers more forge writers than the ceiling, and the same input gives the same answer. Draft must, should and could requirements from the README, plans and decisions, and open the PR on its own, labeled `needs-human`: Jim approves requirements.

**Requirements alone don't move pane's Eval coverage light.** It counts only requirements met on production evidence, so give every must an eval in a production stage that passes: nothing in this project deploys to a `DEPLOY_URL`, and `cd` evals run only after such a deploy, so [production evidence without a deploy](../../evals/issues/production-evidence-without-a-deploy.md) has to land before any of these can turn green. Until then its evals run in `ci`. Part of the [evals roadmap](../../evals/docs/roadmap.md).
