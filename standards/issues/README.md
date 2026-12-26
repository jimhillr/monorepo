# standards issues

One file per issue; the format is in
[standards/docs/issue-management.md](../../standards/docs/issue-management.md).

## Product strategy

See
[standards/docs/plans/2026-11-product-strategy.md](../docs/plans/2026-11-product-strategy.md)
(decision 0022, accepted). Phase 3's issues are added by phase 2.

## Web standard

Goal: every deployed site meets [web.md](../docs/web.md) (search,
agents, performance), checked by Lighthouse CI and `chores site-check`
([decision 0028](../docs/decisions/0028-web-checks.md)). Phase 1
lists the sites; phases 2 and 3 add the checks as warnings with a baseline
per site. Each site's own fixes are issue files in its project.

## Name check

See [standards/docs/name-check.md](../docs/name-check.md) (Jim,
2026-12-06). Phase 0 backfills records for names already live, by hand;
phase 1 adds the `chores name-check` helper; phase 2 makes the audit check
the records. Phases 1 and 2 don't wait on phase 0.
