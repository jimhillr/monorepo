---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Web UI / Phase 3: look up with the shared key"
order: 30
added: 2026-11-28
---

Build the hard cap that [decision 0001](../docs/decisions/0001-web-ui-data-source.md) requires before any lookup ships: one Durable Object on SQLite storage (included in Workers Free), in a small Worker on homer's own account scope, that counts every lookup atomically before it is made and refuses once the month's count reaches 80% of the free quota or RapidAPI's last `x-ratelimit-requests-remaining` says 20% or less is left. Add the per-visitor limit (3 lookups a day by a salted IP hash kept only for that day) and a Cloudflare Turnstile check. The cap numbers live in one checked-in file that only Jim changes; nothing raises them automatically. Reuse the `homer_core` quota rules for the header math. Test the counter with unit tests and a `wrangler dev` test that proves the 81st percent and the 4th daily lookup are refused, add it to `docs/cost.toml` and `docs/threat.toml`, and add it to the free-tier guards in `standards/docs/free-tiers.md`. See the [roadmap](../docs/roadmap.md).
