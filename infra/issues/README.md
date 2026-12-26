# infra issues

One file per issue; the format is in
[standards/docs/issue-management.md](../../standards/docs/issue-management.md).

## Infrastructure as code

See [standards/docs/decisions/0007-infrastructure-as-code.md](../../standards/docs/decisions/0007-infrastructure-as-code.md)
(accepted by Jim, 2026-11-26). One group per phase; phase 1 needs the
Auth0 credentials human issue first. We fix bugs found in `terrars`
upstream (Jim, 2026-11-26).

## Resource cleanup

See [standards/docs/plans/2026-11-resource-cleanup.md](../../standards/docs/plans/2026-11-resource-cleanup.md)
(approved by Jim, 2026-11-26; Part 6 and phase 5, onboarding every live
resource to IaC, added in PR #674). One group per phase.

## Project isolation

See [decision 0026](../../standards/docs/decisions/0026-project-isolation.md)
and [standards/docs/project-isolation.md](../../standards/docs/project-isolation.md).
One `issues/write-isolation-guide.md` per project, in any order (products first);
`telemetry/docs/isolation.md` is the example. The last issue,
`standards/issues/project-isolation-strict-audit.md`, makes the check fail instead of warn.

## Every name can change

See [standards/docs/name-mutability.md](../../standards/docs/name-mutability.md)
(Jim, 2026-12-19,
[standards decision 0048](../../standards/docs/decisions/0048-every-name-can-change.md)).
Phase 1 (the audit and `chores resource-id`) comes first: until it lands,
no new Pages project. Phases 2 and 3 don't wait on it; phase 4 needs the
baseline from phase 1, and moves Workers and Pages projects only after
phase 2.
