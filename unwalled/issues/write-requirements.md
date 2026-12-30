---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Evals roadmap / Phase 2: Cover every project"
order: 40
added: 2026-12-26
---

Write unwalled's `docs/requirements.md` and `evals.toml` in the format of [standards/docs/evals.md](../../standards/docs/evals.md), with `UNWL` as the prefix (add its row to [naming.md](../../standards/docs/naming.md#requirement-prefixes) first), for the paywall-free news feed.

Wait for [the interview with Jim](interview-jim-on-purpose-and-design.md): the [mission](../docs/mission.md) is a first guess, and he decides what Unwalled promises. Write the requirements from his answers, for the first version only, and open the PR on its own, labeled `needs-human`: Jim approves requirements.

**Requirements alone don't move the project's eval coverage.** It counts only requirements met on production evidence, so give every must an eval in a production stage that passes: nothing is built yet, so this project stays at 0% until its first release is live and its `cd` evals pass. That is expected (Jim, 2026-12-26: every project counts); don't write a must about the placeholder to raise the figure. Part of the [evals roadmap](../../evals/docs/roadmap.md).
