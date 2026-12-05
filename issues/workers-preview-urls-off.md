---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Only `tofu_state` and `pane` set `preview_urls = false`. `secrets/broker`, `forge/merger` and `telemetry` leave it unset, and Wrangler then follows `workers_dev` (on), so each uploaded version gets its own public preview URL that runs that old code with today's secrets and bindings. For the broker that means an old `/mint` stays callable after a fix ships, and for any Worker a rollback isn't the end of the old version. Set `preview_urls = false` in those three, and add an audit rule (FT or THR, beside FT-005) that every `wrangler.toml` with a `main` sets it, unless its threat model lists a preview surface. Check in the dashboard (Worker > Settings > Domains & Routes) that no old preview URLs stay enabled. Found by the [services audit](../standards/docs/audits/2026-11-29-services-pattern-drift.md#3-old-versions-stay-callable), finding 3.
