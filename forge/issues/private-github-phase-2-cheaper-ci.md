---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Private GitHub / Phase 2: cheaper CI"
order: 20
added: 2026-12-06
---

Cut PR CI from about 2,800 billable minutes a day ([plan](../docs/plans/2026-12-private-github.md), [decision 0009](../docs/decisions/0009-private-github.md)). Land decision 0006's CI speed phases (ci-speed-phase-1 to 4 issues) so every CI and CD step is a pinned prebuilt binary that runs on the smallest runner or a scratch image (plan, "Design principles for CI and CD", points 1 to 3), then: never run PR CI on draft PRs (run only when a change is ready and again only when its head changes, newer head cancels the older run); cap ready-PR volume at `<= 13/day` (`prs_per_day = 13` in `standards/reviewers.toml`, Jim 2026-12-15); ensure `lefthook` (`standards/scripts/hooks.sh`) runs all the same checks as PR CI (`//:audit`, `licenses`, `quality`, `evals`, `secrets`, `deps`, `workflows`, `agent-skills`, project `ci`) so CI fails rarely; run only changed projects; Nightly CI only for projects changed since their last green run; Nightly coverage weekly. Done when a week of PR CI averages under 5 runner minutes a change at <= 13 ready PRs/day (within 2,000 private minutes/month), recorded in the minutes ledger.

Done so far (checked against main 2026-12-20): PR CI skips draft PRs and cancels an older run for a newer head (`pull-request-ci.yml`); `prs_per_day = 13`; Nightly CI and coverage run weekly; the 10x macOS/Android downloads are off PRs (#1703); `chores tools` and `forge/ci/tools.lock` exist ([ci-speed-phase-1](../docs/issues/ci-speed-phase-1-chores-tools.md), store still to do). Left: the tool store and pinned fetches, switching jobs onto the CI image (the image landed 2026-12-23, [ci-shared-container-image](ci-shared-container-image.md)), lock-keyed caches, confirming lefthook parity, nightly CI only for projects changed since their last green run, and the week of measurements.
