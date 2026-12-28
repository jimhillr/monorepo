---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Evals roadmap / Phase 2: Cover every project"
order: 20
added: 2026-12-26
---

Write jimhillr's `docs/requirements.md` and `evals.toml` in the format of [standards/docs/evals.md](../../standards/docs/evals.md), with the `JIMH` prefix ([naming.md](../../standards/docs/naming.md#requirement-prefixes)), for the public site, <https://www.jimhillr.com>.

Candidates: every product is listed with its true stage, every link on a card works, and the site never links to a forge. The prefix also covers repo-wide process promises such as change failure rate, which are [process-evals](../../evals/issues/process-evals.md), not this to-do. Draft must, should and could requirements from the README, plans and decisions, and open the PR on its own, labeled `needs-human`: Jim approves requirements.

**Requirements alone don't move pane's Eval coverage light.** It counts only requirements met on production evidence, so give every must an eval in a production stage that passes: the site deploys, so its `cd` evals can; they are [www-evals-and-web-checks](www-evals-and-web-checks.md), so do that with this or right after. Part of the [evals roadmap](../../evals/docs/roadmap.md).
