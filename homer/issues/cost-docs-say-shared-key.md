---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

Decision 0001 was accepted on 2026-11-29 with option B, one shared RapidAPI key held in a Worker secret, but three cost documents still describe option A or the CLI alone: `docs/cost.toml` (reviewed 2026-11-26) says "The user supplies the key" and "run by hand only"; [mission.md](../docs/mission.md) says lookups use "their own free RapidAPI key, never ours" and "no server-side key until a decision record says why"; and the RapidAPI section of [free-tiers.md](../../standards/docs/free-tiers.md#rapidapi-zillow-data-for-homer-free-plan-only) says homer calls the API "with a key the user supplies". A reader of any of them would price the web UI at zero quota pressure, which decision 0001 says is wrong at 5x and 100x users. Reword all three to the decision (one key, Jim's, shared by the CLI and the site, capped below the free quota), set `reviewed` to the day you check it, and note in `cost.toml` that the site is not built yet. The mission change needs Jim's review (its header says so), so open it as its own small PR. Found by the homer actor's cost-drift audit: [report](../docs/audits/2026-12-05-homer-cost-drift.md).
