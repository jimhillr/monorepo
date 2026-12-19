# Plan: move everything but CI off GitHub Actions

- Status: Proposed; Jim chose Container steps for Linux jobs (decision card, 2026-12-20 00:00 UTC)
- Date: 2026-12-19
- Owner: operate (job engine), deploy (releases)
- Asked by: Jim, 2026-12-19 23:52 UTC: "continue the migration off of
  GitHub actions", then 23:53 UTC: "I meant the migration of other things
  off GHA, not ci. Ci should stay per our relay design."
- Builds on: [operate decision 0003](../decisions/0003-job-engine.md)
  (job engine, phase 3: "move the other deterministic schedules ... one PR
  each"), [forge decision 0009](../../../forge/docs/decisions/0009-private-github.md)
  and its [plan](../../../forge/docs/plans/2026-12-private-github.md)
  (phases 3 and 5), [forge decision 0014](../../../forge/docs/decisions/0014-app-only-push-through-broker.md)
  (the push relay; its move into forge is decision 0015, PR 1758), AGENTS.md (no hidden crons, deterministic jobs, GitHub
  only as a forge).

## The short answer

1. **CI stays where it is.** Pull request checks, the reusable project CI,
   infra plans on PRs, the review decks and the weekly full CI follow the
   relay design (forge decisions 0014 and 0015) and the CI seats of forge decision 0009. This plan
   doesn't touch them.
2. **Scheduled jobs move to the job engine**, one PR per job. Six of them
   only call HTTP APIs, so they run inside the `jimhillr-operate-jobs`
   Worker as Rust steps. Three need Linux tools (OpenTofu, gitleaks,
   cargo), which a Worker can't run; those wait for one decision from Jim
   (below).
3. **Deploys move to the deploy Worker**, as forge plan phase 5 already
   says. That issue now lists every deploy workflow.
4. **Two GitHub housekeeping workflows stay** (branch deletion and Actions
   cache pruning). They only clean up GitHub itself, PR 1701 moved them
   back on purpose, and they go away when GitHub does.
5. **Workers Paid is on since 2026-12-15**, so the job engine is no longer
   held to 10 ms of CPU per step. Steps can stay simple.

## Inventory (28 workflows, 2026-12-19)

| Workflow | Trigger | Kind | Destination | To-do |
| --- | --- | --- | --- | --- |
| pull-request-ci | PR | CI | Stays (relay seats) | none |
| mise-projects | called by CI and CD | CI | Stays | none |
| infra-plan | PR | CI | Stays | none |
| pull-request-review-decks | PR | CI | Stays | none |
| evals-fire-drill | PR, manual | CI | Stays | none |
| all-licenses | PR + Mon 14:40 | CI | Stays; the PR run covers it | none |
| nightly-ci | Sun 10:00 | CI | Stays | none |
| nightly-coverage | Sun 11:30 | CI report | Stays with CI (it compiles every project) | none |
| all-delete-branches | manual, called | GitHub housekeeping | Stays (PR 1701) | none |
| all-prune-actions-storage | daily 06:30 | GitHub housekeeping | Stays (PR 1701) | none |
| all-free-tier-usage | daily 07:00 | Job, HTTP only | Job engine | [jobs-free-tier-usage](../../issues/jobs-free-tier-usage.md) |
| all-public-surfaces | Mon 14:20 + push | Job, HTTP only | Job engine | [jobs-public-surfaces](../../issues/jobs-public-surfaces.md) |
| all-retire-resources | Mon 16:00 | Job, HTTP only | Job engine | [jobs-retire-resources](../../issues/jobs-retire-resources.md) |
| telemetry-feedback-export | Tue 14:00 | Job, HTTP + git write | Job engine | [jobs-feedback-export](../../issues/jobs-feedback-export.md) |
| evals-triage | daily 12:30 | Job, git write | Job engine | [jobs-evals-triage](../../issues/jobs-evals-triage.md) |
| all-dependency-audit | daily 10:30 | Job | Job engine, OSV over HTTP | [jobs-dependency-audit](../../issues/jobs-dependency-audit.md) |
| all-security-scans | Mon 15:00 | Job, needs gitleaks + git | Job engine Linux step | [jobs-security-scans](../../issues/jobs-security-scans.md) |
| infra-drift | Mon 15:30 | Job, needs OpenTofu | Job engine Linux step | [jobs-infra-drift](../../issues/jobs-infra-drift.md) |
| bear-down-gameday | every 10 min on game days | Product compute | Bear Down odds container | [odds-compute-container-seat](../../../bear_down/issues/odds-compute-container-seat.md) |
| push-main (deploy jobs) | push to main | Deploy | Deploy Worker | [phase 5](../../../forge/issues/private-github-phase-5-deploys-off-runners.md) |
| nightly-cd | Sun 10:30 | Deploy | Deploy Worker | phase 5 |
| pane-redeploy | after other runs | Deploy | Deploy Worker | phase 5 |
| tofu-state-deploy | push | Deploy | Deploy Worker | phase 5 |
| tools-chores | push | Release of the chores binary | Deploy Worker (R2 by tree hash) | phase 5 |
| nightly-downloads | Sun 10:30 | Release of game builds | R2 through the deploy Worker | phase 5 |
| evals-store | called | Store results on a data branch | With its caller | phase 5 |
| infra-apply | push | Deploy (OpenTofu) | Deploy Worker Linux step | phase 5 |
| infra-mint | push + quarterly | Credential mint (Jim-only) | Secret management, approved in pane | phase 5 |

## How a job moves (every move PR)

1. Port the job's shell script to Rust: a `chores` subcommand for local
   runs and a job engine `CommandKind` that calls the same library code.
   No bash, no Python.
2. Add `<project>/jobs/<name>.toml` with `state = "off"`, then turn it on
   with `DRY_RUN` first and compare one run's output with the workflow's.
3. Credentials come from secret management by name for each run
   (`credentials = [...]`), never Actions secrets. A new token is IaC and
   Jim's second approval (decision 0010).
4. Writes to git (data branches, issue files) go through the forge relay
   like any agent push, never with a standing forge write token in the
   engine.
5. In the same PR, delete the workflow's `schedule:` (and the workflow,
   once nothing else calls it), and update `.github/workflows/README.md`
   and the scheduled-tasks inventory so `chores schedules` shows one home
   for the job.

## Linux steps for the job engine (Jim chose A, 2026-12-20)

Operate decision 0003 point 4 says to ask Jim before using Cloudflare
Containers (option B) for jobs that need a shell. Three jobs need one:
security scans (gitleaks over git history), infra drift (OpenTofu) and,
later, infra apply. Jim chose A on the decision card (2026-12-20 00:00 UTC). Options:

| Option | Cost now | Cost at 5x | Cost at 100x |
| --- | --- | --- | --- |
| **A. Container step from the job engine (recommended).** A Workflow step starts a small Container from a distroless image (decision 0050) holding only the tool and our binary. | $0 over Workers Paid: a weekly 5-minute run uses about 20 of the 375 included vCPU-minutes a month | About 100 vCPU-minutes, still included | About $5 to $10 a month over the allowance |
| B. Leave these three on GitHub Actions | $0 | $0 | Breaks once GitHub is private (minutes) |
| C. Self-hosted box on Flux | Hardware or Flux rent | Same | Same |

Bear Down's odds compute already uses a Container, so A adds no new vendor.
Container pricing: [Cloudflare Containers pricing](https://developers.cloudflare.com/containers/pricing/)
(Workers Paid includes 375 vCPU-minutes, 25 GiB-hours of memory and 200
GB-hours of disk a month).

## Order

HTTP-only jobs first (free-tier usage, public surfaces, retire resources),
then the git-writing ones once the relay's write route is in forge (relay
phase 2), then the dependency audit, then the Linux-step jobs after Jim's
decision. Deploys follow forge phase 5 separately.

## Cost at scale

| Scale | Money a month | Tightest limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (8 jobs) | $0 over Workers Paid | Workflows concurrency (not close) | About 8 PRs, one per job |
| 5x | $0 over Workers Paid | Container vCPU-minutes | One PR per job |
| 100x | About $5 to $10 | Container allowance | Shard the scheduler |

Moving them saves about 30 GitHub Actions minutes a day today, and makes
the private flip (forge phase 7) cheaper.

## Risks

- A job that silently stops is worse than a noisy one: the watchdog must
  alert on a missed run (decision 0003), checked in the first move PR.
- Job runs hold short-lived credentials from secret management; no
  standing token sits in the engine.
