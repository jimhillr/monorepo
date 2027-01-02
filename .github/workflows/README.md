# GitHub Actions Workflows

## Repo health badges

Every workflow that runs on `main` by itself (a push to `main` or a
schedule) has a status badge in the "Repo health" table of the root
README, and PR triage checks them three times a day
([standards/docs/repo-health.md](../../standards/docs/repo-health.md)).
A new workflow like that adds its badge in the same PR;
`jimhillr/workflow_tests/tests/readme_badges_tests.rs` fails otherwise,
and when a row's `runs` words don't match its cron, because pane decides
from those words when a report is late.

**A schedule stops with its account.** GitHub runs a schedule as whoever
last changed its `cron:` line on `main`, and stops it, without a word,
when that account is gone. Five schedules (Evals Triage, Infra Drift,
which has since moved to our job runner, All Retire Resources, Telemetry
Feedback Export, since retired, and Infra Mint) last ran before the `jimhillr-agt` user was deleted on 2026-12-19; every schedule
whose cron line the gate had landed kept running. A commit that changes the
cron line starts it again, as the gate's account, so if the gate ever
moves to a new account, change every `cron:` line once. The lasting
answer is our own job engine
([plan](../../operate/docs/plans/2026-12-off-github-actions.md)).

## CI/CD with mise

Every project is a directory with a `mise.toml` that includes one shared task
file from `standards/tasks/`, so every project has the same tasks (`ci`, `fix`,
`build`, `test`, `dev`, `release`, `deploy`). The rules are in
[standards/docs/mise.md](../../standards/docs/mise.md).

### mise-projects.yml (reusable)

Called by the three workflows below.

1. **plan** runs `mise run //:audit` (the repo standards check), then lists
   the projects to run: those affected since the `base` input
   (`mise run //:affected`), or every project when `base` is empty
   (`mise run //:projects`). See `standards/scripts/affected.sh` for what
   counts as affected (files inside the project, shared task files it
   includes, Cargo path dependencies, and `# affected-by:` lines).
   Deploy runs also list every project marked `# deploy-on-every-push`
   (pane, whose snapshot reads the whole repo).
2. **ci (&lt;project&gt;)** runs once per project: installs the project's tools
   with `jdx/mise-action` (cached once per set of tools, so projects with
   the same `[tools]` share an entry), restores the project's Rust cache (below) and
   the admin CLIs' shared one (saved once, by the plan job), runs `mise run ci`, and
   then `mise run evals` (stage `ci` eval results in the job summary and a
   14-day artifact), and, when the `deploy` input is true, `mise run
   release` in a step with no secrets, then `mise run deploy`, which only
   uploads what release built (SEC-008: nothing compiles while the
   Cloudflare token is set).
   A project with a `DEPLOY_BUNDLE` in its mise.toml `[env]` skips that
   release step and deploys what the next job built.
   The Rust cache follows the Cargo workspace, since that is where a member
   compiles. A deploying project whose release compiles other folders too
   names them in `RELEASE_BUILDS` in its mise.toml `[env]`, paths apart by
   spaces (`pane/cloudflare` names `../web`), and only its deploys from `main`
   save its cache, so the cache always holds a release. A member that
   doesn't deploy restores its workspace's cache and never saves one.
   Name only a folder that saves more minutes than its megabytes push out
   of the 8 GB budget.
   A deploying project can set `RELEASE_CACHE` in its mise.toml `[env]`:
   each deploy from `main` that passes its `cd` evals then saves that build
   folder in the Actions cache, and a run with the `reuse_release` input
   restores the latest one. When no commit since it affects the project
   (`affected.sh`), that run skips `mise run ci` and its evals, and the
   release task sees `RELEASE_REUSED=1` and keeps the bundle, so deploy
   refreshes only its data (Bear Down's game-day runs). A project with no
   Playwright of its own restores the Playwright cache of its `SMOKE_DIR`
   for its smoke tests, and never saves it.
3. **bundle (&lt;project&gt;)** runs before a deploying project's job when it
   sets `DEPLOY_BUNDLE`: `mise run release` with no secret, no environment
   and no identity token, kept with its SHA-256 as an artifact for one day
   ([standards/docs/mise.md](../../standards/docs/mise.md#bundles)).

### evals-store.yml (reusable)

Called by `push-main.yml` and `nightly-ci.yml` after `mise-projects.yml`,
never by pull requests. Its one job downloads every project's
`evals-results-<project>` artifact from the run and commits them to the
long-lived `evals-results` data branch (`standards/scripts/evals.sh store`,
see [standards/docs/evals.md](../../standards/docs/evals.md#results-and-verdicts)).
It is the only CI job with `contents: write`, granted on the calling job
only, and its only push is to `evals-results` (SEC-007). It never fails the
run. It is a separate workflow because a reusable workflow whose job asks
for write fails to start when a caller (pull requests) grants only read.

### evals-triage.yml

Daily at 4:43 AM Pacific, after Nightly CI and Weekly CD. Runs
`standards/scripts/evals.sh triage`, which writes a `FIX` or `TODO` issue
file for each requirement that is not green and has no open issue, and
force-pushes them as one commit to the `evals-triage` branch; PR triage
opens the pull request from it (a PR opened with the workflow's own token
would run no CI). Its only pushes are to `evals-triage` (SEC-007). Nothing
is pushed on a quiet day. See
[standards/docs/evals.md](../../standards/docs/evals.md#triage).

### evals-fire-drill.yml

Run by hand (and on pull requests that change the drill): breaks one
production `http` eval on purpose against the live site and checks the
requirement turns red, that triage would file it, and that it turns green
again (`evals drill`), with results kept in memory. Read-only; it never
pushes. See "Fire drill" in
[standards/docs/evals.md](../../standards/docs/evals.md#fire-drill).

### pull-request-ci.yml

Runs on every pull request against the projects it changes, except one of
documents only, which gets no CI
([forge decision 0024](../../forge/docs/decisions/0024-no-ci-for-docs-only-changes.md)). Never deploys.
`workflow_dispatch` runs every project on a branch.

A **Secret scan** job runs gitleaks over the PR's commits
(`standards/scripts/secrets-check.sh range`, SEC-001 in
[standards/docs/security.md](../../standards/docs/security.md)).

A **Dependency audit** job runs cargo-deny and `npm audit` for the lockfiles
the PR changes (`standards/scripts/deps-check.sh`, SEC-003 and SEC-004).
Warnings only for now, so CI result doesn't wait for it.

A **Cost summary** job runs `cost summary --base origin/<base>` (the `cost`
project, [standards/docs/cost.md](../../standards/docs/cost.md)) and writes
what the PR changes about cost to the job summary: cost files changed, and
services, usage, money and budgets that moved. It labels the PR `cost` when
anything moved, and `needs-human` when it adds a vendor or money to a project
or raises a budget. Informational, so CI result doesn't wait for it.

A last job, **CI result**, always runs after the projects and the secret scan
and passes only when every project passed and no secret was found. It is the one check the `main` ruleset should
require, so GitHub auto-merge waits for green CI (see the Auto-merge section
of `standards/docs/pull-requests.md`). Rename it only together with that
ruleset.

### pull-request-summary.yml

Runs when a pull request is opened, edited, reopened, pushed to or marked ready, and
warns (PR-001, `mise run //:pr-summary`, `standards/scripts/pr-summary-check.sh`)
when its description is missing a section (Attention, What changed, Why,
Cost changes, Risk changes, Details), has an unknown attention tag, has a
summary over its word limit, or changes a plan or decision (from the merge
commit's diff, so it checks out two commits) without the Now, 5x and 100x
cost estimates ("Pull request descriptions" in
[standards/docs/pull-requests.md](../../standards/docs/pull-requests.md)).
Warnings only, so it never fails and CI result doesn't wait for it. It runs
on edits, so fixing the description clears the warning without re-running
project CI.

### pull-request-human-review.yml

The **`human-review` label** (PR-004, Jim, 2026-11-27). Runs when a pull
request is opened, edited, pushed to, labelled or reviewed. A PR with a red
attention tag (`must-requirement-changed`) or a cost change, from its diff
(`chores badges`), its description's Attention section or the `cost` label,
is labelled `human-review` until a human collaborator (never an `-agt`
account, `jimhillr-reviewer`, a bot or a non-collaborator) approves its head
commit. It is not a CI check (Jim, 2026-11-28): it posts no status, its job
(`Human review label`) is green whenever it ran, and it clears the pending
`Human review` status an earlier version left on a commit. The label holds
the PR because `jimhillr-reviewer` refuses it and only a human's approval
can then merge it. It builds `chores gate` from the base branch, so a PR
can't change its own rules. See "Human review" in
[standards/docs/pull-requests.md](../../standards/docs/pull-requests.md).

### push-main.yml

Runs on every push to `main` except one of documents only (the same `paths:` as
`pull-request-ci.yml`): `mise run ci` then `mise run deploy` in each
project the push changed. Only the cloudflare projects deploy anything; they
build their web app and publish it with `wrangler pages deploy`, which needs
`CLOUDFLARE_API_TOKEN`, a secret of the `production` environment that only
main may use, and the `CLOUDFLARE_ACCOUNT_ID` repository secret.
Runs have no concurrency group, so every push gets its own CI and deploy;
a group would let GitHub cancel queued runs and skip them.

The **hand-over** job then sends each `bundle` artifact to the
[deploy service](../../deploy/service/README.md) with the job's GitHub
identity token. It is the only job here that may ask for one, so it checks
nothing out and runs no project code.

Every deploy job runs in the `production` environment, the only place the
deploy token is, and GitHub hands it only to runs on main, so a branch's
own copy of a workflow can't deploy
([runbook](../../standards/docs/runbooks/move-deploy-token-to-production.md)).
A project with `DEPLOY_URL` in its `mise.toml` `[env]` is listed under
Deployments with its URL, and the job summary shows the production URL, this deployment's URL and
the commit. A Worker with no public address sets `DEPLOY_PRIVATE = "1"`
instead and deploys with no URL. `workflow_dispatch` with no inputs checks and deploys every
project; with `project` and `ref` it redeploys that one project at that ref,
which is how to roll back (see `standards/docs/mise.md`).

### nightly-ci.yml and weekly-cd.yml

**Nightly CI** runs `mise run ci` in every project on Sundays at 2 AM
Pacific (weekly, despite its name, since [forge decision 0009](../../forge/docs/decisions/0009-private-github.md)), so new
toolchain or dependency releases show up within a week, even in quiet
projects. **Weekly CD** runs Sundays at 2:30 AM Pacific in every project that deploys (has
`DEPLOY_URL` or `DEPLOY_PRIVATE`), running `mise run ci` then `mise run deploy`, so expired
secrets and broken deploys show up within a week. It also runs as the new year begins (12:10 AM Pacific on 1 January), so pages built
ahead show the new copyright year ([COPY-103](../../standards/docs/copyright.md)). It needs the same
Cloudflare secrets as `push-main.yml`. They are two workflows so the README
has a separate badge for each.

Every deploy, here and in `push-main.yml`, runs only after `ci` passed in
the same job, one job at a time for each project. `standards/scripts/deploy-check.sh`
skips it when a newer commit is live, so an older run never overwrites a
newer deploy, and steps aside for a newer commit on main only while the
live version is under 30 minutes old.

Tests: `jimhillr/workflow_tests/tests/mise_workflow_tests.rs` and
`deploy_check_tests.rs`.

### nightly-downloads.yml

**Nightly downloads** runs on Sundays at 2:30 AM Pacific, with Weekly CD, for every
game with `RELEASE_TAG` in its `mise.toml` (`mise run //:downloads`). It runs
`mise run ci`, then `mise run release:macos` on a `macos-15` runner and
`mise run release:android` on Ubuntu, and publishes both with
`standards/scripts/downloads.sh publish` to the R2 bucket
`jimhillr-artifacts`, served at `https://artifacts.jimhillr.com/<tag>/`
(standards decision 0047), with a `<tag>/manifest.json` naming
the commit and date of each file.
Each platform has its own build and publish job, so one never waits for the
other: when macOS gets no runner, Android is still published. The missing one
keeps its last build and its own date in the manifest, and the run is red.
The YAML anchors in the file keep the two platforms' steps in one place.
The file names never change, so the download links never change. It then
mirrors the files to the game's GitHub prerelease, best effort, moving the
tag to the commit built. Pull requests that change the game or its build run the same builds
without publishing; `workflow_dispatch` publishes on demand. Only the publish
jobs get `contents: write`. The optional `ANDROID_KEYSTORE_BASE64` and
`ANDROID_KEYSTORE_PASSWORD` secrets sign the APK in their own step, after the
build, so no build code runs while they are set (SEC-009). See "Game builds" in
`standards/docs/mise.md`.

Tests: `jimhillr/workflow_tests/tests/downloads_workflow_tests.rs`.


## Infrastructure as code

`infra-plan.yml` plans every infra stack on PRs that change `infra/`, with
read-only credentials and no lock. `infra-apply.yml` plans on `main` in the
`infra` environment and applies exactly that saved plan, in `infra`, or in
`infra-credentials` after Jim's approval when it changes a credential
(decision 0010). The weekly drift check runs on the
[job runner](../../operate/docs/runbooks/infra-drift.md).
`tofu-state-deploy.yml` deploys the OpenTofu state Worker (`tofu_state`,
decision 0009) in `infra`. `infra-mint.yml`, run by hand in
`infra-credentials`, mints every other infra secret straight into GitHub
secrets from the bootstrap credentials (decision 0011).
`infra-bootstrap-admin.yml`, which only Jim can start by hand and which
waits for his approval in `infra-credentials`, saves another email for
every app's first admin than the one Infra Mint finds
([runbook](../../standards/docs/runbooks/bootstrap-first-admin.md)). Every
job that touches state on `main` shares the `infra` concurrency group. Details are in `infra/README.md` and
`tofu_state/README.md`. Tests: `jimhillr/workflow_tests/tests/infra_workflows_tests.rs`
and `tofu_state_deploy_tests.rs`.

## pane-redeploy.yml (Pane redeploy)

Runs when Push Main CI/CD, Nightly CI or Weekly CD finishes on `main` (and
on `workflow_dispatch`), and deploys `pane/cloudflare` from the latest
`main` through `mise-projects.yml`. Those runs store their eval results on
the `evals-results` branch after their own jobs, so this redeploy is what
puts the new verdicts and runs on each Project page's Requirements section
(pane's snapshot reads the branch at build time). A newer run cancels a
pending redeploy (`pane-redeploy` concurrency group). Our job runner now
brings pane new results without a rebuild, so this workflow goes once that
is seen working live
([to-do](../../forge/issues/deploys-1-delete-pane-redeploy.md)). Tests:
`jimhillr/workflow_tests/tests/pane_redeploy_workflow_tests.rs`.

## pane-report.yml (Pane report)

Runs when any workflow with a light on pane's Repo health finishes on
`main` (`workflow_run`; never a pull request's run) and posts that run's
result to pane's `POST /api/reports`, which keeps it in pane's D1
database. After each Infra Apply, each run that deployed pane, and on
`workflow_dispatch`, it also
sends the latest finished run of every such workflow. The job signs in
with its own GitHub Actions OIDC token (`id-token: write`, audience
`jimhillr-pane`); no secret is stored. Pane turns a light red as "No
report" when its report is late, so this workflow failing shows on
pane too ([pane decision 0003](../../pane/docs/decisions/0003-traffic-lights-and-read-only-api.md)
point 4). It also works out two lights no workflow of ours reports: Threats:
Dependabot, from the last try at each manifest in the past 8 days (a failed one
stops counting once `main` no longer has the versions or lockfile it was
about, since GitHub never tries it again), and Eval
coverage, from `verdicts.json` on `evals-results` (`contents: read`). Its two lists follow the badges in `standards/repo-health.toml`;
`pane/cloudflare/tests/integration_tests.rs` fails when they don't.
`jimhillr/workflow_tests/tests/pane_report_workflow_tests.rs` tests the
Dependabot light.

## bear-down-gameday.yml (Bear Down game day)

Runs every 10 minutes while NFL games finish, September to February: Sunday
from 20:05 UTC to 05:55 UTC on Monday, the same early-morning hours on
Sunday for Saturday's games, and 03:05 to 05:55 UTC after Thursday and
Monday night games (and on `workflow_dispatch`). December 25's games get
two runs an hour, at 21:15 to 23:45 UTC that day and 01:15 to 02:45 and
05:15 to 06:45 UTC the next. GitHub starts scheduled
runs late or drops them when it is busy (1 of 10 ran on 2026-12-13, 8
hours late), so
[odds-compute-container-seat](../../bear_down/issues/odds-compute-container-seat.md)
starts the computation from Bear Down's own live Worker on each final. Its `check` job first
runs `bear_down stale` (about a minute): the live guide is out of date
only when its inputs key (bear_down decision 0019) no longer matches
what games.csv and the code make now, since a game in progress changes
nothing in it. Only then (or when the run was
started by hand, or the live guide can't be read) it deploys
`bear_down/cloudflare` from the latest `main` through `mise-projects.yml`,
which reruns the season simulation with the newest results, so a final
score reaches the rooting guide within minutes of a run starting instead
of the next morning. It passes `reuse_release`, so the run starts from the last
release of the same code and simulates only the guides and a past week a
final just completed, about 20 seconds of data instead of 6 minutes; a
run started by hand with `whole` builds everything again. It is phase 1 of
[bear_down's real-time plan](../../bear_down/docs/plans/2026-12-real-time.md)
([decision 0015](../../bear_down/docs/decisions/0015-live-data-apart-from-the-simulation.md));
phase 3 runs the check every 10 minutes and makes the rebuild faster. Runs queue
one at a time and never cancel a deploy
that is under way (`bear-down-gameday` concurrency group). Tests:
`jimhillr/workflow_tests/tests/bear_down_gameday_workflow_tests.rs`.

## pull-request-review-decks.yml (Review decks)

Runs on pull requests that touch `docs/reviews/` (and on `workflow_dispatch`).
First records the narrated demo videos of the decks the pull request changes
(or of the deck folders in the `demos` input when run by hand) with
`docs/reviews/demo-recorder`, then builds every review deck to HTML and PDF
with the Marp CLI through `standards/scripts/review-decks.sh` (also
`mise run //:review-decks`) and uploads them, videos included, as the
`review-decks` artifact. See
[docs/reviews/README.md](../../docs/reviews/README.md).

## pull-request-android-tablet.yml (Android tablet)

Runs on pull requests that change Blue Eel's native app or its Android
files, and by hand (`workflow_dispatch`). It builds the app, uses it on a
tablet emulator with touches (`sparkhill/blue_eel/tests/android_tablet`),
then builds the unsigned `.aab` and checks it. Pictures of the screen are in
the `blue-eel-android-tablet` artifact for 7 days. It is here because the
emulator needs KVM. It has no schedule
([native-2-android-weekly](../../sparkhill/issues/native-2-android-weekly.md)).

## pull-request-ipad.yml (iPad)

Runs on pull requests that change the iPad's own files in Blue Eel, and by
hand (`workflow_dispatch`). On a standard `macos-26` runner, free while this
repo is public, it builds the app, uses it in an iPad simulator with touches
(`sparkhill/blue_eel/tests/ipad`), then builds the unsigned app for iPads and
checks it. Pictures of the screen are in the `blue-eel-ipad` artifact for 7
days. It has no schedule, like the Android one.

GitHub has too few Macs for free runs in December 2026: a job no Mac takes in
15 minutes ends as cancelled with no steps, and its run says "The job was not
acquired by Runner of type hosted". Nothing is wrong with the change. Try
again by moving the pull request to draft and back to ready.

## weekly-verification.yml

**Weekly verification** runs Sundays at 4:23 AM Pacific, by hand, and on a
push to `main` or a pull request that changes a proof, a
`docs/verification.toml` or the check itself. It installs the pinned Kani
(`chores verify setup`) and proves every harness in every risk-critical
crate (`chores verify run`, FV-006 in
[standards/docs/formal-verification.md](../../standards/docs/formal-verification.md)).
The run summary has each crate's proofs and names the listed crates with
none yet. Kani isn't cached, since a cache idle for 3 days is deleted.

Tests: `chores/src/verify/tests.rs` and
`jimhillr/workflow_tests/tests/verification_workflow_tests.rs`.

## nightly-coverage.yml

**Nightly coverage** runs on Sundays at 3:30 AM Pacific and by hand: one job per
top-level Rust project (`standards/scripts/coverage.sh projects`) runs
`mise run ci:deps` and then `coverage.sh run`, which runs the project's
tests under cargo-llvm-cov and writes its line coverage. A last **store**
job, the only one with `contents: write`, commits every result to the
`coverage-results` data branch with `coverage.sh store`, including the
README's coverage badge (COV-001 in
[standards/docs/testing.md](../../standards/docs/testing.md#code-coverage)).
No Rust cache, so the Actions cache budget is untouched.

Tests: `jimhillr/workflow_tests/tests/coverage_workflow_tests.rs` and
`standards/tests/coverage.test.sh`.


## all-dependency-audit.yml

Manual (`workflow_dispatch`): runs `standards/scripts/deps-check.sh --all`
(cargo-deny over every `Cargo.lock` and `npm audit` over every
`package-lock.json`) and `workflows-check.sh --all` (SEC-003, SEC-004, SEC-005
in [standards/docs/security.md](../../standards/docs/security.md)). The daily
runs are on our own engine, each with a light on pane: the advisories on
the [job engine](../../operate/job_engine/README.md) (OSV over HTTP), and
zizmor on the [job runner](../../operate/job_runner/README.md).

## all-ci-minutes.yml

Daily (7:10 AM UTC) or by hand: `chores forge minutes` checks yesterday's
jobs against [forge/ci-budgets.toml](../../forge/ci-budgets.toml), fails on
one over its budget, and prints how the minutes are trending from the daily
files it keeps for 35 days. It uses the prebuilt `chores` and only reads.

Free allowances and Cloudflare's bill are read by our own
[job engine](../../operate/job_engine/README.md), with a light and
**Run now** on pane.

Tests: `jimhillr/workflow_tests/tests/free_tier_tests.rs`.

## all-security-scans.yml

Weekly (Mondays, 7 AM Pacific) or by hand: the **resource sweep**
([resources.md](../../standards/docs/resources.md#the-weekly-sweep)), with
its own badge. The other security checks moved to our
[job runner](../../operate/job_runner/README.md) (secrets in history,
private vulnerability reporting) and [job engine](../../operate/job_engine/README.md)
(live sites against their threat models); the sweep
[follows](../../operate/issues/jobs-security-scans.md).

## all-codeql.yml

Advanced CodeQL setup ([decision 0008](../../standards/docs/decisions/0008-codeql-rust-weekly.md)),
which replaces GitHub's default setup:

| Language | When | Time |
| --- | --- | --- |
| JavaScript/TypeScript | every PR, every push to `main`, weekly | about 1 minute |
| GitHub Actions | every PR, every push to `main`, weekly | about 40 seconds |
| Rust (`build-mode: none`) | weekly (Sundays 2 AM UTC) and by hand (`workflow_dispatch`) | about 26 minutes |

Rust stays off PRs because a whole-repo Rust scan took about 26 minutes
(PR #382, 2026-01), and the merge rule waits for every check. On PRs, Rust
is covered by clippy (`mise run ci`) and cargo-deny (SEC-003 in
[standards/docs/security.md](../../standards/docs/security.md)). All results
go to the repository's Security tab.

Default setup must stay **off** in Settings > Code security while this file
exists: GitHub runs only one of the two. The workflow needs `contents: read`,
`security-events: write` (to upload results) and `actions: read`.

Tests: `jimhillr/workflow_tests/tests/codeql_workflow_tests.rs`.

## all-delete-branches.yml

Deletes remote branches without needing a local clone. Run it manually from the Actions tab (or the `workflow_dispatch` API) with:

- `branches`: branch names separated by spaces or newlines.
- `dry_run`: defaults to `true`, which only reports what would be deleted. Set it to `false` to delete.

The workflow never deletes the default branch or `evals-results`, and skips any branch that is the head of an open pull request. Branches that no longer exist are reported as not found. The run summary lists how many branches were deleted, skipped, missing, or failed.

`all-retire-resources.yml` calls it (`workflow_call`, same inputs) with the branches it retires, so both use the same guards.

### Permissions

- `contents: write` - To delete branch refs
- `pull-requests: read` - To find branches with open pull requests

## all-retire-resources.yml

Every Monday at 6:17 AM UTC, hours before the resource sweep, deletes the
branches whose newest PR closed more than 7 days ago, through
`all-delete-branches.yml` ("Temporary resources" in
[standards/docs/resources.md](../../standards/docs/resources.md#temporary-resources)).
Old Pages deployments are deleted by our own
[job engine](../../operate/job_engine/README.md).

It also deletes approved `[[retired]]` entries in
[standards/resources.toml](../../standards/resources.toml) past their
`delete_after` (Pages projects, Containers applications and Workers),
planned by `chores retire-approved` ("Safe deletion order" in resources.md),
and only from the default branch. A Worker goes last: first the Containers
applications bound to its Durable Object namespaces (each must be retired
and deleted in the same run), then its custom domains (each must be a due
`[[retired]]` entry of its own), then the Worker with `force=true`, which
deletes its Durable Object namespaces too.

Branches with no PR are only counted: the sweep lists them and the weekly
digest asks Jim. The rules are `chores retire-temporary`
(`chores/src/retire.rs`); the workflow lists what is live with `gh api` and
the Cloudflare API, and deletes what the plan names. A scheduled run deletes;
a manual run (Actions tab) is a dry run unless `dry_run` is set to `false`.
Without the Cloudflare secrets it warns and checks branches only. It uses the
existing `CLOUDFLARE_API_TOKEN` (Pages, Containers and Workers Scripts edit, which deploys already need) and
costs a few Actions minutes a week.

### Permissions

- `contents: read` - Check out `chores`
- `pull-requests: read` - List PRs to match branches
- `contents: write` (branches job only) - Passed to `all-delete-branches.yml`

Tests: `jimhillr/workflow_tests/tests/retire_resources_workflow_tests.rs`
and the unit tests in `chores/src/retire.rs` and `chores/src/retire_approved.rs`.

## all-prune-actions-storage.yml

Runs daily at 06:30 UTC and keeps Actions
storage inside its budgets (`github_cache_bytes`, `github_artifact_bytes`).
On each ref it keeps only the newest `v0-rust-` cache of a family (the key
without its environment and lockfile hashes) and the newest `release-` cache
of a project, deletes any cache not
restored for 3 days, and deletes `smoke-*` artifacts older than 1 day.
Then, while the caches left are over 80% of their budget, it deletes the one
restored longest ago. It fails, which turns pane's Actions storage light red,
when caches or artifacts are still over budget after that.
Without it main's superseded caches filled the 10 GB pool, GitHub evicted
current caches, and builds ran cold. A manual run is a dry run unless
`dry_run` is false; the summary lists what was (or would be) deleted and the
ten biggest groups of caches and artifacts left.

### Permissions

- `actions: write` - To list and delete caches and artifacts

Tests: `jimhillr/workflow_tests/tests/prune_actions_storage_workflow_tests.rs`.

## pull-request-agent-skills.yml

Validates the agent skills in `.agents/skills/` against the
[Agent Skills specification](https://agentskills.io/specification) on pull
requests that touch `.agents/`, `.claude/`, `AGENTS.md` or `CLAUDE.md`. It uses
the pinned `skills-ref` reference validator and also checks that
`.claude/skills` is still a symlink to `../.agents/skills`. Can also be run
manually via `workflow_dispatch`.

Tests: `jimhillr/workflow_tests/tests/agent_skills_workflow_tests.rs`.
