---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-08
---

Report CI wall time, not just billed minutes (CI-101 and CI-102 in [ci.md](../../standards/docs/ci.md), [decision 0040](../../standards/docs/decisions/0040-ci-speed-and-full-suite.md)). Add a wall time mode to `chores forge minutes`: for Pull Request CI and Push Main CI/CD over the last week, the p50 and p90 from run creation (queue included) to the last required job, per workflow and per project job. Run it in the daily CI minutes job in `all-free-tier-usage.yml` (no new cron). A p90 over 10 minutes writes or updates an issue file in the slowest project; any run over 30 minutes writes a `fix`. Baseline on 2026-12-08: PR CI p50 12 and p90 106 minutes, main p50 7 and p90 22, nightly p50 17 and p90 35.
