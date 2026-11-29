# performance roadmap

Dates are targets. Each phase has a checkable gate. The plan is [2026-11-performance-domain.md](plans/2026-11-performance-domain.md), the rules are in [rules.md](rules.md).

| Phase | Target | Outcome | Gate to leave it |
| --- | --- | --- | --- |
| 0. Write it down | Dec 2026 | This project, [decision 0001](decisions/0001-performance-domain.md), the rules, the `performance-reviewer` role and the performance actor. | Jim accepts decision 0001 |
| 1. Budgets and the offline check | Dec 2026 | `docs/performance.toml` in every deploying project, seeded from today's measured values. `chores perf check` (PERF-001, 002, 102, 103, 204, 302) in `mise run //:audit`. WEB-3xx text moves here once GitLab MR !24 lands. | Perf check green on main for every deploying project |
| 2. Production numbers | Jan 2027 | The eval engine's `metric` kind gains a `workers-analytics` source (CPU p99, duration p95 per Worker, from Cloudflare's GraphQL analytics) and `http` evals gain `cold_max_ms`. Every endpoint in `performance.toml` has its eval. | Every PERF eval has a result on pane for 7 days |
| 3. Benchmarks and trends | Spring 2027 | Hot-path benchmarks for the shared libraries (PERF-303), run by the performance actor. Pane shows each Worker's CPU and latency against its budget over time. | Every shared-plane library on a request path has a benchmark |
| 4. Own hardware | 2030s | The same budgets and evals run against our Oxide nodes through Flux; CPU and latency come from our own metrics instead of Cloudflare's. | The evals pass on both hosts during the move |
