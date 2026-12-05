---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Refresh `docs/requirements.md` against the code and the mission: it says it was drafted from `ISSUES.md`, which is retired; COOK-001's "reusing day 365 on 31 December of a leap year" is now only a fallback, because every date has a plan and `core::calendar::recipe_day_for_date` gives 31 Dec 2028 week 52's Sunday (day 364); COOK-005 says "every page" while its evals check four pages (the invalid day and week pages, and the open sidebar, aren't scanned); COOK-009 says "Jim" where the mission has two curators. Changing what a requirement promises needs Jim's review on the MR. See the [requirements-reality audit](../docs/audits/2026-11-29-cookbook-requirements-reality.md).
