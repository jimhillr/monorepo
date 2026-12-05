---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-11-29
---

Decision 0012 item 4 says "Jim's own payments are owner contributions", and decision 0016 section 2 names the account `equity:owner-contribution`. Jim's later rule (2026-11-28, `standards/docs/money.md` rule 2, `cost/model/src/money.rs`) says what Jim pays is owed back to him, a liability (`liability:owed-to-jim:expenses`, `liability:owed-to-jim:loans`), never equity. The code follows money.md, the two decisions don't. Add a dated amendment to 0012 and 0016 pointing at money.md (keep Jim's quotes), mark both "Accepted (amended 2026-11-28 by money.md)" in the decisions index, and fix the same wording in `standards/docs/plans/2026-11-revenue-402.md` (lines 91, 342, 355, 554). Docs only. See the [decision drift report](../docs/audits/2026-11-29-decisions-decision-drift.md).
