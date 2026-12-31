---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Evals roadmap / Phase 2: Cover every project"
order: 40
added: 2026-12-26
---

Write cued's requirements and `evals.toml` in the format of [standards/docs/evals.md](../../standards/docs/evals.md), with `CUED` as the prefix (add its row to [naming.md](../../standards/docs/naming.md#requirement-prefixes) first), for the first version only.

Jim answered the interview on 2026-12-30, so write them from [the MVP plan](../docs/plans/2026-12-mvp.md): one requirement for each of his thirteen answers and for the Up next rule as the plan states it, and a `must` for each main journey (keep a watchlist, record what you watched, pair by link, see and add from a partner's list, suggest and accept or reject, together-only, Up next from your own history only, a partner sees only while paired, export and delete). Open the PR on its own, labeled `needs-human`: Jim approves requirements. This is phase 1 of the plan, and [the rules crate](mvp-core-rules.md) waits for it.

**Requirements alone don't move the project's eval coverage.** It counts only requirements met on production evidence, so give every must an eval in a production stage that passes: nothing is built yet, so this project stays at 0% until its first release is live and its `cd` evals pass. That is expected (Jim, 2026-12-26: every project counts); don't write a must about the placeholder to raise the figure. Part of the [evals roadmap](../../evals/docs/roadmap.md).
