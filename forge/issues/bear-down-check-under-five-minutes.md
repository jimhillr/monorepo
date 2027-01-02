---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Private GitHub / Phase 2: cheaper CI"
order: 21
added: 2027-01-02
---

Find what makes Bear Down's pull request check slow, and cut it. The `bear_down` job used 1,831 billed minutes in the 7 days to 2027-01-01, second only to Blue Eel's: the 7-day median was 335 seconds when read on 2026-12-30 and 809 on 2027-01-01, when the p90 was 1,610 ([how the minutes are trending](../docs/research/2026-12-ci-minutes.md#how-the-minutes-are-trending)).

1. Read where the time goes. `chores creds runs --run <id>` times each step, but nearly all of it is one step, `mise run ci`, so time its tasks in a sandbox. The cause is not known yet; the calculator's season tests are a guess.
2. Move work that proves nothing about the change, such as long season runs, to a schedule, or make it faster. Never drop a check to save time.

$0. Done when the daily CI minutes check shows the job's median under 300 seconds for a week.
