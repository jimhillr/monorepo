---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-11-29
---

Jim bought 1,000 GitLab compute minutes (about $10, one-time) on 2026-11-29, but nothing books it: `standards/money/actuals.toml` has no [[spend]] entry, `forge/docs/cost.toml` has no [[cost]] (it says plan `free` and "$0 a month"), and no decision record approves minute packs as the cost approval rule in standards/docs/cost.md asks. Write a forge decision record for buying minute packs (cost a month and a year at today's MR rate, why the free 400 minutes aren't enough, how to stop), add the [[cost]] with `every = "once"` and `decision` pointing at it, and ask Jim for the receipt through issues/human/record-actual-spend.md so an agent adds the actual [[spend]] with paid_by = "jim" (owed back to him). Fix the summary so it no longer says $0. Found by the cost actor's cost-drift audit of forge ([report](../audits/2026-11-29-cost-cost-drift.md)).
