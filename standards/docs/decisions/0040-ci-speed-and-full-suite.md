# 0040. CI under 10 minutes, never over 30, and the full suite before every deploy

- Status: Proposed
- Decided by: Jim (on merging the pull request that adds this record)
- Date: 2026-12-08
- Asked by: Jim, 2026-12-08: "We should set a standard that CI should run
  faster than 10 minutes and MUST be faster than 30 minutes. All unit
  tests should run without sacrificing code coverage..integration or
  regression testing can have smart algorithms so that it runs tests that
  are most relevant to the changes made but we should run all for as long
  as we are below the thresholds. Every test should eventually be run
  nightly and every test should run on merge to main at this time, but we
  can likely cancel a test run on main if another starts. We basically
  just want the full suite to always run before a deploy."
- Standard: [ci.md](../ci.md) (CI rules)
- Builds on: [0001](0001-deploy-feedback-loop.md) (deploy only main that
  passed CI), [forge decision 0006](../../../forge/docs/decisions/0006-prebuilt-ci-tools.md)
  (prebuilt, sha-pinned CI tools),
  [the CI minutes research](../../../forge/docs/research/2026-12-ci-minutes.md)
- Supersedes: the *deploy-only* push to main (Jim, 2026-12-06,
  `chores main-deploy` in [mise.md](../mise.md#deploys)), which skipped
  `mise run ci` on main when the landed PR's checks had passed

## Context

On 2026-12-08 Blue Eel's pull request CI took 30 to 60+ minutes, one run
over 100. Three causes stacked up:

- `npx playwright install --with-deps` pulled about 180 Ubuntu packages
  from a slow mirror, 6 to 47 minutes per web job (PR 1335 trims it to
  Chromium and adds job timeouts).
- An 11-PR stack started about 120 jobs at once against GitHub Free's 20
  concurrent jobs, so the PR Jim approves next waited behind the rest
  ([issue](../../../issues/ci-stacked-pr-fan-out.md)).
- No job had a timeout, so a stuck job could hold a runner for GitHub's
  default 6 hours.

Measured from the last 100 completed runs of each workflow (2026-12-08):

| Workflow | Successful runs | Wall time p50 | p90 | Max |
| --- | ---: | ---: | ---: | ---: |
| Pull Request CI | 58 | 12 min | 106 min | 115 min |
| Push Main CI/CD | 61 | 7 min | 22 min | 56 min |
| Nightly CI (every project) | 10 | 17 min | 35 min | 35 min |

The latest nightly run, the closest thing to a full suite today, was 64
jobs, about 199 billed minutes, and its longest job took 31 minutes.

There was no written limit on how long CI may take, nothing said which
tests may be skipped to go faster, and since 2026-12-06 a landing on main
could deploy without running the tests again on main.

## Decision

1. **Speed limits.** CI SHOULD finish within 10 minutes and MUST finish
   within 30, measured as wall time from the push (or landing) to the
   last required check, queue time included. This holds for pull request
   CI and for the run on main. Nightly runs are exempt from the wall time
   limit but not from the job limit (point 2).
2. **No job runs past 30 minutes.** Every CI job has `timeout-minutes`
   of 30 or less, so a slow mirror or a hung test fails fast instead of
   holding a runner. A job that needs longer is split, not raised.
3. **Unit tests are never trimmed.** Every unit test of every project a
   change affects runs on every PR push. Picking projects with the sound
   dependency graph in `affected.sh` stays (a test whose code didn't
   change in any way can't change its result), but no unit test inside a
   picked project is skipped, sampled or ordered away, and no speed-up
   may lower a project's line coverage.
4. **Integration, end-to-end and regression tests run in full while CI
   is under 10 minutes.** Only when running them all would push a run
   past the 10-minute SHOULD may a project pick the most relevant ones
   (by the files changed, a test's tagged paths, or past failures), and
   the pick is recorded in the run's summary. Every test left out of a PR
   run still runs on main and nightly (points 5 and 6).
5. **Main runs the full suite on every landing.** The full suite is every
   test of every project (unit, integration, end-to-end and ci-stage
   evals), what Nightly CI runs today. Only one main suite runs at a time:
   a newer landing replaces any suite still waiting, and may cancel the
   one running. We keep the running one by default so a busy afternoon
   can't cancel every run and starve deploys; cancelling is allowed when
   the next run starts within the 30-minute limit.
6. **Every test runs nightly.** Nightly CI runs the full suite, including
   any test a PR or main run picked out under point 4.
7. **The full suite passes before any deploy.** A deploy, the nightly
   one and a rollback included, goes out only from a main SHA whose full
   suite passed. A deploy from a later suite also deploys what a replaced
   or cancelled run would have. The break-glass path in the
   [reliability runbook](../../../reliability/docs/runbooks/break-glass-deploy-unlanded-commit.md)
   stays the only exception.
8. **Measured and ratcheted.** A daily job reports the wall time p50 and
   p90 of PR and main CI beside the CI minutes report; a p90 over 10
   minutes becomes an issue file in the slowest project, and a run over
   30 minutes is a FIX. Nightly coverage per project may only go up
   (COV-002), the same ratchet as code quality.

The rules, each with its enforcer and status, are in [ci.md](../ci.md).

### How it fits the existing rules

- **Compile only changed Rust** stays the rule for pull requests. Main
  now builds everything on each landing because Jim asked for the full
  suite there "at this time"; caches and prebuilt tools keep it cheap.
- **Prebuilt, sha-pinned CI tools** (forge decision 0006, the
  `ci-speed-phase-*` issues) and a cached Playwright browser
  ([issue](../../../issues/ci-cache-playwright-browsers.md)) are the main
  ways to get under 10 minutes without trimming tests.
- **Live deploys only from SHAs on main** is unchanged; this adds "whose
  full suite passed".
- **No Python** is unaffected: the wall time report and checks are
  `chores` commands.

## Options considered

1. **Keep deploy-only on main** (2026-12-06). Cheapest, but a landing
   deploys code whose combination with the rest of main was never tested
   on main, which Jim now rules out.
2. **Full suite on every landing, never cancelled.** Every landing tested
   and deployed on its own, but at 30+ landings a day the main suites
   alone would fill GitHub's 20 job slots for hours and push PR CI past
   30 minutes.
3. **Full suite on main, one at a time, newer landings replace waiting
   runs (chosen).** Every deploy is preceded by a green full suite on the
   SHA it ships, and cost and runner use are capped at about one suite at
   a time.
4. **Full suite nightly only, deploy once a day.** Cheapest full-suite
   option, but a fix waits up to a day to go live.

## Cost at scale

Today Push Main bills about 7,500 GitHub minutes a week (before
deploy-only), and a full suite is about 64 jobs and 200 billed minutes.
With about 34 landings a day and one suite at a time, we expect 20 to 25
full suites a day on main, about 30,000 billed minutes a week, so about
22,000 more a week than before deploy-only. The repo is public, so GitHub
Actions minutes cost $0; the
[private GitHub plan](../../../forge/docs/plans/2026-12-private-github.md)
prices them at roughly 1.4 cents a minute.

| | Now (about 37 projects, 64 jobs a suite) | 5x (about 185 projects, 320 jobs) | 100x (about 3,700 projects, 6,400 jobs) |
| --- | --- | --- | --- |
| Money a month | $0 while public; about $1,300 more if private | $0 while public; one suite takes about 50 minutes on 20 slots, so main runs suites back to back (about 1,000 billed minutes each, about 30 a day): about $12,000 a month if private | Only possible on our own runners (private GitHub plan phase 4, then Flux); about $0 in minutes, hardware priced there |
| Tightest free limit | GitHub Free's 20 concurrent jobs: a main suite takes 64 of them in waves, so PRs queue behind it for about 10 minutes a landing | 20 concurrent jobs: the full suite alone breaks the 30-minute MUST, so it needs sharding, bigger runners or our own runner before 5x | Concurrency and the 10 GB Actions cache; the full suite needs test-level selection on main too, which this decision would have to revisit |
| Claude Code effort | Five follow-up issue files, each one small PR | Ongoing speed work per project to stay under 10 minutes, a few PRs a week | A standing CI speed actor; the full suite on main becomes the exception |

## Downsides

- **PR CI gets slower before it gets faster.** Every main suite takes up
  to 64 of the 20 concurrent job slots, so PRs that start during one wait.
  The stacked-PR fan-out fix and job priorities are how we pay that back.
- **Deploys get later.** A fix lands, then waits for a full suite (17 to
  35 minutes today) before it goes live, instead of deploying straight
  after the landing.
- **Some runs break the MUST today.** Nightly's p90 is 35 minutes and its
  longest job 31; those must be split or sped up before the 30-minute job
  timeout is turned on, or they will fail.
- **More minutes.** About 22,000 more billed minutes a week, free while
  the repo is public and about $1,300 a month once private.

## Consequences

- New rules in [ci.md](../ci.md) (CI-1xx speed, CI-2xx what runs where,
  CI-3xx deploys, COV-002); [testing.md](../testing.md) points to them.
- [mise.md](../mise.md#deploys)'s deploy-only section is superseded and
  goes away with the main full suite issue.
- Follow-up work, as issue files:
  [main runs the full suite before deploys](../../../forge/issues/ci-main-full-suite-before-deploy.md),
  [30-minute job timeouts](../../../forge/issues/ci-job-timeouts-30-minutes.md),
  [CI wall time report](../../../forge/issues/ci-wall-time-report.md),
  [coverage ratchet](../../issues/coverage-ratchet.md) and
  [integration test selection](../../issues/ci-integration-test-selection.md),
  beside the existing
  [Playwright cache](../../../issues/ci-cache-playwright-browsers.md) and
  [stacked PR fan-out](../../../issues/ci-stacked-pr-fan-out.md) issues.
