---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

`docs/cost.toml` now records the lookup usage and the cap is header-based ([PR 1158](https://github.com/jimhillr/monorepo/pull/1158)), but the quota itself is still unknown: `standards/radar/limits.toml`'s `rapidapi_requests_per_month` has only a `free_note` and no `free` number, and nothing says whether the zillow-com1 free plan hard-stops or bills overage. The `rapidapi-free-plan` settings check in `standards/settings.toml` asks Jim for it. When he answers, set `free` and `checked` in `limits.toml`, and if the free plan bills overage, say so in free-tiers.md, since the guard lets requests run to the last one. Found by the homer actor's cost-drift audit: [report](../docs/audits/2026-12-05-homer-cost-drift.md).
