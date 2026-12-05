# performance mission

Every jimhillr service and site stays fast for its users and inside the free plans' limits, and a change that makes it slower is caught before it merges.

## Why

Jim, 2026-11-28: "How are we handling performance testing? We need to add a tech solution for that?" Then Jim, 2026-11-29: "Do we have a performance domain?" The coordinator answered that we didn't: web performance sat inside the web standard (WEB-3xx, Lighthouse CI and `chores site-check`), and nothing owned backend performance. Jim: "Yes" to creating one.

Backend speed matters more here than in most places because we run on Workers Free. A Worker that takes more than 10 ms of CPU doesn't get slower, its request fails. A bundle over 3 MB doesn't deploy. Twelve Workers and a dozen sites already run on that plan, and the management apps, the secrets broker and the deploy domain's Worker are all coming. Nobody was watching how close any of them are.

## Vision (10 years)

Every service and site has a budget for what its users wait for and for what the platform allows, written next to its code. CI catches regressions before merge with load evals on a local Worker and exact checks (sizes, startup, query plans, instruction counts), and production evals measure the rest (CPU, latency, Core Web Vitals) every day. When we move hosting to our own Oxide hardware through Flux, the same budgets and evals move with it unchanged, because they describe what users get, not what one vendor reports.

## What success looks like

- Every Worker route has a load eval, every Worker has CPU and latency evals, and every budget is tied to a requirement.
- No request fails for CPU, memory or subrequest limits, and every Worker keeps half of each limit in reserve.
- A slower build, a bigger bundle or a full table scan fails the MR that caused it, with a clear message.
- Red performance evals become issue files and are worked like any other, so the trend only improves.

## Out of scope

- Per-day and per-month quotas (requests a day, CI minutes): the cost domain.
- Alerts and paging when something is down: the operate domain.
- Search and agent readiness: the web standard.
