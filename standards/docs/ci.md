# CI speed and what runs where

How fast CI must be, which tests may be picked rather than all run, and
what must pass before a deploy. The why, the options and the cost at
scale are in [decision 0040](decisions/0040-ci-speed-and-full-suite.md)
(Jim, 2026-12-08). How the tests themselves are written is in
[testing.md](testing.md); how CI runs each project's tasks is in
[mise.md](mise.md).

**Wall time** is from the push (or the gate's landing on main) to the
last required check finishing, queue time included: what Jim waits for.
The **full suite** is every test of every project: unit, integration,
end-to-end (Playwright) and ci-stage evals, what Nightly CI runs
([glossary](glossary.md#full-suite)).

Every rule names its enforcer and status. "Not yet" rules are followed by
hand, in review, until their issue lands.

## Speed (CI-1xx)

| Rule | What it says | Enforcer | Status |
| --- | --- | --- | --- |
| CI-101 | Pull request CI and the run on main SHOULD finish within 10 minutes of wall time. A p90 over 10 minutes over the last week becomes an issue file in the slowest project. | Daily wall time report ([issue](../../forge/issues/ci-wall-time-report.md)) | Not yet |
| CI-102 | Pull request CI and the run on main MUST finish within 30 minutes of wall time. A run over 30 minutes is a `fix` issue file, worked before new features in that project. | Daily wall time report | Not yet |
| CI-103 | Every job in a CI workflow sets `timeout-minutes` of 30 or less. A job that needs longer is split or sped up, never given a higher limit. Jobs that only wait on an environment approval are not affected: the wait happens before the job starts. | `chores` workflow check in the audit ([issue](../../forge/issues/ci-job-timeouts-30-minutes.md)) | Not yet |
| CI-104 | Make CI faster without running fewer tests first: prebuilt, sha-pinned tools ([forge decision 0006](../../forge/docs/decisions/0006-prebuilt-ci-tools.md)), caches, splitting long jobs and running only affected projects (CI-201). | Review | In force |

Nightly runs are exempt from CI-101 and CI-102, not from CI-103.

A change of documents only runs no CI
([forge decision 0024](../../forge/docs/decisions/0024-no-ci-for-docs-only-changes.md)),
and several to-dos of a project share one PR and so one run
([how much goes in one PR](pull-requests.md#how-much-goes-in-one-pr)).

A new check before merge has to earn its minutes, and `main` breaking now
and then is fine when it is repaired quickly
([forge decision 0023](../../forge/docs/decisions/0023-fix-main-fast-not-more-checks.md)).

## What runs where (CI-2xx)

| Rule | What it says | Enforcer | Status |
| --- | --- | --- | --- |
| CI-201 | On a pull request, every unit test of every project the change affects runs. Picking projects by the dependency graph in `affected.sh` is allowed, and so is counting a project's pass from an earlier push of the same pull request when its inputs are the same ([terms](mise.md#reusing-a-pull-requests-own-passes)); skipping, sampling or picking unit tests inside a project is not. | Review; `mise run ci` runs `cargo test` and `npm test` whole | In force |
| CI-202 | Integration, end-to-end and regression tests run in full on a pull request while the run stays under 10 minutes. Only when running them all would pass 10 minutes may a project pick the most relevant (by changed files, tagged paths or past failures), and the run's summary lists what it left out. | Review ([issue](../issues/ci-integration-test-selection.md)) | In force (no project picks yet) |
| CI-203 | Every landing on main runs the full suite. At most one main suite runs at a time: a newer landing replaces any suite still waiting, and the running one always finishes (no cancel-in-progress, Jim 2026-12-08). | `push-main.yml` ([issue](../../forge/issues/ci-main-full-suite-before-deploy.md)) | Not yet (main is deploy-only since 2026-12-06) |
| CI-204 | Nightly CI runs the full suite, including every test a pull request or main run left out under CI-202. | `nightly-ci.yml` | In force |
| CI-205 | No speed change lowers a project's line coverage (COV-002). | Nightly coverage ratchet | Not yet |

## Deploys (CI-3xx)

| Rule | What it says | Enforcer | Status |
| --- | --- | --- | --- |
| CI-301 | A deploy goes out only from a main SHA whose full suite passed: the push deploy, the nightly deploy and a rollback to an earlier SHA alike. A rollback to a SHA without a green full suite reruns it first. | `push-main.yml` and `deploy-check.sh` ([issue](../../forge/issues/ci-main-full-suite-before-deploy.md)) | Not yet |
| CI-302 | A deploy after a replaced or cancelled main run also deploys every project that run would have, so no landing is left undeployed. | `deploy-check.sh` | Not yet |
| CI-303 | The only exception to CI-301 is a break-glass deploy Jim starts ([runbook](../../reliability/docs/runbooks/break-glass-deploy-unlanded-commit.md)). | `chores deploy-ref` | In force |

## Coverage (COV-002)

COV-001 in [testing.md](testing.md#code-coverage) sets the 85% minimum.
COV-002 is the ratchet beside it: a project's nightly line coverage may
not fall more than 0.5 percentage points below its recorded best, so
tests aren't deleted to go faster. Its baseline goes up when coverage
does, like `docs/quality.toml` for code quality. Warning until Jim makes
it an error ([issue](../issues/coverage-ratchet.md)).
