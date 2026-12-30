---
kind: todo
priority: backlog
tags: [agent-generated]
epic: Land safety
order: 30
added: 2026-11-30
---

Check `main` right after a landing that overlapped another, instead of holding the change for a fresh run first ([forge decision 0023](../decisions/0023-fix-main-fast-not-more-checks.md)). Jim, 2026-12-30: "we have to balance perfection in pre merge checks with ci cost and merge velocity. i am okay with the occasional conflict as long as we can fix it quickly if the benefit is reduced ci cost." This replaces the earlier plan here, to run CI on the landing commit before it lands.

Two changes that each pass can break `main` together, as [#2413](https://github.com/jimhillr/monorepo/pull/2413) and [#2414](https://github.com/jimhillr/monorepo/pull/2414) did on 2026-12-29. When a landing's record says it overlapped ([moved main](../../issues/ci-results-phase-4-moved-main.md)), run the audit and compile the overlapped projects with their tests, on `main`, once. A landing that overlapped nothing gets no run. [The survey](../research/2026-12-file-collisions.md) puts landings that overlap on the same lines at about 1 in 13; overlap by project is more common, so measure its minutes for a week before leaving it on, and narrow it to shared files if it costs more than a few minutes a day.

Done when a pair like #2413 and #2414 shows as a broken `main`, naming both, within 10 minutes of the second landing, and a landing with no overlap costs nothing.
