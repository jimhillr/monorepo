# Building with mise

Every project is built, tested and deployed with [mise](https://mise.jdx.dev).
It replaced Cast in November 2026. Shared task files live in
[`standards/tasks/`](../tasks/README.md), and the repo checks live in
`standards/scripts/`.

## Rules

- **No root Rust workspace.** Every project directory stands on its own. A
  project may be a Cargo workspace itself (cahokia, cookbook, pane, luggage),
  but the repo root never is.
- **Same commands everywhere.** Every project's `mise.toml` includes exactly
  one `standards/tasks/<type>.toml`, so `mise run ci`, `fix`, `build`, `test`,
  `dev`, `release`, `deploy` and `evals` work in any project. `mise run //:audit`
  enforces this on every pull request.
- **Tools come from mise.** A project lists its own tools in `[tools]`. System
  packages that CI needs go in a `ci:deps` task override in the project's
  `mise.toml`.
- **No build artifacts in git.** Web apps deploy straight from CI. A binary
  that needs publishing goes to a GitHub Release.
  One exception: `infra/out/`, the Terraform JSON the `infra` crate
  synthesizes, is committed, because it is the reviewed file OpenTofu applies
  (decision 0007, item 3). `infra`'s CI fails when it differs from a fresh
  synth. Its generated bindings in `infra/src/tfschema/` are source, not
  build output.
- **Shared code between projects** uses relative path dependencies for now
  (`auth_sdk` in cahokia and cookbook).
- **Standards are checked on pull requests**, not by a nightly job that opens
  PRs.
- **Checks run before code leaves the machine.** lefthook git hooks
  (`mise run //:hooks`) run `//:audit` and `mise run ci` in every affected
  project on each commit and push, so PR CI is a double check. See
  [git-hooks.md](git-hooks.md).

## CI/CD

All three workflows call `.github/workflows/mise-projects.yml`, which runs
`mise run //:audit`, lists projects, and runs `mise run ci` in each one as its
own job, then `mise run evals`, which turns the test reports `ci` saved into
eval results in the job summary and a 14-day `evals-results-<project>`
artifact ([evals.md](evals.md#in-ci)).

| Workflow | Projects | Runs |
| --- | --- | --- |
| `pull-request-ci.yml` | changed since the PR base | `ci` |
| `push-main.yml` | changed by the push; after one gate landing, only those with `DEPLOY_URL` or `DEPLOY_PRIVATE` | `ci`, then `deploy`; after one gate landing, `deploy` alone where the PR's `ci` covers it |
| `nightly-ci.yml` | all | `ci` |
| `weekly-cd.yml` | those with `DEPLOY_URL` or `DEPLOY_PRIVATE` | `ci`, then `deploy` |

`standards/scripts/affected.sh` decides what a change touches: the deepest
project holding a changed file; every project including a changed
`standards/tasks/` file; every project with a Cargo path dependency on the
changed directory (including the path dependencies of a Cargo workspace the
project sits in); and every project whose `mise.toml` has an
`# affected-by: <dir>` line naming a changed directory or an affected project.
The cloudflare projects use `# affected-by: ../web`, so a change to a web app
redeploys it. An `affected-by` entry may also be a file or a glob (`*`
matches `/` too): `jimhillr/www` lists `../../*/docs/public.toml`, so a
product's card runs the site's CI.

### Docs don't build

A pull request or landing of documents only starts no workflow at all (Jim,
2026-12-30, [forge decision 0024](../../forge/docs/decisions/0024-no-ci-for-docs-only-changes.md)).
The list is `paths:` in `pull-request-ci.yml` and `push-main.yml`, the same as
`CI_PATHS` in [ci_paths.rs](../../forge/ci/gate/src/ci_paths.rs), and a
document that a build or test reads is on it. When you add such a reader, add
its document in all three places; `jimhillr/workflow_tests` fails until you
do. The rest of this section is about documents in a change that has code too.

Jim, 2026-12-08: "we should not do code builds if only docs change, with the
exception of any .md files that are used in buildable artifacts like user
docs or docs that become generated static web content." A docs file is one
under a project's `docs/` or `issues/`, or a Markdown file at the top of a
project (`README.md`, `CONTRIBUTING.md`), except its
requirements (`docs/requirements.md` or `docs/requirements/`),
which the project's evals check. Changing one runs no project's
`ci` or `deploy` by itself; it runs only the projects that use it:

- **Derived, for files compiled in.** Code that names the file in an
  `include_str!`, `include_bytes!` or `cargo:rerun-if-changed` line is
  affected, in any project (`bear_down/web` compiles in
  `bear_down/docs/team-cries.md`). A literal path that resolves to another
  file doesn't count; one that can't be resolved (`concat!`, `env!`) does.
- **Declared, for files read at run or test time.** A project whose tests
  or build read a docs file names it on an `# affected-by:` line, its own
  files included: `design_system` lists `docs/contrast.md`, which its `ci`
  checks is current.
  A site that renders user docs at build time lists them the same way.

An `affected-by` entry that is a whole project (`../web`) doesn't count that
project's docs files, only its code. The nightly CI run checks every project,
so a reader nobody declared fails within a day; declare it then. Front matter
on each Markdown file was the other option and was not chosen: most build
inputs aren't Markdown (`public.toml`, `favicon.svg`), and the reader, not
the doc, knows it reads the file.

The audit's per-project checks still count docs changes (`affected.sh
--with-docs`, `AFFECTED_WITH_DOCS=1`), since they read `docs/cost.toml` and
`docs/threat.toml`. Nightly downloads builds a game's macOS and Android apps
on a pull request only when `affected.sh` lists the game.

A change to the root `mise.toml`, `standards/scripts/` or the mise CI
workflows doesn't check every project: pull requests, pushes to `main`
(Jim, 2026-12-06: "we should only be rerunning ci for projects with
diffs") and the git hooks pass `--changed-only`, so such a change checks only
`standards`, `jimhillr` (whose workflow tests read those files) and, for a
script, the projects whose `mise.toml` or included task file names it
(Jim, 2026-11-26: CI runs only for the projects a change touches). The
nightly CI run still checks every project.

### Deploys

A project that deploys sets its production URL as `DEPLOY_URL` in the
`[env]` table of its `mise.toml`. In `push-main.yml`, the job of each such
project runs in the `production` GitHub environment with that URL (every
deploy job runs there, since it holds the deploy token and only main may
use it), so every
deploy shows on its commit and in the repo's Deployments list, and the job
summary lists the production URL, the URL of that exact deployment and the
commit. Smoke tests and PR comments read the same `DEPLOY_URL`.

A Worker with no public address, such as the
[event hub](../../operate/events/README.md), has no `DEPLOY_URL`. It sets
`DEPLOY_PRIVATE = "1"` in the same table instead. Without one of the two, a
project's changes don't deploy after a normal landing.

Every deploy also puts `/version.json` (project, commit, deploy time, CI
run) on the live app, and the job then checks that the live file names the
deployed commit ([deploy/AGENTS.md](../../deploy/AGENTS.md)).

A deploy builds nothing (SEC-008 in [security.md](security.md#checks)).
The job runs `mise run release` first, in a step with no secrets, and
`mise run deploy` only uploads what it built (`wrangler pages deploy`, or
`wrangler deploy` from a copy of wrangler.toml without `[build]`, which
wrangler otherwise always runs) and runs binaries it built, so no
dependency's build script or proc macro runs while the Cloudflare token
is set. A Pages site whose data needs the token (Bear Down's D1 reads)
writes it in a `deploy:data` task with those binaries.

#### Bundles

A project whose deploy uploads only files its release built can name them,
with its `wrangler.toml`, in `DEPLOY_BUNDLE` in the same table (paths apart by
spaces, inside the project):

```toml
DEPLOY_BUNDLE = "wrangler.toml build"
```

Then the `bundle` job of `mise-projects.yml` runs `mise run release`, with no
secret, no environment and no identity token. The job that deploys unpacks
what it built, after checking the hash, instead of building it beside the
deploy token. On a landing, Push Main's `hand-over` job also gives the bundle
to the [deploy service](../../deploy/service/README.md), whose limit is 95 MB.
Today only `operate/events` does this
([the rest](../../forge/issues/deploys-5-every-other-deploy.md)).

#### Addresses and order

A Cloudflare Pages project is named `jimhillr-<project>`, so its
`DEPLOY_URL` is `https://jimhillr-<project>.pages.dev` (see "Cloudflare
Pages projects" in [naming.md](naming.md)). If Cloudflare still gives
a project a suffixed subdomain, because another account has the name, take
`DEPLOY_URL` from the "Deployment complete" line in the deploy job's log.

A deploy runs only after `mise run ci` passed, one job at a time for each
project, and never over a newer commit that is already live.
`standards/scripts/deploy-check.sh` asks right after the checkout, before
anything is built, and compares with the live `/version.json`. When a newer
commit on main changes the project too, the run steps aside for it (and
says so in the job summary), but only while the live version was deployed
less than 30 minutes ago. After that the run deploys, so steady landings
never keep a project from deploying
([retro](../../deploy/docs/retros/2026-12-23-deploys-that-never-had-a-turn.md)).
A run that steps aside skips `ci` as well. "Changes" is decided by
`affected.sh`, so path dependencies and `# affected-by:` count. Weekly CD
deploys every project this way, so each site is rebuilt and republished
from main at least once a week.

> **Superseded** by [decision 0040](decisions/0040-ci-speed-and-full-suite.md)
> (Jim, 2026-12-08): every landing on main runs the full suite, and a
> deploy goes out only from a SHA whose full suite passed (CI-203 and
> CI-301 in [ci.md](ci.md)). The deploy-only path below stays until
> [its issue](../../forge/issues/ci-main-full-suite-before-deploy.md)
> lands, then this section goes.

`mise run ci` passes either in the same job or in the landed PR's checks
with the same inputs (Jim, 2026-12-06, decision card in the CI minutes
thread). The gate lands only PRs whose checks are green, so a push to main
that is one gate landing is *deploy-only*: the `decide` job in
`push-main.yml` runs `chores main-deploy`, and then only the projects with
`DEPLOY_URL` run, with no audit, and each skips `ci` (and its ci-stage
evals, whose results are [stored from the PR's run](evals.md#in-ci)) when

- the push is one commit on the previous tip whose `Merge-request:` trailer
  names one GitHub PR of this repository;
- that PR's approved head, which the gate names in the `Gate-run:` trailer,
  passed `ci / plan` in Pull Request CI; and
- `ci / ci (<project>)` passed on that head, or on an earlier push it reused
  (next section), on the inputs that landed.

Everything else keeps the old path: a batch landing, a direct push, a hand
run, a project the PR didn't check or main changed since, and a site built
from the whole repo (always listed by `--deploy`) run `ci` before they
deploy. If the `decide` job fails, the push runs the full `ci`. The `cd`
evals still run after each deploy, and Nightly CI still checks every
project.

From 2026-12-23 to this fix every landing ran the full `ci`: the gate moves
the PR's branch onto the landing commit before main
([forge decision 0018](../../forge/docs/decisions/0018-gate-landed-changes-show-merged.md)),
and `main-deploy` read the checks of the PR's head, which by then had none.

### Reusing a pull request's own passes

On a new push to a pull request, the `plan` job of `mise-projects.yml` runs
`chores ci-reuse`, and an affected project skips its job when it already
passed on an earlier push with the same inputs. `chores main-deploy` accepts
the same passes after the landing, by the same code
(`chores/src/ci_passes.rs`). A pass counts when all of these hold:

- the project's job succeeded in a Pull Request CI run on the same branch of
  this repository, found by its run, so another workflow's check of the same
  name never counts;
- nothing the project depends on differs between what that run tested and
  what is tested now, main's moves included (`affected.sh`, plus the cases
  in `chores/src/ci_inputs.rs`: a workspace's lockfile, a script another
  script runs, a file moved out of the project);
- no newer run of the project on the same inputs failed; and
- the run started at most 24 hours before the one it stands in for, because
  Rust `stable` and the runner image change without a commit. After a
  landing, that is the approved head's own run.

Every project runs again when the workflows that define CI, a script they
name, the evals CLI, the shared settings of the root `mise.toml` or an
unknown file outside every project changed since the pass. A pull request
that itself edits CI's definition reuses nothing. When GitHub can't be read,
or a commit is gone, the check runs.

`CI result` fails when an affected project neither ran nor was reused. The
`plan` job's summary lists each reused project with a link to its run. The
audit, the secret scan and the PR summaries run on every push, and Nightly
CI reuses nothing. On a pull request the audit runs our CLIs as `main` built
them and compiles only one the change edits ([forge decision
0006](../../forge/docs/decisions/0006-prebuilt-ci-tools.md)).

A site built from the whole repo, such as pane (its snapshot reads every
project), has a `# deploy-on-every-push` line in its `mise.toml`. Push runs
then always list it (`affected.sh --deploy`, set by `AFFECTED_DEPLOY` in
`mise-projects.yml`), and for `deploy-check.sh` every newer commit
changes it, since each one changes what it shows. Pull requests still check it
only when they touch it.

To roll back, or to redeploy one project, run **Push Main CI/CD** by hand
(Actions tab, or `workflow_dispatch` through the API) with `project` set to
the project directory, for example `cookbook/cloudflare`, and `ref` set to
the commit SHA or tag to deploy. The run checks out that ref, runs
`mise run ci` and then `mise run deploy` for that project only, without the
latest-version check. The ref must be on main: the run's `guard` job
(`chores deploy-ref`) refuses any other commit unless it is an approved
break-glass ([deploy a commit that is not on main](../../reliability/docs/runbooks/break-glass-deploy-unlanded-commit.md)),
and refuses a run started from any branch but main. A ref from
before `DEPLOY_URL` existed still deploys, but without the environment link.

### Game builds

Bevy games (`standards/tasks/bevy-game.toml`) have three extra tasks that
build the game for players, through `standards/scripts/bevy-release.sh`:
`release:web` (WebAssembly in `dist/web`), `release:macos` (a universal
`.app`, zipped, macOS only) and `release:android` (an APK, with cargo-apk).

- **Web.** A game with a `wrangler.toml` deploys its web build to Cloudflare
  Pages like any other site: it sets `DEPLOY_URL`, its `mise run release` builds
  `dist/web`, and `mise run deploy` uploads it with `wrangler pages deploy`
  (deploy builds nothing, SEC-008), so `push-main.yml` and
  Weekly CD publish it. A game without one deploys nothing.
- **macOS and Android.** A game with `RELEASE_TAG` in its `[env]` gets
  both built every week by `nightly-downloads.yml` (after `mise run ci`
  passes) and published to the R2 bucket `jimhillr-artifacts`, served
  read-only at `artifacts.jimhillr.com` (standards decision 0047), with a
  `<RELEASE_TAG>/manifest.json` naming the commit and date of each file. Each
  platform publishes without waiting for the other, and a run that lacks
  one is red. The links
  never change and need no forge:
  `https://artifacts.jimhillr.com/<RELEASE_TAG>/<package>-macos.zip`
  and `.../<package>-android.apk`. The same files are mirrored, best
  effort, to the GitHub prerelease `<RELEASE_TAG>`.
- **Finding them.** `mise run //:downloads` (`standards/scripts/downloads.sh
  list`) prints every game with downloads as JSON: project, release tag and
  web URL. Tools such as pane's Deliverables page read that list, or the
  `RELEASE_TAG` and `DEPLOY_URL` lines in each `mise.toml`, instead of
  hard-coding links.
- **Signing.** The macOS app has only an ad-hoc signature, because Developer
  ID signing and notarization need a paid Apple account. The APK is signed
  with the `ANDROID_KEYSTORE_BASE64` and `ANDROID_KEYSTORE_PASSWORD` secrets
  when they exist, otherwise with a throwaway debug key.
  `release:android` always uses the debug key; the workflow then runs
  `bevy-release.sh sign-android` in a step of its own, so no build code runs
  while the release key is set (SEC-009).

## Decisions

| Date | Decision |
| --- | --- |
| 2026-11-26 | Replace Cast with mise for tool installs and task running; rebuild CI/CD around it. |
| 2026-11-26 | Stop committing build artifacts. |
| 2026-11-26 | Keep `auth_sdk` as a path dependency rather than a tagged git dependency. |
| 2026-11-26 | Keep per-project Cargo workspaces; no root workspace. |
| 2026-11-26 | Replace the nightly standards audit (ISSUES.md PRs) with the `//:audit` PR check. |
| 2026-11-26 | Run the CI checks locally in lefthook pre-commit and pre-push hooks, installed through mise ([git-hooks.md](git-hooks.md)). |
| 2026-11-26 | Deploy from the `push-main.yml` run with the `CLOUDFLARE_API_TOKEN` and `CLOUDFLARE_ACCOUNT_ID` secrets, rather than from committed artifacts. |
| 2026-11-26 | Run CI and CD for every project every night, and deploy only the latest version of main that passed CI ([decision 0001](decisions/0001-deploy-feedback-loop.md)). |
| 2026-11-26 | Publish game builds for playtesting: the web build to Cloudflare Pages, and macOS and Android builds to a nightly GitHub prerelease per game (`RELEASE_TAG`). |
| 2026-11-26 | Record each deploying project's production URL as `DEPLOY_URL` in its `mise.toml`, deploy in a `production` GitHub environment, and roll back by redeploying one project at a ref ([decision 0001](decisions/0001-deploy-feedback-loop.md)). |
| 2026-11-26 | Pull request CI checks only the projects a change touches; shared scripts and root config no longer run every project (`affected.sh --changed-only`). |
| 2026-12-06 | After one gate landing, main deploys what the PR checked instead of re-running `ci` (`chores main-deploy`); batch landings and the nightly run keep the full `ci`. |
| 2026-12-08 | A docs-only change builds nothing; docs read by a build are derived from `include_str!` or declared on `# affected-by:` lines ("Docs don't build"). |
| 2026-12-24 | A new push to a pull request skips the projects that passed on an earlier push with the same inputs (`chores ci-reuse`), and main accepts those passes on the same terms. |
| 2026-12-30 | A change of documents only starts no run on a pull request or on main ([forge decision 0024](../../forge/docs/decisions/0024-no-ci-for-docs-only-changes.md)). |
