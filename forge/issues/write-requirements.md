---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Evals roadmap / Phase 2: Cover every project"
order: 10
added: 2026-12-26
---

Write forge's `docs/requirements.md` and `evals.toml` in the format of [standards/docs/evals.md](../../standards/docs/evals.md), with `FORG` as the prefix (add its row to [naming.md](../../standards/docs/naming.md#requirement-prefixes) first), for how a change gets from a branch to `main`.

Candidates: only an approved change with green checks lands; a landed change is the same commit on both forges; a branch can't reach `main` any other way; a big file is stored once and can be fetched back. Draft must, should and could requirements from the README, plans and decisions, and open the PR on its own, labeled `needs-human`: Jim approves requirements.

**Requirements alone don't move pane's Eval coverage light.** It counts only requirements met on production evidence, so give every must an eval in a production stage that passes: the merge gate, the reviewer and the LFS store are live, so `http` evals can check them after each deploy (name the Worker with `deploy`, since forge deploys more than one). A status check alone doesn't prove that a change landed correctly; say in the PR which musts still lack real proof. Part of the [evals roadmap](../../evals/docs/roadmap.md).
