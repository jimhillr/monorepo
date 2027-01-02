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
   Update 2026-12-23: Jim now wants GitHub private, so CI moves to the
   Containers seat too; see the private GitHub plan, "Where we are
   (2026-12-23)".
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

## Already done or already planned (reviewed 2026-12-20)

Jim, 2026-12-20 00:36 UTC: "A bunch of work was already done on my
migrating off GHA ... We want to use workers whenever possible and only
containers if an OS is needed." So every job below is a Worker step unless
it needs an operating system (a shell, git, OpenTofu, gitleaks or cargo).

Landed:

- Retired workflows: All Auto Review, All CodeQL, Human review and PR
  summary (GitLab !129), closed-PR cleanup and agent skills (GitLab !130),
  Gate Land (#1489).
- Moved to Workers: closed-PR Actions cache deletion on the merger's
  webhook (#1685); the reviewer (forge decision 0008).
- Cut: pane's every-push deploy and draft-PR runs (#1697), throttled
  pane-redeploy and downloads (!130), daily cache pruning (#1459).
- Job engine: decision 0003 (#1618), the Worker (#1690), live GitHub
  cleanup jobs (#1694), then those moved back to Actions as GitHub-only
  housekeeping (#1701).
- Ported to pure Rust in `operate/job_engine` (2026-12-21): `free-tier-usage`
  (#1843), `billing-check` (#1857), `public-surfaces` (#1868),
  `retire-resources` (#1871), and `dependency-audit` over OSV (#1874).
- **First live cutover (2026-12-21, #1878):** `dependency-audit` flipped live
  (2,165 packages audited in 3s via `api.osv.dev`, 0 GHA minutes) and the
  daily `schedule:` was removed from `.github/workflows/all-dependency-audit.yml`.
- **Simplified to native Cron Worker (2026-12-22, #1905):** Jim amended
  decision 0003 to drop the Durable Object scheduler and public URL in favor
  of a private native Cloudflare Cron Worker (`workers_dev = false`, 250 Cron
  Triggers on Workers Paid) writing reports to private R2 bucket
  `jhr-os-p1-qkefkb4y` (30-day retention, decision 0047). Separation by plane
  or project will follow as needed.
- **Workflow audit back (2026-12-24):** #1878 also dropped the nightly
  zizmor run over every workflow (SEC-005), which OSV doesn't cover. It is
  now the job runner's second daily job, `zizmor`, and pane has a light
  for it and for `dependency-audit`, read from their reports.

Planned elsewhere, which this plan follows rather than repeats:

- Deploys: the deploy domain's phases (`deploy/docs/issues/deploy-phase-*`;
  the nightly reconcile retires weekly-cd and pane-redeploy) and forge
  [phase 5](../../../forge/issues/private-github-phase-5-deploys-off-runners.md).
- OpenTofu: [deploy phase 3 tofu dispatch](../../../deploy/docs/issues/deploy-phase-3-tofu-dispatch.md)
  sent plans and applies to a forge runner. With Jim's Container choice
  they go to a job engine Container step instead; drift already
  [runs there](../runbooks/infra-drift.md).
- Prebuilt tools: [prebuilt-binaries-off-github](../../../forge/issues/prebuilt-binaries-off-github.md)
  (R2 plus a hash pin). Its build waited for an OS seat; it can use the
  same Container step.
- Billing: [vendor-billing-automation-in-pane](../../../cost/issues/vendor-billing-automation-in-pane.md)
  is the Rust collector the free-tier usage job runs.
- Open GitLab MRs on 2026-12-20: !133 (run-once CI), !134 (Playwright
  cache) and !135 (human-task holds). None moves a non-CI workflow.
- Open GitHub PRs on 2026-12-20: #1700 gives the job engine a GitHub
  App login for the cleanup jobs that #1701 then moved back to Actions,
  so it is superseded; #1702 (merger read route for pane, private GitHub
  phase 6) is related but moves no workflow. The rest are product,
  Dependabot or CI changes.

## Inventory (28 workflows, 2026-12-19)

| Workflow | Trigger | Kind | Destination | To-do |
| --- | --- | --- | --- | --- |
| pull-request-ci | PR | CI | Stays (relay seats) | none |
| mise-projects | called by CI and CD | CI | Stays | none |
| infra-plan | PR | CI | Stays | none |
| pull-request-review-decks | PR | CI | Stays | none |
| evals-fire-drill | PR, manual | CI | Stays | none |
| all-licenses | PR (was also Mon 14:40) | CI | The PR check stays with CI; the check of `main` runs daily on the job runner | done 2026-12-29 ([licenses.md](../../../standards/docs/licenses.md#the-check)) |
| nightly-ci | Sun 10:00 | CI | Stays | none |
| nightly-coverage | Sun 11:30 | CI report | Stays with CI (it compiles every project) | none |
| all-delete-branches | manual, called | GitHub housekeeping | Stays (PR 1701) | none |
| all-prune-actions-storage | daily 06:30 | GitHub housekeeping | Stays (PR 1701) | none |
| all-free-tier-usage | daily 07:00 | Job, HTTP only | Job engine; its CI minutes check stays, as `all-ci-minutes` | done 2026-12-29 |
| all-public-surfaces | Mon 14:20 + push | Job, HTTP only | Job engine | done 2026-12-29 |
| all-retire-resources | Mon 06:17 | Job, HTTP only | Job engine; old Pages deployments done 2026-12-29, approved deletions and branches left | [jobs-retire-resources](../../issues/jobs-retire-resources.md) |
| telemetry-feedback-export | Tue 14:00 | Job, HTTP + git write | Retired 2026-12-29: Bear Down keeps its own feedback | none |
| evals-triage | daily 12:30 | Job, git write | Job engine | [jobs-evals-triage](../../issues/jobs-evals-triage.md) |
| all-dependency-audit | daily 10:30 | Job | Job engine, OSV over HTTP | [jobs-dependency-audit](../../issues/jobs-dependency-audit.md) |
| all-security-scans | Mon 15:00 | Job, HTTP only | Job engine; the secrets scan of history done 2026-12-30, the live threat check and GitHub setting 2026-12-31, the resource sweep left | [jobs-security-scans](../../issues/jobs-security-scans.md) |
| infra-drift | Mon 15:30 | Job, needs OpenTofu | Job engine Linux step | done 2026-12-28 ([runbook](../runbooks/infra-drift.md)) |
| bear-down-gameday | every 10 min on game days | Product compute | Bear Down odds container | [odds-compute-container-seat](../../../bear_down/issues/odds-compute-container-seat.md) |
| push-main (deploy jobs) | push to main | Deploy | Deploy Worker | [phase 5](../../../forge/issues/private-github-phase-5-deploys-off-runners.md) |
| weekly-cd | Sun 10:30 | Deploy | Deploy Worker | phase 5 |
| pane-redeploy | after other runs | Deploy | Job runner step `eval-results`: pane reads the results, so no redeploy | [deploys-1](../../../forge/issues/deploys-1-delete-pane-redeploy.md) |
| tofu-state-deploy | push | Deploy | Deploy Worker | phase 5 |
| tools-clis | push | Releases of the chores, cost, evals, risk and royalty binaries | Deploy Worker (R2 by tree hash) | phase 5 |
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
