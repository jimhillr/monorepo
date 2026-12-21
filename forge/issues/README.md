# forge issues

One file per issue ([issue management](../../standards/docs/issue-management.md)).

## CI minutes

Quick cuts to the minutes CI bills today, biggest first, while the
[private GitHub plan](../docs/plans/2026-12-private-github.md) moves CI off
forge runners in phases. Measured 2026-11-29 to 12-05: about 28,500 billed
GitHub minutes a week; these cuts take about 10,000 of them
([2026-12-ci-minutes](../docs/research/2026-12-ci-minutes.md)). Measure each
cut before and after with `chores forge minutes`, and lower its numbers in
[ci-budgets.toml](../ci-budgets.toml) in the same PR.

## Stacked pull requests

The gate lands stacks bottom first and merges an upper change from the
landed lower change's head, so nobody re-merges main
([decision 0011](../docs/decisions/0011-stacked-pull-requests.md)). These
finish it: the live check first, then the CI fallback and a re-pushed lower
change.

## GitHub limits (forge decision 0019)

GitHub limited us three times on 2026-12-19 and 12-20. These to-dos put
every GitHub caller inside the limits GitHub documents, make a limit
answer stop the caller for as long as GitHub asks, and show the numbers
in pane ([decision 0019](../docs/decisions/0019-github-inside-its-documented-limits.md),
[GitHub's documented limits](../docs/research/2026-12-github-limits.md),
[callers audit](../docs/research/2026-12-github-callers.md)). Work them in
`order`; the gate's poll slows down only after its webhook answers first
and failed deliveries are redelivered.
