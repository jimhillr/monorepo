# forge issues

One file per issue ([issue management](../../../standards/docs/issue-management.md)).

## CI minutes

Cut the minutes our CI bills, biggest first, and keep them down. Goal:
about half of today's 28,500 billed GitHub minutes a week, then under
GitHub Free's 2,000 a month with the runner-free design of the private-repo
plan (PR 1255). The measurements and the reasons are in
[2026-12-ci-minutes](../research/2026-12-ci-minutes.md). Measure each cut
before and after with `chores forge minutes`, and lower its numbers in
[ci-budgets.toml](../../ci-budgets.toml) in the same PR.
