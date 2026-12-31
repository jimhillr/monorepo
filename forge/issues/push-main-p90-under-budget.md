---
kind: todo
priority: priority
tags: [agent-generated]
epic: CI minutes
added: 2026-12-24
---

Bring Push Main CI/CD's p90 job back under its 420 second budget in [ci-budgets.toml](../ci-budgets.toml); it was 430 on 2026-12-23 and 543 on 2026-12-30. [Measured on 2026-12-30](../docs/research/2026-12-deploy-builds.md): the release compile is 46% of the project jobs' minutes, and five projects are nearly all of it.

1. The likely cause: `mise-projects.yml` caches only `${{ matrix.project }}`'s own `target/`, while `sparkhill/blue_eel_manage_worker` compiles `../blue_eel` and `../blue_eel_bevy`, `pane/cloudflare` compiles `../web`, and `bear_down/cloudflare` compiles the `bear_down` workspace. Prove it on `pane/cloudflare` first: let a project name the extra folders its release compiles, cache them from `main` only, and compare a week of release steps (365 seconds average before).
2. The Actions cache is over its budget ([actions-storage-by-name](actions-storage-by-name.md)), so measure each new entry's size and keep it only if it saves more than it pushes out.
3. `operate/job_runner` and `bear_down/live` compile inside Docker (516 and 273 seconds), where that cache doesn't reach. Look at them after step 1.

Never let a pull request's build reach a deploy (SEC-008): reuse only what `main` built. Bear Down's data step, 27% of the minutes, is not part of this: [verifiable-4](../../bear_down/issues/verifiable-4-retire-the-simulator.md) and the `*-between-deploys` to-dos take it out. $0. Done when the daily check has passed this line for a week without raising the budget.
