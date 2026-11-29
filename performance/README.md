# performance

A dev-plane tooling project. It owns how fast every jimhillr service and site is: the budgets each one keeps (Worker CPU, startup, bundle size, latency, cold starts, storage queries, page speed), how each budget is measured, and catching a change that makes one worse. Budgets are evals: load evals on a local Worker, timed Playwright flows, and production watched (never loaded) through Cloudflare analytics. It runs no service of its own.

- Mission and vision: [docs/mission.md](docs/mission.md)
- Roadmap: [docs/roadmap.md](docs/roadmap.md)
- Rules: [docs/rules.md](docs/rules.md) (PERF IDs, and WEB-3xx for sites)
- Decisions: [0001 A performance domain](docs/decisions/0001-performance-domain.md), [0002 Performance testing tools](docs/decisions/0002-performance-testing.md)
- Plans: [a performance domain](docs/plans/2026-11-performance-domain.md)
- Issues: [docs/issues](docs/issues)
- User docs: [docs/user/README.md](docs/user/README.md)
- Reviewer: `performance-reviewer` (Jim) over `performance/**` and `standards/perf.toml`
- Works with: [web standard](../standards/docs/web.md) (Lighthouse CI, WEB-3xx), [evals](../standards/docs/evals.md) (`http` and `metric` evals), [cost](../standards/docs/free-tiers.md) (per-day quotas), [deploy](../deploy/README.md) and operate (paging when requests fail)
