---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

`secrets/broker`, `forge/merger`, `forge/reviewer` and `telemetry` leave `preview_urls` unset (the Cloudflare account showed preview URLs on for all four on 2026-12-09), and Wrangler then follows `workers_dev` (on), so each uploaded version gets its own public preview URL that runs that old code with today's secrets and bindings. For the broker that means an old `/mint` stays callable after a fix ships, and for any Worker a rollback isn't the end of the old version. Set `workers_dev` and `preview_urls = false` explicitly in those four. The audit rule now exists: THR-013 (["Public surfaces" in security.md](../standards/docs/security.md#public-surfaces)) warns in the audit, and the weekly [All Public Surfaces](../.github/workflows/all-public-surfaces.yml) run stays red until the account shows them off. Check in the dashboard (Worker > Settings > Domains & Routes) that no old preview URLs stay enabled. Found by the [services audit](../standards/docs/audits/2026-11-29-services-pattern-drift.md#3-old-versions-stay-callable), finding 3.
