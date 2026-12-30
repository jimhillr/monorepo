---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Evals roadmap / Phase 2: Cover every project"
order: 90
added: 2026-12-26
---

Write starcraft's `docs/requirements.md` and `evals.toml` in the format of [standards/docs/evals.md](../../standards/docs/evals.md), with the `STAR` prefix ([naming.md](../../standards/docs/naming.md#requirement-prefixes)), for the game.

**On hold: don't start this until Jim takes starcraft off hold** (`status = "hold"` in [genai/priorities.toml](../../genai/priorities.toml)). Then draft must, should and could requirements from the code and what Jim wants from the game, and open the PR on its own, labeled `needs-human`: Jim approves requirements.

**Requirements alone don't move the project's eval coverage.** It counts only requirements met on production evidence, so give every must an eval in a production stage that passes: the game has no live build, so it stays at 0% while it is on hold. That is expected: Jim chose on 2026-12-26 to keep counting every project, on hold ones included. Part of the [evals roadmap](../../evals/docs/roadmap.md).
