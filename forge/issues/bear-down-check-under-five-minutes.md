---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Private GitHub / Phase 2: cheaper CI"
order: 21
added: 2027-01-02
---

Cut Bear Down's pull request check further. #2474 (2026-12-30) fixed the main cause, tests that redrew each other's sample seasons: successful runs took 22 minutes on average on 2026-12-30 and 7 to 13 since (9 runs sampled, 2026-12-31 to 2027-01-02, median 574 seconds). The 7-day figures in the [trend](../docs/research/2026-12-ci-minutes.md#how-the-minutes-are-trending) still include the slow runs for a few days.

1. Time the tasks of `mise run ci` in a sandbox: `chores creds runs --run <id>` shows it only as one step.
2. Move work that proves nothing about the change, such as long season runs, to a schedule, or make it faster. Never drop a check to save time.

$0. Done when the daily CI minutes check shows the job's median under 300 seconds for a week.
