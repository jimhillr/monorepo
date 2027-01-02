# Monorepo

Monorepo for all projects

## Repo health

Each badge shows the latest run on `main` of a check that guards the whole
repo. The "PR triage" scheduled task checks them three times a day and
tries to fix any that is red with a pull request. Badges are served by
GitHub for free and add no workflow runs, so they cost $0. See
[standards/docs/repo-health.md](standards/docs/repo-health.md).

The tables are written from
[standards/repo-health.toml](standards/repo-health.toml) by `chores
repo-health --write`, and pane's Repo health summary reads the same file, so
the two always show the same badges. Edit the TOML, never the tables.

<!-- repo-health:start -->

### Build and deploy

Whether `main` builds, passes its evals and deploys, now and every week.

| Area | Status | Runs | Checks |
| --- | --- | --- | --- |
| Main CI/CD | [![Main CI/CD](https://github.com/jimhillr/monorepo/actions/workflows/push-main.yml/badge.svg)](https://github.com/jimhillr/monorepo/actions/workflows/push-main.yml) | Every push to `main` | Repo audit (`mise run //:audit`: standards, issue files, human-task runbooks, cost check, eval check, security rules, threat check), then CI, evals and deploy for each changed project |
| Nightly CI | [![Nightly CI](https://github.com/jimhillr/monorepo/actions/workflows/nightly-ci.yml/badge.svg)](https://github.com/jimhillr/monorepo/actions/workflows/nightly-ci.yml) | Weekly | Audit, CI and evals in every project, so toolchain and dependency drift shows within a week |
| Weekly CD | [![Weekly CD](https://github.com/jimhillr/monorepo/actions/workflows/weekly-cd.yml/badge.svg)](https://github.com/jimhillr/monorepo/actions/workflows/weekly-cd.yml) | Weekly | CI and deploy of every site, so expired secrets and broken deploys show |
| Nightly downloads | [![Nightly downloads](https://github.com/jimhillr/monorepo/actions/workflows/nightly-downloads.yml/badge.svg?branch=main)](https://github.com/jimhillr/monorepo/actions/workflows/nightly-downloads.yml?query=branch%3Amain) | Weekly | macOS and Android builds of the games |
| tofu_state | [![tofu_state deploy](https://github.com/jimhillr/monorepo/actions/workflows/tofu-state-deploy.yml/badge.svg)](https://github.com/jimhillr/monorepo/actions/workflows/tofu-state-deploy.yml) | Push to `main` | Deploy of the OpenTofu state Worker (decision 0009) |
| Pane redeploy | [![Pane redeploy](https://github.com/jimhillr/monorepo/actions/workflows/pane-redeploy.yml/badge.svg)](https://github.com/jimhillr/monorepo/actions/workflows/pane-redeploy.yml) | After each eval run on `main` | Redeploys pane so its Requirements section shows the eval results just stored |
| Tools CLIs | [![Tools CLIs](https://github.com/jimhillr/monorepo/actions/workflows/tools-clis.yml/badge.svg)](https://github.com/jimhillr/monorepo/actions/workflows/tools-clis.yml) | Push to `main` that changes the `chores`, `cost`, `evals`, `risk` or `royalty` CLI (their paths in `forge/ci/tools.lock`) | Builds each of those CLIs once per version, records each sha256 in its run and publishes each as a release, so pull request CI and the daily checks download them, after checking that record, instead of building them |
| Tools CI image | [![Tools CI image](https://github.com/jimhillr/monorepo/actions/workflows/tools-ci-image.yml/badge.svg)](https://github.com/jimhillr/monorepo/actions/workflows/tools-ci-image.yml) | Push to `main` that changes `forge/ci/image/` | Builds the shared `jimhillr-ci` image once per version, checks its tools answer, and publishes it to GitHub's container registry with an SBOM and provenance ([forge/ci/image](forge/ci/image/README.md)) |
| Bear Down game day | [![Bear Down game day](https://github.com/jimhillr/monorepo/actions/workflows/bear-down-gameday.yml/badge.svg)](https://github.com/jimhillr/monorepo/actions/workflows/bear-down-gameday.yml) | Hourly while NFL games finish (Sunday, Thursday, Saturday and Monday nights, and December 25, September to February) | A quick check, then CI and deploy of bear_down from `main` only when a game the live guide lists has gone final, so a final score reaches the rooting guide within about an hour ([bear_down decision 0015](bear_down/docs/decisions/0015-live-data-apart-from-the-simulation.md)) |

### Quality

How much of the code is tested, whether risk-critical code is proven, how many requirements are met in production, and whether we still check how Google sees our sites.

| Area | Status | Runs | Checks |
| --- | --- | --- | --- |
| Code coverage | [![Coverage](https://raw.githubusercontent.com/jimhillr/monorepo/coverage-results/badge.svg)](https://github.com/jimhillr/monorepo/tree/coverage-results) [![Nightly coverage](https://github.com/jimhillr/monorepo/actions/workflows/nightly-coverage.yml/badge.svg)](https://github.com/jimhillr/monorepo/actions/workflows/nightly-coverage.yml) | Weekly | Line coverage of every Rust project with cargo-llvm-cov, total over all projects (COV-001: under 85% fails the run, except the projects listed in `standards/coverage.toml`) |
| Formal verification | [![Weekly verification](https://github.com/jimhillr/monorepo/actions/workflows/weekly-verification.yml/badge.svg)](https://github.com/jimhillr/monorepo/actions/workflows/weekly-verification.yml) | Weekly, and on a push to `main` that changes a proof | Every Kani proof over risk-critical code (`chores verify run`): each holds for every input up to its bound, not just the ones a test picked (FV-006, [formal-verification.md](standards/docs/formal-verification.md)) |
| Automated evals | On pane | Weekly, and on each push to `main` | Every eval a machine runs before a release, in CI today and in `s1` once it exists ([evals decision 0002](evals/docs/decisions/0002-two-piles-of-evals.md)). Green means every one that has run passes. The light also says how many `must` requirements have none |
| Human evals | On pane | Weekly, and on each push to `main` | The production checks only a person can do, such as a setting in a vendor's dashboard ([evals decision 0002](evals/docs/decisions/0002-two-piles-of-evals.md)). Each one waiting is a task in `issues/human/` |
| Live checks | On pane | Daily | Every live site and public Worker, asked what its evals ask, and the repo's own rules, on our [job runner](operate/job_runner/README.md) ([evals.md](standards/docs/evals.md#stages)). An eval's result counts for 2 days |
| Eval triage | [![Evals triage](https://github.com/jimhillr/monorepo/actions/workflows/evals-triage.yml/badge.svg)](https://github.com/jimhillr/monorepo/actions/workflows/evals-triage.yml) | Daily | Files a `FIX` or `TODO` issue for each requirement that is not green and has no open issue, on the `evals-triage` branch for PR triage to open ([evals.md](standards/docs/evals.md#triage)) |
| Licenses | On pane | Daily, and on a pull request that changes dependencies | The license audit: every crate and npm package in a tracked lockfile and every vendored font against the allowed licenses in `standards/licenses.toml`, and what each project owes for what it ships (LIC-001 to LIC-007, [licenses.md](standards/docs/licenses.md)). Runs on our [job runner](operate/job_runner/README.md) |
| Google search audit | On pane | By hand, due every 60 days | Whether Google finds, indexes and trusts our sites: somebody reads Search Console and its findings become to-dos ([how](standards/docs/runbooks/google-search-audit.md)) |

### Threats

Code scanning, dependency advisories, leaked secrets, live sites and free-tier limits.

| Area | Status | Runs | Checks |
| --- | --- | --- | --- |
| Threats: advisories | On pane | Daily | Every package in every `Cargo.lock` and `package-lock.json` (as of the job engine's last deploy, at most a week old) against the OSV advisory database, on our [job engine](operate/job_engine/README.md) (SEC-003, SEC-004) |
| Threats: workflows | On pane | Daily | zizmor over every GitHub Actions workflow on `main`, on our [job runner](operate/job_runner/README.md): workflows that run a stranger's code, leak a secret or hold more permission than they need (SEC-005) |
| Threats: Dependabot | [![Dependabot](https://github.com/jimhillr/monorepo/actions/workflows/dynamic/dependabot/dependabot-updates/badge.svg)](https://github.com/jimhillr/monorepo/actions/workflows/dynamic/dependabot/dependabot-updates) | Dependabot's schedule | Dependabot's update runs (a red run means a manifest it can't update) |
| Free tiers | On pane | Daily | Our own [job engine](operate/job_engine/README.md) reads live usage against every Cloudflare free allowance, and Cloudflare's bill against its [budget](cost/budgets/README.md). Red at our budget, or at 80% of a free limit with no budget |
| Secrets in history | On pane | Weekly | gitleaks over every commit on every branch and tag, so a new rule finds an old secret (SEC-001, [Secrets](standards/docs/security.md#secrets)). Runs on our [job runner](operate/job_runner/README.md) |
| Resource sweep | [![Security scans](https://github.com/jimhillr/monorepo/actions/workflows/all-security-scans.yml/badge.svg)](https://github.com/jimhillr/monorepo/actions/workflows/all-security-scans.yml) | Weekly | Every live Cloudflare and GitHub resource against what the repo claims ([resources.md](standards/docs/resources.md#the-weekly-sweep)) |
| Threats: public surfaces | On pane | Weekly, and within a day of a change on `main` to what is exposed | The live Cloudflare account against the code: every host the IaC makes public, the threat model surface and endpoints that claim it, and every Worker, Pages domain and Access application that is live (THR-012, THR-013, [Public surfaces](standards/docs/security.md#public-surfaces)). Then it asks each live site whether it answers as its threat model says: sign-in, security headers and security.txt ([Live check](standards/docs/security.md#live-check)). Runs on our own [job engine](operate/job_engine/README.md) |

### Infrastructure

Whether the OpenTofu stacks apply, match what's live, and rotate their secrets.

| Area | Status | Runs | Checks |
| --- | --- | --- | --- |
| Infra apply | [![Infra apply](https://github.com/jimhillr/monorepo/actions/workflows/infra-apply.yml/badge.svg)](https://github.com/jimhillr/monorepo/actions/workflows/infra-apply.yml) | Push to `main` | OpenTofu plan with the plan guards (IAC-001 to IAC-006), then apply (decision 0007) |
| Infra drift | On pane | Weekly | Refresh-only plan of every stack: red when a live setting differs from state, or GitHub's private vulnerability reporting is off. Runs on our [job runner](operate/job_runner/README.md), with read-only credentials |
| Infra mint | [![Infra mint](https://github.com/jimhillr/monorepo/actions/workflows/infra-mint.yml/badge.svg)](https://github.com/jimhillr/monorepo/actions/workflows/infra-mint.yml) | Quarterly, after Jim approves | Rotates the minted infra passwords and tokens ([rotation plan](standards/docs/secret-rotation.md)) |
| Temporary resources | On pane | Daily | Deletes Pages previews older than 14 days and production deployments older than 30, never the current one ([resources.md](standards/docs/resources.md#temporary-resources)). Runs on our own [job engine](operate/job_engine/README.md) |
| Retired resources | [![All Retire Resources](https://github.com/jimhillr/monorepo/actions/workflows/all-retire-resources.yml/badge.svg)](https://github.com/jimhillr/monorepo/actions/workflows/all-retire-resources.yml) | Weekly | Deletes the projects, Workers and Containers Jim approved for deletion, once they are due, and branches 7 days after their PR closed ([resources.md](standards/docs/resources.md#safe-deletion-order)) |
| CI minutes | [![CI minutes](https://github.com/jimhillr/monorepo/actions/workflows/all-ci-minutes.yml/badge.svg)](https://github.com/jimhillr/monorepo/actions/workflows/all-ci-minutes.yml) | Daily | Yesterday's CI jobs against the [minutes budgets](forge/ci-budgets.toml), and how the minutes are trending |
| Actions storage | [![All Prune Actions Storage](https://github.com/jimhillr/monorepo/actions/workflows/all-prune-actions-storage.yml/badge.svg)](https://github.com/jimhillr/monorepo/actions/workflows/all-prune-actions-storage.yml) | Daily | Deletes superseded Rust caches, caches idle for 3 days and smoke-test reports older than 1 day, then the caches used longest ago until 80% of the budget is left ([resources.md](standards/docs/resources.md#temporary-resources)) |
| Pane reads GitHub | On pane | Each time pane loads, at most every 5 minutes | Whether pane's own Worker can read GitHub, which Approve and Acknowledge need ([its GitHub App](standards/docs/runbooks/make-pane-github-app.md)) |

### Data

Whether products' live data is right, and people's deleted accounts.

| Area | Status | Runs | Checks |
| --- | --- | --- | --- |
| Bear Down live | On pane | Each time pane loads | Whether the product itself says it is live or degraded ([its checks](bear_down/live/README.md#what-is-wrong-right-now)) |
| Account deletions | On pane | Hourly, and asked each time pane loads | Every account somebody deleted or kept moves on in every product and in Auth0 ([the account service](auth_sdk/account_worker/README.md)) |

<!-- repo-health:end -->

# Getting Started

Only [mise](https://mise.jdx.dev/getting-started.html) needs to be installed
system wide. Each project lists its own tools (Rust, Node, dx, wrangler, ...)
in its `mise.toml`, and every project has the same tasks:

```bash
cd <project>
mise install      # install the project's tools
mise run ci       # format check, lint, build and test
mise run fix      # apply formatting and lint fixes
mise run dev      # run it locally
mise run release  # release build
mise run deploy   # deploy, for projects that deploy
```

From anywhere in the repo, `mise run //:audit` checks the repo standards and
`mise run '//...:ci'` runs CI in every project. See
[standards/docs/mise.md](standards/docs/mise.md).

# Contribute

- All issues are contained within the codebase as TODO's. Use todo tree extension to find work.

# Working with Git LFS Files

Large binary files (PDFs, archives and more) are Git LFS files. Their bytes are in our own LFS store, whichever forge you cloned from; [.lfsconfig](.lfsconfig) names it. A clone or pull downloads none of them.

The store is private, so sign in to it first: [forge/lfs_worker](forge/lfs_worker/README.md#using-it) has the commands for a person and for a CI job, and [big-files.md](standards/docs/big-files.md#fixing-a-failure) the one for an agent. Then fetch what you need:

```bash
# One file
git lfs pull --include="path/to/file.pdf" --exclude=""

# Every LFS file in this checkout
git lfs pull --include="*" --exclude=""
```
