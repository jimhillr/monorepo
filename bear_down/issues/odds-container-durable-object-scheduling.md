---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Odds on events / Phase 7: Start on a final"
order: 71
added: 2026-12-21
---

Move the odds Container (`[[containers]]` in `live/wrangler.toml`, resource `jhr-cp-p1-vkhaar0b`) to Cloudflare's Durable Object scheduling (`scheduling_policy = "durable_object"`). Wrangler 4.176 warns that the default policy the Container uses today is deprecated, though it still deploys: "Migrate to Durable Object scheduling. Existing applications need code changes and a replacement application". It isn't done yet because workers-rs 0.9's container API (`State::container()`, `start`, `get_tcp_port`) has no way to pick a named image from `ctx.container.images`, which that policy needs, and the instance type and cap move from the config into the start call. When workers-rs supports it (or with a small JS glue), make a new application with a new resource ID (NAM-202) and its record in `docs/resources/`, move the Oddsmaker's start to it, retire the old one through [resources.md](../../standards/docs/resources.md), and keep FT-007's instance count meaningful for the new shape (`standards/scripts/free-tiers.sh`). Cost: $0 now, at 5x and at 100x (same Container use). Plan: [2026-12-odds-compute-on-final](../docs/plans/2026-12-odds-compute-on-final.md).
