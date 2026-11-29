# performance roadmap

Dates are targets. Each phase has a checkable gate and an issue file (listed under "Rollout" in [rules.md](rules.md#rollout)). The plan is [2026-11-performance-domain.md](plans/2026-11-performance-domain.md).

| Phase | Target | Outcome | Gate to leave it |
| --- | --- | --- | --- |
| 0. Write it down | Dec 2026 | This project, decisions [0001](decisions/0001-performance-domain.md) and [0002](decisions/0002-performance-testing.md), the rules, the `performance-reviewer` role and the performance actor. | Jim accepts both decisions |
| 1. Lab load | Dec 2026 | The `load` eval kind with oha, the `perf` task and loopback guard, starting with `tofu_state` (PERF-102 to PERF-104). `chores perf check` for bundle size, startup and query plans (PERF-701, 702, 704). | Load evals green for tofu_state; perf check green on main |
| 2. D1 rows and subrequests | Jan 2027 | `Server-Timing` counts behind `JIMHILLR_PERF`, seeded local D1, adopted by telemetry and pane (PERF-105 to PERF-107). | Each D1 Worker holds a rows-per-request budget |
| 3. Production numbers | Jan 2027 | The analytics read token (a credential change), the `workers-analytics` metric source, CPU, latency and quota evals, the 500-a-day probe cap (PERF-202 to PERF-205). | Every Worker's PERF evals have 7 days of results on pane |
| 4. Timed flows and faults | Spring 2027 | `@perf` Playwright tests from the cookbook's search on, faults under load, the PERF-101 baseline, game frame times and benchmarks (PERF-3xx to PERF-5xx). WEB-3xx text moves here once MR !24 lands. Trends on pane. | Every product with a time-bound requirement has a `@perf` test |
| 5. Own hardware | 2030s | The same budgets and evals run against our Oxide nodes through Flux; CPU and latency come from our own metrics instead of Cloudflare's. | The evals pass on both hosts during the move |
