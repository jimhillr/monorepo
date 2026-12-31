# Plan: take CI off forge runners and make GitHub private

- Status: Accepted (Jim, 2026-12-06 21:54 UTC, approving PR 1255; [decision 0009](../decisions/0009-private-github.md))
- Date: 2026-12-06
- Owner: forge
- Asked by: Jim, 2026-12-06 21:23 UTC: "With gitlab back on board we can
  probably start implementing our plan to get GitHub as a private repo.
  Lets look at long term vision and current state and developer and
  plan/technical roadmap to remove as much from ci runners as possible and
  get the repo turned private."
- Decision: [forge decision 0009](../decisions/0009-private-github.md)
- Builds on: [forge roadmap, "return GitHub to a private repository"](../roadmap.md#long-term-return-github-to-a-private-repository)
  (Jim, 2026-12-02), [forge decision 0006](../decisions/0006-prebuilt-ci-tools.md)
  (build tools once, compile only what changed),
  [forge decision 0008](../decisions/0008-reviewer-runner-and-private-github.md)
  (reviewer on a Worker, 0 Actions minutes),
  [deploy plan](../../../deploy/docs/plans/2026-11-multi-forge-deploys.md)
  ("forges merge, the deploy domain releases"),
  [two forges, no primary](2026-11-two-forges-no-primary.md),
  [merge gate roadmap](2026-12-merge-gate-roadmap.md),
  [forge-independent CI](../issues/forge-independent-ci.md) and
  [hosting direction](../decisions/0002-hosting-direction-flux-oxide.md).

## The short answer

1. **GitHub can't go private today.** At today's pace the repository burns
   about **6,000 billable Actions minutes a day**, roughly **90 times** the
   2,000 minutes a month a private repository gets on GitHub Free. Most of it
   is pull request CI and the deploy on every push to main; a surprising
   share is tiny label bots that GitHub bills at a full minute each.
2. **Going private also turns things off.** On GitHub Free, a private
   repository loses rulesets (so nothing enforces "only the gate writes
   main"), CodeQL code scanning and private vulnerability reporting. Anyone
   reading the repo anonymously (pane, the Controlled Chaos download evals,
   GitHub Releases links) breaks.
3. **The fix is the long-term vision we already have:** forges become
   dumb pipes for git and review, and compute moves to the domain that owns
   it. Bots and the gate run on Cloudflare Workers (free). Deploys run from
   the deploy Worker. Heavy CI runs once per ready change behind one
   runner port, posting one result to both forges.
4. **Seven phases, all reversible until the last.** Phases 1 to 6 are
   worth doing even if the repository stayed public, because they also cut
   GitLab's 400 minutes and make CI independent of either forge. Phase 7,
   flipping visibility, is Jim's tap, and only after a week under budget.
5. **No GitHub upgrade.** GitHub Free stops enforcing rulesets on a private
   repository, and we don't buy them back (Jim, 2026-12-06: "I'm trying to
   reduce my dependency on GitHub not upgrade it"). Instead `main` is
   guarded by what we own: only the gate's credential can write it, agents
   push through a guard that refuses `main`, GitLab's protected branches
   (free on private projects) hold the enforced copy, and the gate puts
   back any commit on `main` it didn't land. See "Guarding main without
   rulesets".
6. **Runner seats (Jim, 2026-12-06):** "implement the cloudflare
   containers option as our second vendor, but not turn it on. We will use
   GitHub until we have cash flow to support containers." So forge-hosted
   runners (GitHub Actions, and GitLab CI for GitLab MRs) stay the active
   seat; Cloudflare Containers is built and switched off, with no Workers
   Paid spend until Jim turns it on from pane; a self-hosted box on Flux is
   the designed, off third seat. Nothing is spent by approving this plan.

## Long-term vision

- **Both forges private, neither primary.** GitHub and GitLab hold the same
  `main` (identical SHAs, [decision 0007](../decisions/0007-gate-pushes-to-both-forges.md)),
  both private, and a self-hosted Forgejo joins as the third host on Flux
  ([decision 0002](../decisions/0002-hosting-direction-flux-oxide.md)).
  GitHub is only a forge (AGENTS.md, Jim 2026-12-06).
- **Forges store git and show reviews. Nothing else.** No product,
  deploy, bot or schedule depends on a forge's runners. A forge outage
  pauses landings on that forge only.
- **CI is independent of the forge.** One entry point, `mise run //:pr-ci`,
  runs the same on a developer's sandbox (git hooks), on our runner and,
  in break-glass, on a forge's own runner. Its result is one status,
  `jimhillr/checks`, posted to whichever forge holds the change.
- **Compute lives with its domain** (Jim, 2026-11-28: "each domain should
  decide its own compute solution"): the gate and reviewer in `forge`,
  releases in `deploy`, scans in `risk`, evals in `evals`, scores in the
  product. Cloudflare Workers, Workflows, Cron Triggers and R2 are the
  default; heavy builds run on our own runner, which follows the hosting
  path FluxCloud, then our own FluxNodes, then Oxide.
- **Forge minutes are break-glass only.** On a normal day both forges
  report 0 hosted-runner minutes, so their free allowances (2,000 and 400)
  are a reserve for outages, not a budget we live inside.

## Current state (measured 2026-12-06)

Sampled from the GitHub API: 1,000 workflow runs from 05:29 to 21:20 UTC on
2026-12-06 (about 16 hours), job durations read for every eighth run and
rounded up per job the way GitHub bills a private repository. Rough, but
the order of magnitude is clear. Since 2026-11-29 there were 2,500 runs,
with usage paused 2026-12-01 to 12-04.

| Workflow | Runs in 16 h | Billable minutes a day (est.) | Where it goes |
| --- | --- | --- | --- |
| Pull Request CI | 93 | about 2,800 | Phase 2 (cheaper), phase 4 (our runner) |
| Push Main CI/CD | 29 | about 1,500 | Phase 5 (deploy Worker, built artifacts) |
| All CodeQL | 123 | about 420 | Phase 1 (Semgrep in checks; CodeQL is unavailable private on Free) |
| Human review | 292 | about 360 | Phase 1 (gate or reviewer Worker webhook) |
| Nightly CI | 1 | about 170 | Phase 2 (changed projects only) |
| PR summary | 244 | about 170 | Phase 1 (Worker webhook) |
| Pane redeploy | 30 | about 180 | Phase 5 |
| Nightly coverage | 1 | about 75 | Phase 2 (weekly) |
| Bear Down game day | hourly on game days | about 25 a run when it rebuilds | Phase 3 (real-time scores, no rebuild) |
| Nightly downloads (incl. macOS) | 1 | small, but macOS counts 10x when private | Phase 3 (R2, macOS weekly) |
| Everything else (Dependabot, cleanup, infra, evals) | about 60 | under 100 | Phases 1, 3, 5 |
| **Total** | **about 1,000** | **about 6,000 (about 180,000 a month)** | |

Free private allowances: GitHub Free 2,000 minutes a month and 500 MB of
artifacts ([free-tiers.md](../../../standards/docs/free-tiers.md)); GitLab
Free 400. So we need a cut of about 99% from
forge-hosted runners, which only moving compute off them can give.

**What already runs off runners:** the merge gate and coordinator
(`forge/merger`), the reviewer (`forge/reviewer`, 0 Actions minutes since
2026-12-05), secret management, telemetry, and every deployed product
(Workers and Pages). Agents already run the full checks in their own
sandboxes through the git hooks (lefthook, `mise run //:audit` and each
project's `ci`), which costs no forge minutes.

**What depends on the repository being public:**

| Dependency | Where | Fix (phase 6) |
| --- | --- | --- |
| Rulesets (only the gate writes `main`) | GitHub Free enforces rulesets on public repos only ([docs](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets)) | Guard `main` ourselves: a push guard for agents, GitLab protected branches, and the gate restoring stray commits (below, phase 6) |
| CodeQL | `all-codeql.yml`; private needs paid Code Security ([docs](https://docs.github.com/en/code-security/how-tos/scan-code-for-vulnerabilities/troubleshooting/troubleshooting-analysis-errors/cannot-enable-codeql-in-a-private-repository)) | Semgrep and osv-scanner in the checks, already planned (forge phase 1) |
| Private vulnerability reporting, secret scanning push protection | GitHub security settings; free on public repos only | A security contact we own (`SECURITY.md`, `security.txt` on each origin); gitleaks in hooks and checks |
| Pane's anonymous GitHub API reads | `pane/model/src/queue.rs`, `approvals.rs`, `acks.rs` | An authenticated read route on `forge/merger` (it already holds an App token) |
| Pane links and images on github.com | `pane/web/src/markdown.rs` | Prerendered pages on pane's own origin (AGENTS.md: apps never link to GitHub) |
| Game downloads on GitHub Releases | `nightly-downloads.yml`, `controlled_chaos/evals.toml` | R2 ([downloads to R2](../issues/forge-phase-1-downloads-to-r2.md)) |
| Free-tier check calls private "red" | `standards/docs/free-tiers.md` repo visibility row | Flip the rule in the same PR as phase 7 |
| Dependabot | `.github/dependabot.yml` | Works on private repos on Free; verify in phase 6 |

## Design principles for CI and CD

Jim, 2026-12-06: "switching runners should be a pretty trivial task if we
design this well. All the cicd processes should just be simple
pre-compiled binaries (as to prevent compile time minutes) that can
basically be run anywhere with really small runners and tiny images if
using containers. We should also evaluate if we have any cicd steps that
are just sitting and waiting (using minutes but not doing anything) and
eliminate those situations by breaking up cicd processes somehow."

1. **Every step is a prebuilt binary.** Each CI and CD step (audit, gate,
   scans, summaries, deploy, smoke checks) is a subcommand of a small
   static Rust binary, built once per source change, pinned by sha256 in
   `forge/ci/tools.lock` and downloaded, never compiled, by a runner
   ([decision 0006](../decisions/0006-prebuilt-ci-tools.md)). The only
   Rust a runner compiles is the project the change touches.
2. **Runs anywhere, on the smallest machine.** A step needs only the
   binary, the checkout and its inputs: no mise install, apt-get or
   language toolchain. Steps that don't build code run on the smallest
   runner or the `lite` Container (1/16 vCPU, 256 MiB) from a scratch
   image holding just the binaries. Only the project build gets a full
   image with its toolchain.
3. **One port, many seats.** The runner port is "run this binary with
   these inputs, return its exit code and log". A seat (GitHub Actions,
   GitLab CI, Containers, a Flux box) is a thin adapter around it, so
   switching seats changes a switch in pane, not the steps.
4. **Nothing waits on a runner.** A step that would sit idle (polling a
   live URL, sleeping between retries, waiting for another job) ends
   instead, and the next step starts from an event. Workers and
   Workflows wait for free (`step.sleep`, webhooks, alarms), so waiting
   moves there. Known cases, to measure and fix:
   - **Deploy version check:** `mise-projects.yml` polls `/version.json`
     every 10 seconds for up to 2 minutes after each deploy. The deploy
     Worker should check it from a Workflow instead.
   - **Smoke and evals after a deploy:** they wait on a live site from a
     runner; run them from the deploy Workflow, or as their own short job
     started when `/version.json` names the commit.
   - **Game day:** an hourly job that checks for a final score and then
     rebuilds; a Worker watches scores instead (phase 3).
   - **Job setup:** installing mise, rustup and tools on every job is
     minutes spent before any work; principle 1 removes it.
   - **Chained jobs:** each job in a `needs:` chain boots a runner and
     re-checks out; fold small chained jobs into one binary call, or
     start the next from an event.
   Phase 1's minutes ledger records idle time per step (wall time minus
   time in the step's own process) so the list stays honest.

## Developer experience

The people and agents who use the repository should notice one change: CI
answers once, faster, from the same command they run themselves.

- **Agents** clone and push through secret management with short-lived
  App tokens already ([decision 0005](../decisions/0005-machine-identities.md)),
  so private changes little for them. From phase 6 their GitHub pushes go
  through secret management's push guard, which refuses `main`; nothing else
  about pushing a branch changes. Git hooks keep running the same
  checks before every push, and stay the place a draft gets feedback.
- **One command everywhere.** `mise run //:pr-ci` is the hook, the trusted
  run and the break-glass run. If it passes in a sandbox it passes on the
  runner, because both use the same pinned image and tools
  ([decision 0006](../decisions/0006-prebuilt-ci-tools.md)).
- **Trusted CI runs when a change is ready, not on every draft push**, and
  again only when its head changes. A newer head cancels the older run.
- **One status, both forges.** `jimhillr/checks` appears on the PR or MR
  with a link to its log on a page we serve, not a forge's Actions tab.
- **Target: green or red within 10 minutes** of marking a change ready,
  measured by the gate (see [forge-gate-measures-itself](../issues/forge-gate-measures-itself.md)).
- **Jim** keeps reviewing on either forge from his phone. Nothing in his
  flow moves, and pane shows the queue without reading GitHub anonymously.

## Status (2026-12-29)

Jim, 2026-12-29 02:21 UTC: "I would like to continue trying to make our
GitHub repo private. Can we keep moving on that?" The [map of 2026-12-23](#where-we-are-2026-12-23)
stays the checklist; this is where each phase stands.

| Phase | State | Next free step |
| --- | --- | --- |
| 1. Bots off runners | Done | none |
| 2. Cheaper CI | Under way: billed minutes a landing went from 147 to 81 by Dec 24 ([trend](../research/2026-12-ci-minutes.md#how-the-minutes-are-trending)) | Prebuilt CLIs in the audit ([ci-minutes-prebuilt-clis](../../issues/ci-minutes-prebuilt-clis.md)), then jobs on the CI image ([ci-shared-container-image](../../issues/ci-shared-container-image.md)) |
| 3. Schedules off runners | Dependency audit, infra drift, live checks and eval results run on our job runner; downloads are on R2. The other Repo health checks still run on GitHub | Licenses, then the `jobs-*` to-dos |
| 4. Runner seats | The job runner works live; the CI seat on it isn't built | [Containers seat](../../issues/private-github-containers-seat.md), built and off |
| 5. Deploys off runners | Lease and landing events built, not switched on | [deploys-1](../../issues/deploys-1-delete-pane-redeploy.md) and [deploys-2](../../issues/deploys-2-keep-the-checked-bundle.md) side by side |
| 6. Public dependencies | Session tokens are read only, the gate restores stray commits. Two blockers were missing, below | [job-runner-read-token](../../../operate/issues/job-runner-read-token.md) |
| 7. Flip | Waits for 2 to 6 and Jim | none |

**Two things this plan had missed**, both because GitHub Free gives them to
public repositories only (search results of GitHub's docs, 2026-12-29; read
the pages again before the flip):

- **Environments and their secrets**
  ([docs](https://docs.github.com/en/actions/reference/workflows-and-actions/deployments-and-environments)).
  Every deploy reads its Cloudflare token from a `production` or
  `deploy-<project>` environment that only `main` can use, and Infra Apply and
  Infra Mint wait for Jim's approval on one. Private, all of them stop. Moving
  the tokens to plain repository secrets would hand them to any branch, so we
  don't. **Phase 5 has to finish before the flip**, on whatever runner the PR
  checks use.
- **Artifact attestations**
  ([docs](https://docs.github.com/en/actions/how-tos/secure-your-work/use-artifact-attestations/use-artifact-attestations)).
  Nothing uses them since 2026-12-29: a job runs a prebuilt CLI only when
  `tools-clis.yml` on `main` recorded its sha256 in its own run, which works
  the same on a private repository
  ([decision 0006](../decisions/0006-prebuilt-ci-tools.md)).

## Where we are (2026-12-23)

Jim, 2026-12-23 05:07 UTC: "continue the migration off of github action
and into cloudflare jobs. I am desperate to make our github repo private."
This section maps every workflow still in `.github/workflows/` (31 files)
and every other blocker to a to-do, and orders them. The phases below stay
as written; this is the checklist that gets us through them.

### The critical path

1. **A Linux step on Cloudflare Containers** ([operate/job_runner](../../../operate/job_runner/README.md)):
   done, and seen working live 2026-12-27.
   Jim chose Container steps for jobs that need an OS (2026-12-20). Almost
   everything left needs one: gitleaks, OpenTofu, cargo builds of our
   tools, the release builds behind every deploy, and the PR checks. One
   small runner Worker that starts a pinned image, runs one command and
   stores the exit code and log in R2 unblocks all of them.
2. **PR checks on that seat.** GitHub bills about 122,000 minutes a month
   today (`forge/ci-budgets.toml`, measured 2026-11-29 to 12-05) against
   2,000 on a private repository, so CI has to leave Actions; no amount of
   trimming fits 30 to 40 changes a day into 66 minutes a day. This is the
   [Containers seat](../../issues/private-github-containers-seat.md), built and off
   until Jim turns it on: he chose to wait for cash flow (below).
3. **Deploys and OpenTofu on that seat** (phase 5): Push Main's deploy
   jobs, Weekly CD, Tofu state deploy, Infra Apply and Plan. The to-dos
   are `deploys-1` to `deploys-5` in [forge/issues](../../issues/); what
   building on that seat would cost, and why deploys upload what the PR
   checks built instead, is in
   ["Deploys off GitHub: what they cost"](#deploys-off-github-what-they-cost).
4. **The flip** ([phase 7](../../issues/private-github-phase-7-flip.md)),
   which is also an IaC change: `infra/src/stacks/github.rs` sets
   `visibility = "public"`, secret scanning and push protection (public
   only on GitHub Free) and the `Main` rulesets (not enforced on a private
   Free repository).

This builds on the design already on main: [operate decision 0003](../../../operate/docs/decisions/0003-job-engine.md)
(the job engine, a private native Cron Worker since #1905), the
[off-Actions plan](../../../operate/docs/plans/2026-12-off-github-actions.md)
and its `jobs-*` to-dos, and this plan's phases. New to-dos are only for
gaps: nothing yet builds the Container step Jim chose on 2026-12-20, nothing
retires the game-day workflow, and phase 6's token and security-contact
items are split out of [its to-do](../../issues/private-github-phase-6-public-dependencies.md).

### Deploys off GitHub: what they cost

Jim, 2026-12-24 22:03 UTC: "The GitHub concern is mitigated by migrating
off of GitHub and onto our own runners in cloudflare." The concern: GitHub
runs at most 20 of our jobs at once, so a deploy can wait up to an hour
behind PR checks. PR checks stay on GitHub until Jim turns on the paid
seat; deploys can leave before them.

Rough monthly figures, from about 100 landings a day and 1.44 deploy jobs
a landing (16 Push Main runs sampled on 2026-12-24). The 8 minutes a build
takes on 4 vCPU and 12 GiB, and the 1 minute an upload takes on 1/4 vCPU
and 1 GiB, are assumptions, not measurements ($0 is an upload that needs no
Container):

| Way | Now | 5x | 100x |
| --- | --- | --- | --- |
| Rebuild every deploy on Containers | about $230 | about $1,150 | about $23,000 |
| **Upload a bundle built once on `main`** | $0 to $2 | $0 to $10 | $0 to $200 |

Jim holds CI and CD under $10 a month (2026-12-23), so deploys never
rebuild on Containers. The bundle is built once, after landing, in a GitHub
job that holds no secret, and our side uploads it under a lease (deploy
decisions [0001](../../../deploy/docs/decisions/0001-deploy-domain.md),
amended 2026-12-30, and
[0004](../../../deploy/docs/decisions/0004-deploy-deliver-distribute.md)).
Building it in the pull request's checks was the first plan;
[measured](../research/2026-12-deploy-builds.md), it costs about 1.9 times
the compile minutes and 36% of deploys would compile again anyway.

That compile is about 8,200 minutes a month, free while the repository is
public. When it leaves GitHub with the checks it costs about $54 a month on
Containers ($270 at 5x, $5,400 at 100x), so it has to shrink first
([push-main-p90](../../issues/push-main-p90-under-budget.md)).

### Every workflow, where it goes

| Workflow | Kind | Next step | Needs |
| --- | --- | --- | --- |
| all-free-tier-usage | Job, HTTP | Done 2026-12-29: on the [job engine](../../../operate/job_engine/README.md). Its CI minutes check is now all-ci-minutes, which goes with the last CI on GitHub | none |
| all-public-surfaces | Job, HTTP | Done 2026-12-29: on the [job engine](../../../operate/job_engine/README.md) | none |
| all-retire-resources | Job, HTTP | Old Pages deployments done 2026-12-29, on the [job engine](../../../operate/job_engine/README.md); the rest in [jobs-retire-resources](../../../operate/issues/jobs-retire-resources.md) | Jim decides on a token that can delete Workers and Containers |
| all-dependency-audit | Job | Done (#1878); delete the leftover manual workflow with the jobs below | none |
| all-security-scans | Job, HTTP | [jobs-security-scans](../../../operate/issues/jobs-security-scans.md): gitleaks runs on the runner since 2026-12-30; the HTTP parts are left | None: the runner works live |
| infra-drift | Job, OpenTofu | Done 2026-12-28: [runs on the job runner](../../../operate/docs/runbooks/infra-drift.md) | none |
| telemetry-feedback-export | Job, git write | Done 2026-12-29: retired, Bear Down keeps its own feedback | none |
| evals-triage | Job, git write | [jobs-evals-triage](../../../operate/issues/jobs-evals-triage.md) | relay write route ([relay phase 2](../../issues/relay-worker-phase-2-build.md)) |
| bear-down-gameday | Product compute | [retire-gameday-workflow](../../../bear_down/issues/retire-gameday-workflow.md) | first Sunday with the odds Container on (2026-12-27) |
| nightly-downloads | Game builds | [downloads to R2](../issues/forge-phase-1-downloads-to-r2.md) clears the last [private-ready](../../../standards/private-ready-baseline.toml) entries; the macOS build needs a decision (no macOS on Containers, and private macOS minutes count 10x) | Jim, later |
| pull-request-ipad | CI on a Mac | Switches itself off on a private repository; a Mac of our own or no test, before [phase 7](../../issues/private-github-phase-7-flip.md) (private macOS minutes count 10x) | Jim, later |
| tools-clis | Tool releases | [prebuilt-binaries-off-github](../../issues/prebuilt-binaries-off-github.md) | None: the runner works live |
| all-licenses, on `main` | Job, crates.io | Done 2026-12-29: runs daily on the [job runner](../../../operate/job_runner/README.md). Its pull request half is CI, next row | none |
| pull-request-ci, mise-projects, infra-plan, pull-request-review-decks, evals-fire-drill, all-licenses, nightly-ci, nightly-coverage | CI | [Containers seat](../../issues/private-github-containers-seat.md), with [phase 2](../../issues/private-github-phase-2-cheaper-ci.md) cuts to keep its bill small | Jim's spending choice |
| pane-redeploy | Deploy | [Delete it](../../issues/deploys-1-delete-pane-redeploy.md): the job runner refreshes pane's eval results every 6 hours, so pane needs no rebuild for them | one live run |
| push-main, weekly-cd, tofu-state-deploy, evals-store, infra-apply, infra-mint | Deploy | [phase 5](../../issues/private-github-phase-5-deploys-off-runners.md), split one workflow per to-do once the runner exists | None: the runner works live |
| all-delete-branches, all-prune-actions-storage | GitHub housekeeping | Delete with the last workflow that uses the Actions cache (phase 7) | none |

### Other blockers to a private repository

| Blocker | To-do |
| --- | --- |
| Agent sessions mint a GitHub token with `contents: write`; without rulesets it could write `main` | [agent-github-token-read-only](../../../secrets/issues/agent-github-token-read-only.md) |
| No `security.txt` on our origins (private vulnerability reporting goes away) | [security-txt-every-origin](../../../risk/issues/security-txt-every-origin.md) |
| Controlled Chaos evals read GitHub Releases (PRV-001, PRV-002 baseline) | [downloads to R2](../issues/forge-phase-1-downloads-to-r2.md) |
| GitLab must refuse every `main` write but the gate's | [forge-only-gate-writes-main](../issues/forge-only-gate-writes-main.md), proven by the drill in [phase 6](../../issues/private-github-phase-6-public-dependencies.md) |
| Environments and their secrets need a paid plan on a private repository (every deploy, Infra Apply and Infra Mint) | [phase 5](../../issues/private-github-phase-5-deploys-off-runners.md) finished before the flip |
| Artifact attestations are public-only on GitHub Free | Done 2026-12-29: a sha256 recorded in the build's own run replaces them ([decision 0006](../decisions/0006-prebuilt-ci-tools.md)) |
| README badges read Actions; they break once private and vanish with the workflows | Pane badges (pane decision 0002); [phase 7](../../issues/private-github-phase-7-flip.md) |
| Already cleared | Pane's anonymous reads (PRV-001 baseline has no pane entry), apps link to GitHub (#1711), the gate restores stray `main` commits (`forge/merger/src/coord.rs`), the relay refuses `main` and tags (`secrets/service/src/git_relay.rs`) |

### Run in parallel now (no shared files)

1. The job runner (`operate/job_runner/`): critical path, done.
2. The HTTP jobs one after another (free-tier-usage and
   public-surfaces are done; of jobs-retire-resources, old Pages
   deployments are done, approved deletions and branches are left)
   (`operate/job_engine/`, `infra/docs/secrets.toml`).
3. agent-github-token-read-only (`secrets/service/`).
4. security-txt-every-origin (`risk/`, each site's static folder).
5. downloads to R2 (`nightly-downloads.yml`, `standards/scripts/downloads.sh`, `controlled_chaos/evals.toml`).

Already running in other threads: phase 2 CI speedups (prebuilt CLIs, no
idle steps, then the shared CI image).

### Jim's spending choice for the PR checks

**Jim chose "wait for cash flow" (2026-12-23 05:23 UTC).** Jobs and
deploys still move off Actions, and the Container runner gets built. The PR
checks stay on Actions and the repository stays public until Jim picks a
seat, so phase 7 waits on that choice.

The plan above kept the Containers seat built and **off** until cash flow
allowed (Jim, 2026-12-06), and Cloudflare has a $10 a month budget. Going
private without paying GitHub means the checks run on Containers, billed
on active vCPU ($0.000020 a vCPU-second) and provisioned memory
($0.0000025 a GiB-second) past Workers Paid's included 375 vCPU-minutes
and 25 GiB-hours ([pricing](https://developers.cloudflare.com/containers/pricing/)).
Rough estimate, to be measured by the seat's first week:

| Volume | Container money a month |
| --- | --- |
| Today's checks uncut (about 1,500 runner-hours) | about $300 to $400 |
| After phase 2 (about 4,500 minutes a month, the plan's target) | about $20 to $60 |
| 5x after phase 2 | about $100 to $300 |

So phase 2 has to land before the seat goes on, and the Cloudflare budget
rises with it. The other seats stay as designed: a self-hosted box on
Flux (about $15 to $30 a month, more to run) and break-glass on forge
runners.

## Roadmap

Each phase is an issue file in [`forge/issues/`](../../issues/) (epic `Private GitHub`).
Phases 1 to 3 can run in parallel; 4 needs 2; 5 needs 4's artifacts; 6 and
7 come last.

| Phase | Outcome | Minutes a day saved (est.) | Gate to leave it |
| --- | --- | --- | --- |
| 1. Bots off runners | Human review, PR summary, closed-PR cleanup and the retired auto-review and Gate Land crons run as Worker webhooks or are deleted. CodeQL replaced by Semgrep in the checks. | about 1,000 | No workflow in `.github/workflows/` runs on `pull_request` events except CI |
| 2. Cheaper CI & lefthook parity | Decision 0006 phases 1 to 4 (prebuilt tools, image, lock-keyed caches), trusted CI **never** on draft PRs (only on ready changes and changed projects), `prs_per_day = 13` (Jim, 2026-12-15), full lefthook/CI parity so CI fails rarely, nightly CI only for projects changed since their last green run, coverage weekly | about 3,000 | A week of PR CI under 5 minutes a change on average and <= 13 ready PRs/day, with lefthook running the same checks as CI |
| 3. Product schedules off runners | Bear Down scores live from a Worker, so game day needs no rebuild ([real-time plan](../../../bear_down/docs/plans/2026-12-real-time.md) phase 2); game downloads to R2 with macOS built weekly; eval and feedback crons move to their domains' Cron Triggers | about 300, and no hourly game-day rebuilds | No scheduled product build on a forge runner |
| 4. Runner seats behind one port | The trusted `mise run //:pr-ci` runs behind one runner port with three seats, picked by a switch in pane (vendor standard). **Active: forge-hosted runners** (GitHub Actions for PRs, GitLab CI for MRs). **Second seat, built and off: Cloudflare Containers** (a Worker and Workflow start a Container from the pinned CI image and post `jimhillr/checks` to both forges), tested locally, never deployed until Jim turns it on, so no Workers Paid spend ([issue](../../issues/private-github-containers-seat.md)). **Third seat, designed and off: a self-hosted box on Flux** running the GitHub and GitLab runners. | 0 while forge runners are active; the rest of PR CI once Containers is on | The Containers seat passes its local test and the pane switch flips seats in a dry run ([forge-independent CI](../issues/forge-independent-ci.md) done when a seat posts one result to both forges) |
| 5. Deploys off runners | The deploy Worker releases the artifacts the trusted run built (stored in R2), through Cloudflare's API, under its leases ([deploy plan](../../../deploy/docs/plans/2026-11-multi-forge-deploys.md)). OpenTofu runs on our runner. Pane redeploys the same way. | about 1,700 | `push-main.yml` and `weekly-cd.yml` deleted |
| 6. Public dependencies cleared, main guarded | Every row in the table above fixed or answered, and `main` guarded without rulesets (below): pane's reads authenticated, no github.com links in apps, downloads on R2, security contact on our origins, Dependabot verified | n/a | `chores` check finds no anonymous GitHub read or link in deployed code, and a drill shows a stray push to `main` refused or put back |
| 7. Flip to private | Non-CI workflows off runners, ready-PR cap (`<= 13/day` at `<= 5 min/PR`, no draft CI) holds seven days in a row under the 2,000 min/month private allowance (or Containers seat turned on), then Jim flips GitHub and GitLab to private from a runbook, and the free-tier check expects private | n/a | Both forges private, within 2,000 free min/month at \$0/month |

### What stays on a forge's runners

Once Containers is on, only break-glass: the trusted checks if it is down (Actions first,
GitLab CI if GitHub is down), and Gate Land if the gate Worker is down. With
2,000 private Actions minutes and 400 on GitLab, that covers
about 200 changes on Actions at today's 10 to 15 minutes each, or about
two to three days of a full outage. Past that, landings wait, which is the
free-tier rule (stop, never pay).

### Guarding main without rulesets

Today a GitHub ruleset keeps everyone but the gate off `main`. GitHub
Free doesn't enforce rulesets on a private repository, and Jim won't
upgrade GitHub to get them back (2026-12-06). Users' trust still needs
"nothing unreviewed reaches `main`", so phase 6 builds it from parts we
own, in three layers:

1. **Prevent: only the gate can write `main`.**
   - **GitLab** protects `main` with its own protected branches, free on
     private projects: only `jimhillr-gate` may push, nobody may merge.
     GitLab becomes the enforced copy.
   - **GitHub agents never hold a token that can write `main`.** The
     secret management stops handing agent sessions a GitHub token with
     `contents: write`. Agents push branches through a small push guard
     on secret management (git smart-HTTP, the same protocol the gate already
     speaks) that holds the agent App's write token itself and refuses
     any update to `refs/heads/main`, any tag and any force-push to a
     branch it didn't create. API calls that write contents go through
     the same guard. Dependabot only writes its own branches.
   - **People.** Jim's own account can still push or press a merge
     button on GitHub, and nothing there can stop it without rulesets.
     Auto-merge stays off ([the gate lands every PR](../../../AGENTS.md)),
     and layer 2 catches the rest.
2. **Detect: the gate checks `main` on both forges.** Its coordinator
   already knows the canonical `main` from its ledger. On every webhook
   push to `main` and on its existing cron it compares each forge's
   `main` with the ledger. A SHA the gate didn't land stops all landings
   at once and opens an incident
   ([incident process](../../../operate/docs/decisions/0001-incident-process.md)).
3. **Restore: the gate puts `main` back.** With landings stopped, the gate
   pushes the ledger's `main` back to the forge that drifted (the one
   force-push it is allowed), keeps the stray commit on a
   `stray/<sha>` branch for review, and pages Jim. Deploys only ever
   release SHAs from the ledger (deploy leases), so a stray commit is
   never deployed even before it's put back.

The gap left is the minutes between a stray push and the gate noticing
it on GitHub, during which nothing lands or deploys from it. GitLab has
no such gap.

### What we rejected

- **Trust the agents' own hook runs as CI.** It costs nothing, but a
  session that can push can also claim a pass. Users' trust comes first, so
  the gate needs a run it controls.
- **Cloudflare Workers Builds as general CI.** 3,000 free build minutes a
  month, but one build at a time and 20 minutes a build
  ([limits](https://developers.cloudflare.com/workers/ci-cd/builds/limits-and-pricing/)),
  and it is meant for building Workers. It is a good second seat for
  Worker deploys in phase 5, not for the checks.
- **Buy GitHub Pro, Team or Actions minutes**, including Pro at $4 a
  month for private rulesets. Jim, 2026-12-06: "I'm trying to reduce my
  dependency on GitHub not upgrade it." Per-minute billing also has no
  hard cap.

## Cost at scale

Projects now: 31 (`ls */docs/cost.toml | wc -l`, 2026-12-06). Changes a
day: about 30 now, 150 at 5x and 3,000 at 100x (the
[merge gate roadmap](2026-12-merge-gate-roadmap.md)'s figures). A trusted
run is estimated at 8 runner-minutes after phase 2.

| Scale | Projects | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | 31 | $0 while the Containers seat is off and GitHub stays public (Workers Free for phases 1 to 6). When Jim turns Containers on: about $40 to $60 metered ($5 Workers Paid plus usage). The off self-hosted seat would be about $15 to $30 for one box | Workers Free requests about 5,000 of 100,000 a day. GitHub private minutes 0 of 2,000 on a normal day | About 25 to 35 PRs once across the seven phases, then about 2 a month |
| 5x | 155 | $0 while off; Containers about $200 when on (two self-hosted boxes would be $30 to $60) | Containers spend when on (about 20 container-hours a day) | About 4 PRs a month for runner care and caches |
| 100x | 3,100 | Containers about $4,000 when on, which is the trigger to turn on the self-hosted seat (15 to 25 boxes, $300 to $600) and then buy our own FluxNodes ([decision 0002](../decisions/0002-hosting-direction-flux-oxide.md)) | Runner hours (about 400 a day) and Workers Free requests, past 100,000 a day, so Workers Paid at $5 | About 10 PRs a month; batching and merge trains from the gate roadmap phase 6 are required |

What gives first as it grows, and what we would do then: while the
Containers seat is off, nothing, because GitHub's runners are free on a
public repository. Once it is on, Containers money grows with changes
(caches and changed-only builds keep each run small); past about $200 a
month the self-hosted seat is cheaper, and at 100x Workers requests need
Workers Paid too. Forge minutes stay a reserve.

## Downsides

- **Without rulesets GitHub can't refuse a stray write to `main`**, only
  have it found and put back within minutes. Agents can't make one (the
  push guard), GitLab refuses it outright, and nothing lands or deploys
  from it, so the exposure is a short window on one forge.
- **A runner we run can go down.** Mitigated by break-glass on each
  forge's own runners, and by a second box at 5x. Its outage pauses
  landings, never lets an unchecked change land.
- **A self-hosted runner is a new place secrets could leak.** It holds no
  deploy or infra tokens until phase 5 moves OpenTofu there, and then only
  under the deploy lease. Self-hosted runners are only safe on private
  repositories (forks can't trigger them), which phase 7 gives us.
- **Losing GitHub's free security features** on private (CodeQL, private
  vulnerability reporting, push protection). Semgrep, osv-scanner and
  gitleaks replace the scans, and our own security contact replaces the
  reporting form. This is a real reduction in defence in depth until those
  land, so phase 7 waits for them.
- **Stars, watchers and public forks** are lost or detached when a public
  repository goes private. That part can't be undone by flipping back.
- **New spend** only when Jim turns the Containers seat on, about $40 to
  $60 a month now. Until then GitHub stays public, so the flip waits for
  cash flow.
- **The minutes sample is one Sunday.** Phase 1 adds a daily minutes
  ledger so later phases are judged on a week of numbers.

## Questions for Jim (one at a time)

1. **Approve this plan and its decision** ($0 now)? Recommended: yes, so
   phases 1 to 3 start; they also save GitLab minutes.
2. **Later, when cash flow allows: turn the Containers seat on** (about
   $40 to $60 a month now, Workers Paid). Until then GitHub's runners
   carry CI and the repository stays public, because trimmed CI (phase 2)
   is still about 4,500 minutes a month against 2,000 private.
