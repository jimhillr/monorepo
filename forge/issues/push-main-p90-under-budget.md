---
kind: todo
priority: priority
tags: [agent-generated]
epic: CI minutes
added: 2026-12-24
---

Bring Push Main CI/CD's p90 job back under its 420 second budget in [ci-budgets.toml](../ci-budgets.toml); it was 430 on 2026-12-23 and 543 on 2026-12-30. [Measured on 2026-12-30](../docs/research/2026-12-deploy-builds.md): the release compile is 46% of the project jobs' minutes, and five projects are nearly all of it.

A deploy now restores every folder its release compiles (`RELEASE_BUILDS`, [mise-projects.yml](../../.github/workflows/README.md#mise-projectsyml-reusable)). In a sandbox that took 54% off `pane/cloudflare`'s compile and 35% off Blue Eel's and Bear Down's.

1. Compare a week of `mise run release` steps with the averages of 2026-12-30: `pane/cloudflare` 365 seconds, `sparkhill/blue_eel_manage_worker` 444, `bear_down/cloudflare` 265. The first deploy after a lockfile or Rust change is still cold.
2. The new entries add about 1 GB to the Actions cache ([actions-storage-by-name](actions-storage-by-name.md)). If the daily trim starts deleting caches used that day, take out the folder that saves least for its size: Blue Eel's web app saves about 30 seconds for 261 MB.
3. `operate/job_runner` and `bear_down/live` compile inside Docker (516 and 273 seconds), where that cache doesn't reach. They are the slowest left.

Never let a pull request's build reach a deploy (SEC-008): reuse only what `main` built. Bear Down's data step, 27% of the minutes, is not part of this: [verifiable-4](../../bear_down/issues/verifiable-4-retire-the-simulator.md) and the `*-between-deploys` to-dos take it out. $0. Done when the daily check has passed this line for a week without raising the budget.
