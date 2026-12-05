---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Web UI / Phase 3: look up with the shared key"
order: 30
added: 2026-11-28
---

Build the hard cap that [decision 0001](../docs/decisions/0001-web-ui-data-source.md) requires before any lookup ships: one Durable Object on SQLite storage (included in Workers Free), in a small Worker on homer's own account scope, that counts every lookup atomically before it is made and refuses once the month's count reaches 80% of the free quota or RapidAPI's last `x-ratelimit-requests-remaining` says 20% or less is left. Take the quota from RapidAPI's `x-ratelimit-requests-limit` header (allow one lookup a month until the header has been seen), since the free plan's number isn't in the repo yet. Add the three fair-share limits the decision's 2026-12-05 amendment sets instead of Turnstile, which standards decision 0020 rejected: a per-visitor limit (3 lookups a day by a salted IP hash kept only for that day), a daily share for everyone (the month's remaining cap divided by the days left) and a same-origin `POST` check with no CORS headers. No Turnstile and no script from another site. A checked-in file that only Jim changes may lower the cap; nothing raises it automatically. Reuse the `homer_core` quota rules for the header math. Test the counter with unit tests and a `wrangler dev` test that proves the 81st percent, the 4th daily lookup for one visitor, a lookup past the day's share and a cross-origin request are all refused, add it to `docs/cost.toml` and `docs/threat.toml`, and add it to the free-tier guards in `standards/docs/free-tiers.md`. See the [roadmap](../docs/roadmap.md).
