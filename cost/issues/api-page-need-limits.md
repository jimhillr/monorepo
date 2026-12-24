---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Site-only API protection / Phase 5: every product API"
order: 50
added: 2026-12-23
---

Phase 5 of the [site-only API protection plan](../docs/plans/2026-12-site-only-api-protection.md) ([cost decision 0006](../docs/decisions/0006-site-only-apis-bounded-per-client.md), point 1). Each `site-only` and `flags` endpoint in a product's `docs/api.toml` declares what one open page needs: `page_reads_per_minute` and, once per file, `page_passes_per_hour`. `cost api-check` gains API-011: a `site-only` or `flags` endpoint without its page need fails, and so does one whose Worker's limits (read from the `pay_gate` parameters the Worker passes) are more than the page's need plus half per pass or six pages' worth and room for reloads per client. Rewrite the categories table in [api.md](../docs/api.md) to say a site pass is bound to its client and limited to the page's need, and add Bear Down's numbers as the example. Blue Eel's API ([sparkhill/docs/api.toml](../../sparkhill/docs/api.toml)) declares its own; its learner routes allow a classroom behind one school router (SPK-T9), so its per-client figure is a classroom's worth and says why. $0, about 1 session.
