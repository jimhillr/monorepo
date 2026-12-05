---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

Nothing in the repo says how many requests the zillow-com1 free plan allows. `standards/radar/limits.toml`'s `rapidapi_requests_per_month` has only a `free_note` and no `free` number, and `docs/cost.toml` has no `[service.usage]`, so `cost check` (0 findings for homer on 2026-12-05) can never raise COST-005, and the [lookup cap](web-ui-lookup-cap.md) must stop at "80% of the free quota" with no number to take 80% of. Read the plan's quota, its rate limit and whether the free plan hard-stops or bills overage from the API's public RapidAPI pricing page (an agent with network access can; this audit's sandbox could not reach rapidapi.com, and no workflow may use the key, FT-002), set `free` and `checked` in `limits.toml`, add `rapidapi_requests_per_month` usage to `docs/cost.toml` (a handful a month for the CLI today), and say in decision 0001 what the cap's number is. If the free plan bills overage, say so in free-tiers.md, since the CLI's guard lets requests run to the last one. Found by the homer actor's cost-drift audit: [report](../docs/audits/2026-12-05-homer-cost-drift.md).
