---
kind: todo
priority: priority
tags: [agent-generated]
epic: "performance / Phase 1: budgets and the offline check"
order: 0
added: 2026-11-29
---

Add `docs/performance.toml` to every project with a `wrangler.toml` or a site in `standards/web.toml`: one `[[budget]]` per Worker or site with its endpoints (path, read or write, `max_ms`) and the baselines PERF-302 compares against, seeded from today's measured values (bundle bytes from `wrangler deploy --dry-run --outdir`, startup time from wrangler's upload output). Rules: [rules.md](../rules.md) PERF-001 and PERF-002. Plan: [2026-11-performance-domain.md](../plans/2026-11-performance-domain.md).
