---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-12
---

The bug bounty program Jim accepted on 2026-11-28 ([risk decision 0001](../docs/decisions/0001-bug-bounty-program.md), [plan](../docs/plans/2026-11-bug-bounty.md)) has none of its phases 1 to 4 built: `SECURITY.md` still says "there is no bounty", there is no hall of fame, no `standards/docs/security/advisories/` folder, no `standards/money/bounty-shares.toml` and no triage runbook, and no issue file tracks them. Jim, 2026-12-12, wants high-risk findings from the monthly adversarial review stored in this system, so build it: split the plan's phases into one issue file each (policy and hall of fame; `security.txt` fields and the SEC check; share file, accrual in `cost money` and triage runbook; opening the program), keeping payouts off GitHub Sponsors as "GitHub is only a forge" now requires (0001 point 8 names it, so the amending decision in [private-channel-for-unfixed-findings](private-channel-for-unfixed-findings.md) picks another seat). $0 until revenue; at most 1% of revenue after.
