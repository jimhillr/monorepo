---
kind: todo
priority: priority
tags: [agent-generated]
epic: CI minutes
added: 2026-12-24
---

Check that [reusing a pull request's own passes](../../standards/docs/mise.md#reusing-a-pull-requests-own-passes) works on GitHub and saves what it should. Its first runs are the test, since no thread can start one:

1. Read the `plan` job summary of the first pull requests with a second push. "Compared with" should say "the merge it tested". If it only ever says "its head and main's commits since", GitHub's `referenced_workflows` doesn't name the merge commit for our runs: record the tested commit in Pull Request CI's `run-name` and read it from there ([ci_passes.rs](../../chores/src/ci_passes.rs)). That fallback is as safe but reuses about half as much.
2. A landing's Push Main CI/CD run should list only projects that deploy.
3. After a week, compare Pull Request CI and Push Main CI/CD in the daily CI minutes check with [ci-budgets.toml](../ci-budgets.toml) (Pull Request CI was projected at 104,460 of 90,000 minutes on 2026-12-23), and lower the budgets to what they now need.

In a replay of 35 later pushes on 17 branches (2026-12-12 to 12-22), 166 of 246 project jobs repeated an earlier pass and 68 (28%) had the same inputs; first pushes save nothing, so the share of all jobs is lower. Done when the daily check has passed both lines for a week.
