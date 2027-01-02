# Where our CI minutes go, and how to halve them

Measured with `chores forge minutes` over the seven UTC days 2026-11-29 to
2026-12-05: GitHub Actions ran **14,176 jobs in 4,522 non-skipped workflow
runs** and billed about **28,500 minutes** (about 123,700 a month). Run time
was only about 17,600 Linux minutes: the rest is GitHub rounding every job up
to a whole minute (9,427 jobs ran under a minute, 4,400 real minutes billed
as 9,400) and macOS counted at 10x. The repo is public, so standard runners
cost $0 today. Private on GitHub Free, the same month would be about 121,700
minutes past the 2,000 included, roughly **$1,650 a month**. GitLab's free
400 minutes would last about two hours of this load.

Jim, 2026-12-06: "we should do an analysis and or build a performance testing
framework and/or observability of our cicd stack to continuously improve it
to save in minutes and cost", and "All the cicd processes should just be
simple pre-compiled binaries ... We should also evaluate if we have any cicd
steps that are just sitting and waiting". The [private GitHub plan](../plans/2026-12-private-github.md) moves CI off
forge runners in phases and carries the design principles; this note
measures what we run today, and its quick cuts are issue files in
[forge/issues/](../../issues/README.md) (epic "CI minutes"). The plan
estimated about 6,000 billable minutes a day from 16 hours on 2026-12-06;
a full week averages about 4,100.

## How the minutes are trending

Jim, 2026-12-29: "Optimizing the runtime will be a big part of it. We should
track how the minutes are trending not total them for a month since we have
made many improvements." So read this section, not the monthly projections
below it. Billed minutes of single UTC days, from the logs of the daily CI
minutes check (it printed them only on days a budget was over), beside the
commits that landed on `main` that day:

| Day | Billed min | Pull Request CI | Landings | Billed min a landing | Workflow runs a landing |
| --- | ---: | ---: | ---: | ---: | ---: |
| Nov 29 to Dec 5, daily average | 4,070 | 1,305 | 28 | 147 | 23 |
| Dec 12 | 8,587 | 3,813 | 91 | 94 | 24 |
| Dec 14 | 5,334 | 2,624 | 42 | 127 | 25 |
| Dec 15 | 5,255 | 2,013 | 40 | 131 | 23 |
| Dec 22 | 6,109 | 3,482 | 64 | 95 | 8 |
| Dec 23 | 16,453 | 9,308 | 105 | 157 | 12 |
| Dec 24 | 10,554 | 4,916 | 131 | 81 | 7 |
| Dec 27 | under 6,000 | under 3,000 | 40 | not known | 6 |

The daily job now keeps every day, so these groups of days replace the gaps above
(billed minutes over landings, read 2026-12-30 and 2027-01-02):

| Days | Billed min | Landings | Billed min a landing |
| --- | ---: | ---: | ---: |
| Dec 6 to 9 | 28,625 | 187 | 153 |
| Dec 12 to 15 | 19,178 | 174 | 110 |
| Dec 16 to 21 | 12,566 | 199 | 63 |
| Dec 22 to 24 | 33,116 | 302 | 110 |
| Dec 25 to 29 | 17,830 | 239 | 75 |
| Dec 30 to 31 | 12,830 | 78 | 164 |

- **Runs a landing fell by about three quarters** (23 to 6) once the label,
  summary and scan jobs left Actions (between Dec 15 and 21).
- **Minutes a landing fell by about 45%** by Dec 24 (147 to 81), but not
  steadily: Dec 23 was the worst day of all, probably because changes to
  shared code build most projects on every push. Reuse of a pull request's own
  passes landed late on Dec 24, so no full day here shows it yet.
- **One job got slower.** Pull Request CI's p90 job was 358 seconds on
  Dec 27, against 200 to 250 on Dec 18 to 20. It was 316 on Dec 28 (budget
  300).
- **First cut of the new push, Dec 29:** the audit runs prebuilt CLIs, so the
  `plan` job every pull request run starts with went from 128 to 59 seconds.
  The largest job left was Blue Eel's: 31 minutes a run, 22% of the billed
  minutes in 32 pull request runs sampled Dec 28 and 29.
- **It went up again on Dec 30:** 89 minutes a pull request, against 29 to 44 on
  Dec 25 to 29, and back to 39 on Dec 31. Blue Eel's check averaged 21 minutes
  after its fix, and [Bear Down's](../../issues/bear-down-check-under-five-minutes.md)
  was as slow until #2474 landed late that day; it takes about 10 since.
- **Runtime cuts alone don't reach a private repository's 2,000 minutes a
  month.** That is about 66 a day, so at 40 landings a day each could use
  under 2 billed minutes. Cuts make our own runner cheap; the checks still
  have to leave GitHub's.

From now on the daily job prints the trend (`chores forge minutes --trend`):
minutes a day, a pull request and a landing, and the jobs that use the most
over the newest 7 days.

## Where the minutes go

| Workflow | Runs a week | Billed min a week | Note |
| --- | ---: | ---: | --- |
| Pull Request CI | 489 | 9,137 | 12 fixed jobs per push cost 15 billed minutes before any project builds |
| Push Main CI/CD | 199 | 7,471 | Runs `mise run ci` again for about 10 projects per landing, already checked on the PR |
| Nightly downloads | 33 | 4,267 | 15 of its 21 macOS builds ran on **pull requests**, 3,000 billed minutes at 10x |
| All CodeQL | 685 | 1,834 | Every PR push and every main push, whatever changed |
| Human review | 1,304 | 1,269 | A label job on every PR event (edit, label, review) |
| Pane redeploy | 206 | 1,000 | Rebuilds pane after every main push, which Push Main already deployed |
| Nightly CI, coverage, CD | 18 | 1,812 | Scheduled; fine |
| PR summary, closed cleanup, CI result | 1,115 | 1,114 | Tiny jobs, each billed a full minute |
| Infra Apply | 4 | 26 | One cancelled job waited 36 hours on an environment approval; waits aren't billed, and the command now caps a job at 6 hours |

By job, the long ones are the Playwright web projects (`cookbook/web` and
`cahokia/web` p50 12 to 13 minutes, `bear_down/cloudflare` 10 to 12 minutes
on main), the macOS game build (18 minutes, 180 billed) and `pane/cloudflare`
(4.5 minutes, but 345 runs a week across Push Main and Pane redeploy).

By trigger: `pull_request` 15,400 billed minutes, `push` 10,200, `schedule`
3,200, `workflow_run` 1,000. Failed jobs billed 845 and cancelled ones 808;
re-runs only 25. Time queued (not billed) was 420 job-hours, a sign that
fan-out beats GitHub's concurrency limit on busy hours.

## Do we only run CI for projects with diffs?

On pull requests, yes: `affected.sh --changed-only` picks the projects a
change touches; 195 of 489 PR runs built one project and 428 built five or
fewer. On `main`, no: a change to the root `mise.toml`, `standards/scripts/`
or the CI workflows re-ran every project (49 to 61 of them) in 23 of 199
landings, about 1,300 project jobs and 4,500 billed minutes a week, most of
Push Main's 7,500. The root `mise.toml` alone did it 12 times. Eleven more
landings fanned out to 15 to 29 projects through real dependencies
(`design_system`, `auth_sdk`, a shared task file), which is correct. This
change makes `main` use `--changed-only` too; nightly CI still checks every
project. The fixed PR jobs aren't scoped at all: the secret scan, dependency
audit, workflow audit, security, cost and resource checks run on every push,
even when no lockfile, workflow or resource changed
([one PR checks job](../../issues/ci-minutes-pr-checks-one-job.md)).

## Steps that sit and wait

No job polls for long, but several jobs exist only to react to an event and
pay a whole minute to do a few API calls:

- **Event reactions as jobs.** Human review (1,304 a week), PR summary (497),
  closed cleanup (128) and All Auto Review (every 15 minutes) read a PR and set
  a label or comment. A Cloudflare Worker on the forge's webhook does the same
  for $0 and no runner, as the reviewer Worker already does for approvals.
- **Gate Land** polls every 5 minutes for a lease. GitHub skips most of these
  (9 non-skipped runs in the week), so it costs little today, but it is a
  poll; the gate can dispatch the job when it hands out a lease instead.
- **`version.json` check** after each deploy sleeps up to 12 x 10 seconds for
  the new version to go live, in a Python step (also against the no-Python
  rule). The deploy's own `wrangler` output names the live version, or a
  Worker can confirm it after the job ends.
- **Playwright `webServer`** waits up to 10 minutes for a cold debug wasm build
  in the web projects; that is compile time, not waiting, and goes away with
  prebuilt release artifacts reused from the build step.

## Steps that still compile tools

Every job below builds a Rust CLI from source (with a cache) instead of
downloading the prebuilt binary the way `all-ci-minutes.yml` does with
`chores` (after checking main's record of it; the gate builds its own, forge
decision 0006 amendment):
`pull-request-ci.yml` (threat_cli, cost_cli), `pull-request-human-review.yml`
(chores), `push-main.yml` (chores), `all-retire-resources.yml` (chores,
twice), `evals-fire-drill.yml` and `standards/scripts/evals.sh` (evals_cli),
`bear-down-gameday.yml` (bear_down_cli, before deciding whether to rebuild),
`standards/scripts/audit.sh` (chores), `royalty-check.sh` (royalty_cli),
`threat-live.sh` (threat_cli) and `cloudflare-worker.toml`'s `cargo install
worker-build`. GitLab's `checks.yml` also installs apt packages, mise and
rustup in every job. Forge decision 0006 and the `ci-speed-phase-*` issues
already plan the tool store; the issue here lists the call sites to switch.

## Cuts, biggest first

| Cut | Saves a week (billed) | Issue |
| --- | ---: | --- |
| Run the macOS and Android game builds on the nightly schedule only, not on PRs | about 3,000 | `ci-minutes-downloads-off-prs` |
| On main, deploy what the PR checked instead of a second full `ci` (Jim chose it 2026-12-06) | up to 5,000 | done: `chores main-deploy` ([mise.md](../../standards/docs/mise.md#deploys)) |
| One PR checks job, prebuilt binaries, instead of six one-minute jobs | about 1,900 | `ci-minutes-pr-checks-one-job` |
| Label, summary and cleanup jobs to a webhook Worker | about 1,900 | `ci-minutes-event-jobs-to-worker` |
| CodeQL only when JavaScript, TypeScript or workflows change, plus weekly | about 1,300 | `ci-minutes-codeql-paths` |
| Deploy pane once per landing, not twice | about 1,000 | `ci-minutes-pane-redeploy-once` |
| Docs-only changes skip compile and e2e: 877 to 594 project jobs (32% fewer) over the 200 landings to 2026-12-08, and no macOS build for a game's docs | about 2,000 | done: `affected.sh` ([mise.md](../../standards/docs/mise.md#docs-dont-build)) |

Together about 14,000 of 28,500 a week, so half. Getting under GitHub Free's
2,000 a month needs the runner-free phases of the private GitHub plan on top.

## Watching it from now on

- `chores forge minutes` reads both forges (GitHub Actions runs and jobs,
  GitLab pipelines with child pipelines and jobs) and prints totals by
  workflow, job, trigger and week, with p50 and p90 job times; `--out` keeps
  every job as JSON Lines and `--from` re-reads them.
- `forge/ci-budgets.toml` holds a monthly budget per forge and per big
  workflow and a p90 job-time guard. They only go down.
- The daily "CI minutes" job in `all-ci-minutes.yml` checks
  yesterday against the budgets, writes the tables to the run summary, fails
  on OVER and keeps the jobs file for 35 days as the trend.
- Reading the API costs about one call per run, 700 a day here, inside the
  job token's 1,000 an hour but not at 5x. The lasting fix is a webhook
  collector ([ci-minutes-webhook-collector](../../issues/ci-minutes-webhook-collector.md)): `workflow_job` and GitLab job
  events into Analytics Engine, which costs no runner time and reads no API.

## Cost at scale

| | Now (public, about 40 projects) | 5x projects | 100x projects |
| --- | --- | --- | --- |
| GitHub minutes a month, as today | 123,700 | about 620,000 | about 12 million |
| Money while public | $0 | $0 | $0 |
| Money if private on GitHub Free | about $1,650 | about $8,000 | about $160,000 |
| After the cuts above, if private | about $800 | about $4,000 | about $80,000 |
| GitLab at $10 per 1,000 minutes past 400 | about $1,230 | about $6,200 | about $120,000 |
| Monitoring (daily job, about 2 billed minutes) | $0, 60 min a month | $0, API calls pass the token's hourly limit | webhook collector needed; Workers Free 100,000 requests a day covers about 3 million jobs a month |
| Claude Code effort | this thread | none extra | none extra |

Prices: Linux $0.006 a minute and macOS about $0.062 after GitHub's January
2026 cut, partial minutes rounded up per job
([GitHub billing](https://docs.github.com/en/billing/concepts/product-billing/github-actions),
[Heise on the 2026 prices](https://heise.de/-11118027)); GitLab Free's 400
compute minutes and the $10 pack Jim paid
([GitLab compute minutes](https://docs.gitlab.com/ci/pipelines/compute_minutes/)).
The 5x and 100x rows assume minutes grow with project count; they grow faster
while every landing re-runs CI for every affected project.

## Downsides

- A one-day window is noisy; budgets sit about 20 to 50% above the week's
  average so a busy day warns rather than fails.
- GitLab rate-limits these reads hard (it took over an hour for 14 days), so
  the daily job reads GitHub only until the webhook collector exists.
- Deploying from main without re-running `ci` trusts that the landed tree is
  the one the PR checked; the gate only lands green, up-to-date heads, but a
  batch landing would need its own check. That is why it is Jim's call.
