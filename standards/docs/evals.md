# Requirements and evals

How a project writes down its product requirements and the evals that check
them. The why and the full design are in the
[eval engine plan](../../evals/docs/plans/2026-11-eval-engine.md) and
[decision 0003](./decisions/0003-eval-engine.md). This page is the
convention: the two file formats every project uses and the rules
`evals check` enforces.

Each project that ships something has both of these:

| File | Holds | Who decides |
| --- | --- | --- |
| `<project>/docs/requirements/<ID>.md` (or [`docs/requirements.md`](#the-old-layout) until it is split) | What the project promises its users, one requirement per file | Jim. A PR that adds or changes a requirement is labelled `needs-human` and waits for his approval. |
| `<project>/evals.toml` | How each requirement is checked, at which stages | Anyone. Agents add and fix evals freely. |

Both live in the project's top-level directory (the one with its
`mise.toml`), so Cookbook's requirements cover `cookbook/web` and
`cookbook/cloudflare` too.

## Continuous improvement

Evals are an ongoing process, not a project with an end (Jim,
2026-11-27): "The evals should always be green and a system of feedback to
our todo process should be the way in which individual projects improve
their eval coverage."

- **Green is the normal state.** A requirement that is not met or at risk
  is a bug in the product or in its evals, and gets a `FIX` (product) or
  `TODO` (eval) issue file in its project's `issues/`. A `must` that stays
  unknown (no production result) gets a `TODO` to add a production eval.
- **The loop files the work.** Eval triage reads `verdicts.json` and files
  those issues; agents work them like any other issue. Nothing is left for
  someone to notice.
- **Coverage grows through issues.** Every project that ships something has
  requirements and evals. Each project's eval coverage (how many of its
  requirements are green on production evidence) is measured and shown as
  a badge ([eval coverage](#eval-coverage)), and a gap becomes an issue,
  the same way code coverage works
  ([testing.md](testing.md#code-coverage)).
- **Work includes its evals.** A change that adds or alters what a project
  promises adds or updates the eval that checks it in the same PR.
- **Production evals check content.** An `http` eval of a page or data file
  checks what the response says (`body_contains`), not only that it
  answered: a single-page app answers every path.

The phases in the [plan](../../evals/docs/plans/2026-11-eval-engine.md) are the order the
engine's *capabilities* arrive (metrics, chaos, ratings, in-app feedback,
judge); the improvement loop above runs all the time, from today.

## Requirements

### Format

Each requirement is one file, `<project>/docs/requirements/<ID>.md`, so
two PRs that add or change different requirements never touch the same file
([decision 0054](decisions/0054-one-file-per-requirement.md)):

```markdown
---
priority: must
added: 2026-11-27
---

# COOK-001: A recipe is easy to cook from on a phone

## Why

Jim cooks from his phone, one hand free.

## Accept

- No sideways scrolling at 375 px wide.
- Body text at least 16 px.
- The recipe is readable within 2.5 s on a 4G phone (LCP p75).
```

**Start a new project in the folder.** A change there waits for Jim's
approval, as one to the old file does, and Pane links each requirement to
its file and its history. A project that still has a
`docs/requirements.md` ([the old layout](#the-old-layout)) keeps adding to
that until it is split, because a project can't have both (EVL-011).

Rules:

- **The ID** is the project's prefix (see [Project prefixes](#project-prefixes)),
  a hyphen, and a number of at least three digits: `COOK-001`, `COOK-042`,
  `COOK-1000`. Numbers go up in order of writing; gaps are fine. The file is
  named by it exactly, and its heading, `# <ID>: <title>`, says it again.
- **IDs are never reused or renumbered**, even after a requirement is
  retired, so old results and comments still resolve.
- **The title** is one short sentence in the user's terms: what holds, not
  how it is built.
- **The front matter** is `key: value` lines, quoted when a value holds a
  `:`, `#` or quote, as in issue files:

  | Key | Required | Value |
  | --- | --- | --- |
  | `priority` | yes | `must`, `should` or `could`. Only `must` requirements can turn a project red. |
  | `added` | yes | The day it was first written, `<yyyy-mm-dd>`. |
  | `retired` | no | The day it was dropped, `<yyyy-mm-dd>`. |
  | `retired_why` | with `retired` | Why it was dropped. |

- **The sections**, in this order. No other headings and no code blocks:

  | Section | Required | Holds |
  | --- | --- | --- |
  | `## Why` | yes | Who needs it and why, in one or two sentences. |
  | `## Accept` | yes | What "met" means, in words a person can check, as paragraphs or lists. Evals are written from it. |
  | `## Notes` | no | Anything else, for people. Not read by `evals`. |

- **Retire, don't delete.** A dropped requirement keeps its file and gains
  `retired` and `retired_why`. Evals must not point at it.
- **Notes about the whole project's requirements** go in the folder's
  `README.md`, which holds no requirements and isn't parsed.
- **No index is committed.** `evals list <project>` prints the list.

The commands, run in `evals/` (`cargo run -p evals_cli --`):

| Command | Does |
| --- | --- |
| `requirements new <project> --title "..." --priority must` | Writes the next ID's file, one past the highest here and on `origin/main`. Pass `--why` and `--accept`, or write them in the file: `evals check` fails until both are there. If another PR lands the same ID first, the gate reports a conflict: rename the file and its heading to the next free ID. |
| `list <project>` | Prints the project's requirements. |
| `requirements split <project>` | Moves a project from the old layout, and fails unless every requirement reads back the same. `--check` only prints that comparison, before or after the split, for the PR's description. |

### The old layout

Until a project is split it keeps every requirement in one
`docs/requirements.md`. `evals` reads either layout, and a project with both
fails the check (EVL-011):

```markdown
# Cookbook requirements

## COOK-001: A recipe is easy to cook from on a phone

- Priority: must
- Why: Jim cooks from his phone, one hand free.
- Accept: no sideways scrolling at 375 px wide; body text at least 16 px.

## COOK-003: Recipes can be printed

- Priority: could
- Why: For cooking away from a phone.
- Accept: printing a recipe fits it on one page with no navigation.
- Status: retired (2026-12-01, nobody prints recipes)
```

The fields are list items in that order; a long value wraps onto indented
lines. Notes go above the first requirement, and no other `##` heading is
allowed.

### Who writes them

Requirements are Jim's product intent. An agent may draft them from the
project's README, its latest review deck's Goals slide, its plans and its
issue epics, but opens the PR with the `needs-human` label and never
merges it. A requirement PR changes only the requirements (and the matching
`evals.toml` entries), so Jim can approve it on its own.

## Evals

### Format

`<project>/evals.toml` starts with the project's prefix, then one
`[[eval]]` table per eval:

```toml
prefix = "COOK"

[[eval]]
id = "recipe-mobile-layout"
requirement = "COOK-001"
stages = ["ci", "cd"]
kind = "playwright"
grep = "@req:COOK-001"

[[eval]]
id = "recipe-lcp"
requirement = "COOK-001"
stages = ["observe"]
kind = "metric"
source = "web-analytics"
metric = "lcp_p75_ms"
max = 2500
window = "7d"
```

Fields every eval has:

| Field | Value |
| --- | --- |
| `id` | Unique within the project, kebab-case, stable. Results are keyed by it, so rename only with a reason. |
| `requirement` | An active requirement ID from the same project. |
| `stages` | One or more of `ci`, `cd`, `chaos`, `observe`, `judge`. |
| `kind` | One of the kinds below. |
| `description` | Optional. One line on what the eval checks, when the `id` doesn't say it. |

### Kinds

Each kind adds its own fields. The engine doesn't run `cargo`, `playwright`,
`trycmd` or `script` tests itself: it reads the reports the project's own
`ci`, `smoke` or `deploy` task already wrote, so tests run once.

| Kind | Checks | Extra fields | How tests are tagged |
| --- | --- | --- | --- |
| `cargo` | `cargo test` results | `filter` (optional, defaults to the requirement ID in snake case, `cook_001`) | Test function name starts with the snake-case ID: `fn cook_001_body_text_is_16px()` |
| `playwright` | Playwright JSON reporter results | `grep` (optional, defaults to `@req:<ID>`) | `@req:COOK-001` in the test title, alongside tags such as `@smoke` |
| `trycmd` | CLI transcript tests, from the `Testing <case> ... ok` lines trycmd prints inside the saved `cargo test` output | `glob` (optional, defaults to `tests/cmd/<ID>-*.toml`; `*` matches within one path segment) | Case file named `tests/cmd/COOK-001-<what>.toml` |
| `script` | A Bevy scripted run | `script`, `check` | A named check in the script file |
| `http` | One request | `url` (or `path`, joined to `DEPLOY_URL`), `method` (default `GET`; a `HEAD` reply's body is never read, so pair it with `status` or `header`, not `body_contains`), `status` (default 200), optional `header` (`"name: value"`: the value contains it, ignoring case), `body_contains`, `asset_contains` (see [Checking a live page](#checking-a-live-page)) `max_ms` (the slowest acceptable response, body included), and `fresh_key` with `max_age_hours` (every value of that key in a JSON body, at any depth, is an RFC 3339 time no older than that, such as a nightly release's `updated_at`), and `deploy` (with `path`: the sub-project whose deploy it checks, such as `blue_eel_manage_worker`, when a project deploys more than one site; only that one's cd job runs it) | Declared inline |
| `load` | A Worker's latency and errors under load, on the runner ([performance rules](../../performance/docs/rules.md) PERF-102 to PERF-104) | `path`, `method` (default `GET`), `header` (`"name: value"`), `basic_auth` (`"user:password"`; `${NAME}` in either is that environment variable, such as the perf task's `${PERF_PASSWORD}`; `${PERF_URL}` is the local Worker), `body` (the same `${NAME}`s work; set its type with `header`), `before` (one request made first, `{ path, method, header, body, take }`: the text field `take` of its JSON answer becomes `${BEFORE}`, such as a short-lived pass), `synthetic` (`false` leaves out the header that marks our own checks, to load a write synthetic traffic never makes), `rate` (requests a second at each step, default `[1, 20, 50]`), `duration` (each step, default `"30s"`, at most `"120s"`), `p95_ms` and `p99_ms` (required, at every step), `status` (default 200, or a list such as `[200, 429]`), `max_error_rate` (0 to 1, default 0; another status or no response is an error), `worker` (the sub-project that serves it, such as `live`; unset, the project), `warn_until` (`"2026-12-30"`: a miss only warns through that day, PERF-603) | Declared inline, `stages = ["ci"]` only. Only `mise run perf` runs them (`evals.sh perf`): it starts the Worker with `wrangler dev --local` on 127.0.0.1 with a local D1 seeded from `perf/seed.sql` and the project's `PERF_VARS`, runs `evals run --load-url` with a pinned oha (`"github:hatoo/oha"` in the project's mise tools), and stops it. `evals run` refuses any URL that isn't loopback, so nothing Cloudflare runs is ever loaded (PERF-201). PR CI runs it for each Worker a PR changes and the weekly Nightly CI for every Worker; a broken budget fails the job. A warning is stored as `skip` with a note starting `warning:` |
| `metric` | A query against observability data | `source` (`web-analytics`, `analytics-engine`, `posthog`, `github`), `metric`, `min` and/or `max`, `window` (`1h`, `7d`, ...) | Declared inline |
| `fault` | A Playwright test run with a fault injected | `fault` (a name from the plan's fault catalogue), `grep` | `@req:<ID>` in the test title |
| `judge` | An agent grades the live product | `rubric`: what passes and what fails, in plain words | Declared inline |
| `human-check` | Jim checks a setting made by hand | `setting`: an `id` in `standards/settings.toml` (see [Human checks](#human-checks)) | Declared inline, `stages = ["human"]` |
| `used-by` | A library's promise, by a live product built with it (see [Projects with no deploy](#projects-with-no-deploy)) | `project` and `eval`: the product, and the `id` of its eval | Declared inline, with production stages the named eval runs in; nothing runs for it |
| `rule` | A rule about the repo itself, on `main` as it is (see [Rule evals](#rule-evals)) | `rule`: a name on the list in code | Declared inline, `stages = ["observe"]` only |
| `cost` | The project's cost analysis holds (see [Cost evals](#cost-evals)) | None | Declared inline, stages `ci` and/or `observe` only |

A `human` eval (Jim's rating in pane) exists implicitly for every
requirement and is never listed. Only `human-check` evals list the `human`
stage.

### Stages

| Stage | Runs | Against |
| --- | --- | --- |
| `ci` | Every PR, push to `main` and nightly CI | The build in the runner |
| `cd` | Right after each production deploy | The deployed site or released binary |
| `chaos` | Nightly, after that night's `cd` evals passed | Production, with a fault injected |
| `observe` | Daily, on our [job runner](../../operate/job_runner/README.md) | Every live site and public Worker, through its `http` evals and Rust live tests, those in `cd` too, and `main` itself, through its `rule` evals; later, observability data over the eval's `window` |
| `judge` | Weekly | Production and the latest UAT report |
| `human` | When Jim rates in pane, or answers a due human check | His own use, or the dashboard itself |

`cd`, `chaos` and `observe` are the **production stages**. Every `must`
requirement needs at least one eval in a production stage.

**The daily check needs no `observe` in the file.** It runs every `http`
eval in `cd` or `observe`, and the Rust live tests of a project that sets
`LIVE_TESTS_DIR` (below), so a site that hasn't deployed for two days
stays green while it works. Its result counts beside the eval's `cd` runs
but is stored as `observe`: only a new `cd` run ends Jim's "not met"
rating. An eval with a `path` reads the address from `DEPLOY_URL` in its
project's `mise.toml`; give it `deploy` when the project has several. Run
it by hand with `evals observe` ([evals/README.md](../../evals/README.md)).

The results stay in our own storage, so only pane counts them, on its
project pages, from the results the job runner works out again every 6
hours. The README badges, `verdicts.json` and triage read
the `evals-results` branch and don't
([to-do](../../operate/issues/jobs-evals-triage.md)), so a badge can show
less than pane. Pane's **Live checks** light turns red, No report, when the
daily check has had no good run for 2 days, and its results then stop
counting.

### Projects with no deploy

Production is the copy people or our systems really use, so a project needs
no website to have one
([evals decision 0001](../../evals/docs/decisions/0001-what-counts-as-production.md)).
A check counts when it looks at that copy, doing real work, and could fail:

| Kind of project | Production | How it is checked |
| --- | --- | --- |
| Command | The released binary, or the install its user guide gives | Daily, on real input ([to-do](../../evals/issues/trycmd-cd-and-script-kind.md)) |
| Private Worker | The deployed Worker's real work, not its health page | Daily, from its own report ([to-do](../../evals/issues/private-worker-report-evals.md)) |
| Library | A live product built with it | `used-by`: that product's own live check |
| Rules and tooling | `main` as it is, or the live systems the rules are about | `rule`: daily, on the real thing |

A `ci` pass is never production evidence, whatever the project. One that
nothing uses yet has nothing to prove: it stays at 0% until it ships. Never
write a requirement about a placeholder to raise the figure.

A `used-by` eval names a check that exercises the promise, and says in its
`description` which part it proves:

```toml
[[eval]]
id = "live-form-sends-only-on-send"
requirement = "FDBK-001"
stages = ["cd"]
kind = "used-by"
project = "bear_down"
eval = "every-game-offers-disagree"
description = "On the live site, typing and Cancel send nothing; Send makes one request."
```

The product's stored results count as they are, failures and age included,
so a product that breaks turns the library's requirement red too.

### Rule evals

A `rule` eval proves a promise about the repo itself, by checking `main` as
it is every day on our job runner:

```toml
[[eval]]
id = "every-database-has-a-recovery-tier"
requirement = "RELY-004"
stages = ["observe"]
kind = "rule"
rule = "backup-inventory"
```

| Rule | Holds when |
| --- | --- |
| `backup-inventory` | Every D1 database and KV namespace a `wrangler.toml` names has its own row, with a tier, in the [backup inventory](../../reliability/docs/backups/inventory.md) |
| `landing-record` | Each of the newest 150 commits on `main` names its pull request, who approved it and when, and the roles that counted; is signed; and has an agent as its author when an agent wrote it |

- **The names are a list in code** (`evals/model/src/rule.rs`), never a
  command. To add one, add its name there and a module in
  `evals/cli/src/rules/`, with a test for each way it can fail. A rule that
  reads files the job runner doesn't write out yet adds them to
  `is_rule_file` in `operate/job_runner/container/src/evals.rs`.
- **It needs no credentials.** A rule reads only the checkout and its newest
  commits.
- **Seeing nothing is never a pass.** A rule that finds nothing to check, or
  can't read a file, is an `error`.
- **A change that breaks one fails before it lands** (EVL-010), when the
  rule reads only files. `landing-record` reads commits the gate writes, so
  only the daily run can check it.

### Cost evals

A `cost` eval ties a requirement such as `COOK-010: Cookbook runs at $0 a
month` to the project's `docs/cost.toml` ([cost.md](cost.md)), so a cost
regression shows in the same verdicts as any other broken promise:

```toml
[[eval]]
id = "runs-free"
requirement = "COOK-010"
stages = ["ci", "observe"]
kind = "cost"
```

- **`ci`:** `cost check` writes the result itself (`cost check
  --evals-results <file>`), so the cost rules run once. In CI, `evals.sh
  run` calls it from the top-level project's own job. The eval fails when
  `cost check` finds anything `--strict` would fail on (COST-001 to
  COST-007) in the project's own files; the warning-only codes (COST-008 to
  COST-010) are listed in the note but pass, and account-wide findings
  belong to no one project.
- **`observe`:** the weekly actuals compared with the file's expected
  usage. Not collected yet (cost check phase 4).

## Checks

`evals check` (the `evals` project, `cargo run -p evals_cli -- check` in
`evals/`) checks every top-level project with an `evals.toml` or
requirements. `mise run //:audit` runs it through
`chores evals-check` once any project has one of those files
(so it builds nothing before then), and so do the git hooks and PR CI.
A file that can't be read (EVL-009), a rule that doesn't hold (EVL-010) or
requirements in both layouts (EVL-011) is an error and fails the audit.
Until Phase 4 of the plan the other findings are warnings and never fail it
(`--strict` makes the command itself fail); then EVL-004 becomes an error,
and the rest follow once every shipping project has its files.

| Code | Finding |
| --- | --- |
| EVL-001 | An eval names a requirement that doesn't exist or is retired, or a `human-check` names a setting that isn't in `standards/settings.toml`. |
| EVL-002 | Two requirements or two evals in a project share an ID. |
| EVL-003 | A `cargo`, `playwright` or `trycmd` eval matches no test in the project. |
| EVL-004 | A `must` requirement has no eval in a production stage. |
| EVL-005 | A `playwright.config.ts` (or `.js`) anywhere in the repo doesn't add `jimhillr-evals` to its browsers' user agent. |
| EVL-006 | **Error.** An `http` eval `GET`s a `path`, expects a 2xx and checks nothing the server sent (no `body_contains`, `asset_contains` or `header`). |
| EVL-007 | A `used-by` eval names a project or eval that doesn't exist, one that doesn't run in the stages it lists, another `used-by` eval, or a product whose `Cargo.toml` files don't depend on the library. |
| EVL-008 | A project (a top-level folder with a `mise.toml`) has no active requirement. One is the bare minimum for any project (Jim, 2026-12-26). |
| EVL-009 | **Error.** A file that can't be read: a requirement whose heading isn't `<PREFIX>-<nnn>: <title>` or doesn't match its file name, with a missing or unknown field or section, or an unknown priority; a file in `docs/requirements/` that isn't one; an `evals.toml` with a missing field or an unknown stage or kind; or a bad `standards/settings.toml` entry or answer line. |
| EVL-010 | **Error.** The rule a `rule` eval names doesn't hold on this tree, so its requirement would turn red once the change lands. |
| EVL-011 | **Error.** A project has both `docs/requirements.md` and `docs/requirements/`. Only the folder would be read. |
| EVL-012 | **Error.** An `http` eval with a `path`, in a project with more than one `DEPLOY_URL`, has no `deploy`. It would run against every site, and fail the deploys of the ones it isn't about. |

For EVL-003 a test matches when a Rust `fn` name in the project starts with
the eval's `filter`, a `.ts` or `.js` file contains its `grep`, or a file
path ends with its `glob`. `target/`, `node_modules/` and hidden folders
are not searched.

A prefix that doesn't match the project's, and an answer line naming an
unknown setting, are reported as warnings with no code.

## In CI

Stage `ci` runs in every project job of `mise-projects.yml` (PR CI, pushes
to `main` and nightly CI), through the shared tasks and
`standards/scripts/evals.sh`:

1. The `ci` task saves what the tests print: `cargo test` output to
   `target/evals-reports/cargo-test.log` (`evals.sh report cargo-test ...`;
   it holds the trycmd case lines too),
   and in Dioxus web apps Playwright's JSON report to
   `target/evals-reports/playwright.json` (the `e2e` task adds
   `--reporter=list,json`). `target/` is ignored by git.
2. The `evals` task (`mise run evals`) runs `evals run` for the top-level
   project's `evals.toml` with those reports, appending to
   `$EVALS_RESULTS`. A project with no `evals.toml` collects nothing. A
   sub-project's job (`cookbook/web`), or a top-level project that has
   sub-projects, passes `--partial`, so it reports only the evals its own
   tests cover; each part's job reports its share. A build that fails
   before its tests run fails the `cargo` and `trycmd` evals it hid
   ("build failed: ..."), partial or not.
3. The workflow then writes the job summary table (`evals.sh publish`) and
   uploads the results file as a 7-day `evals-results-<project>` artifact.
4. On pushes to `main` and nightly CI (never a pull request's own run,
   whose code hasn't landed), a last job, `store-evals` (`evals-store.yml`), commits every
   project's results to the `evals-results` branch (`evals.sh store`; see
   [Results and verdicts](#results-and-verdicts)).
5. After one gate landing, `main` doesn't run `ci` again where the pull
   request's run covers it ([mise.md](mise.md#deploys)). `store-evals` then
   commits the results of the runs it trusted, load evals included, so a new
   `ci` eval has a result soon after it lands. `evals landed` picks them
   from the plan `chores main-deploy` made: only the covered project's own
   `ci` results, recorded against the landed commit, with the time and link
   of the run that made them. Where main changed something the project
   depends on after that run, its results are stored too, under the commit
   the run tested; `main` still checks such a project again before a deploy.

The eval step runs even when `ci` failed, so failing evals show, and it
never fails the job itself: failing tests already fail `ci`, and a bug in
the engine must not block a pull request. Run the same steps locally with
`mise run ci && mise run evals && bash ../standards/scripts/evals.sh publish`
from a project directory.

Between `ci` and the eval step, a Worker project with a `perf` task runs
`mise run perf` (PR CI and the weekly Nightly CI, not deploys), which adds
its `load` results to the same file. Unlike the eval step it fails the job
when a load budget broke, once that budget's `warn_until` has passed.

## After deploy

Stage `cd` runs in the same job, right after `mise run deploy` publishes a
project that has a `DEPLOY_URL` (pushes to `main`, Weekly CD and manual
redeploys; never pull requests, and not when `deploy-check.sh` skipped the
deploy). The `cd evals` step first runs `evals.sh smoke` and
any Rust live tests, then `evals.sh run` with `EVALS_STAGE=cd`:

1. When the deploying project sets `SMOKE_DIR` in its `mise.toml` `[env]`
   (cookbook/cloudflare and cahokia/cloudflare set `"../web"`), `evals.sh smoke` runs that Playwright
   project's `@smoke` tests in desktop Chromium against `DEPLOY_URL`. While
   they run, the step asks `/version.json` which version answers: for a
   while some of Cloudflare's servers still serve the old one, and a page
   that mixes two versions doesn't start. If a test failed and the old
   version was seen, only the failed tests run once more, after the new
   version is steady, and that result counts. A warning on the run says so. Its
   `playwright.config.ts` reads `BASE_URL`: when set, it starts no dev
   server and keeps the video, screenshot and trace of each failing test
   (its user agent says `jimhillr-evals`, as in every Playwright run). The JSON report goes to
   `target/evals-reports/cd/playwright.json` in the deploying project, and
   when a test failed they are kept for 1 day as the `smoke-<project>`
   artifact. A failing
   smoke test only warns in this step; the evals below decide the job
   (step 4).
   Tag a test `@smoke` alongside its `@req:<ID>`, and give its `playwright`
   eval the `cd` stage.
   A deploying project whose live tests are Rust sets `LIVE_TESTS_DIR`
   instead (`jimhillr/www_worker` sets `"../www"`): the step runs the
   `#[ignore]`d tests in that project's `tests/live.rs` with `BASE_URL` set,
   and `cargo` evals of stage `cd` read the results from
   `cd/cargo-test.log`. The job runner repeats them every day on `main`'s
   files, which the tests find through `REPO_ROOT`. It has no toolchain, so
   its image carries them built: a new site adds its folder to the `live-tests`
   stage of [its Dockerfile](../../operate/job_runner/container/Dockerfile)
   and to `affected-by` in both `mise.toml` files, and a test there fails
   without them. A test that isn't in the image is an `error`; one that isn't
   done after 3 minutes fails.
2. Each `http` eval of the top-level project makes its request against the
   live site, `path` joined to `DEPLOY_URL`. Redirects are followed unless
   the eval expects a 3xx `status`. A miss is tried again, up to 3 times 5
   seconds apart, since a fresh deploy can take a moment to reach every
   edge. A site that never answers fails; an eval with a `path` and no
   `DEPLOY_URL` is an `error`. Requests send the user agent
   `jimhillr-evals/0.1 (synthetic check)` and the header
   `x-jimhillr-synthetic: 1`, so analytics and the `telemetry` Worker skip
   them. Playwright runs (CI, smoke and UAT) add `jimhillr-evals` to every
   browser's user agent through the `synthetic()` helper in each
   `playwright.config.ts` (EVL-005); a browser can't add the header to a
   beacon, so the user agent is what marks it.
3. Report kinds (`cargo`, `trycmd`, `playwright`) read only
   `target/evals-reports/cd/`, where the smoke run against production
   writes its report, never the `ci` task's reports.
4. A failed eval of a `must` requirement fails the job (`evals run
   --fail-on-must`), so a broken deploy shows red on main. The site is
   already live by then: roll back by running **Push Main CI/CD** by hand
   with the project and a good ref ([mise.md](mise.md)). So does a live
   test that failed with no `cd` eval to record it, and live tests that
   didn't run at all (`EVALS_LIVE`, which the step sets): otherwise nothing but a
   warning in the log would say so (Jim, 2026-12-31). A failed `should` or
   `could` eval is recorded, shows in the verdict and doesn't fail the job.
   An `error`, or a bug in the engine (exit status 2), only warns.
5. The results go in the job summary and a 7-day
   `evals-results-cd-<project>` artifact, and `store-evals` commits them to
   the `evals-results` branch with the `ci` ones (Weekly CD stores only its
   `cd` results, since Nightly CI stores that night's `ci` ones).

Run the same checks by hand from a deploying project's directory:
`mise run smoke`, then
`EVALS_STAGE=cd DEPLOY_URL=https://jimhillr-cookbook.pages.dev bash ../../standards/scripts/evals.sh run`.
Outside CI, `evals.sh smoke` skips with a note when it can't install Playwright's
browser (a cloud sandbox), and cloud sandboxes can't reach `*.pages.dev`.

### Checking a live page

cookbook, cahokia and pane are client-rendered Dioxus apps on Cloudflare
Pages. Their release has no `404.html`, so Pages serves the same
`index.html` shell, with status 200, for every path, `/recipe/1` and
`/no-such-page` alike. An `http` eval that only checks the status of a page
path proves nothing about that page, which is why EVL-006 refuses one.
Check content instead, in one of three ways:

- **A data file the page reads**, with `body_contains`: pane's
  `/data/snapshot.json`, bear_down's `/rooting.json`.
- **The bundle the shell ships**, with `asset_contains`: the eval fetches the
  page, then every same-origin `<script src>`, stylesheet, `preload` and
  `modulepreload` it names, and the absolute `.wasm` paths those scripts
  load (the hashed `web_bg-<hash>.wasm` from `dx bundle`). Each must answer
  200, and one must contain the text. Content compiled into the app (a
  recipe title, a sample person, the Auth0 tenant) is in the wasm as plain
  text, so this catches a deploy whose bundle is missing, stale or broken.
- **A server-rendered page**, with `body_contains` on the page itself.

Neither proves the page renders in a browser: that is the Playwright smoke
run against production (step 1 of "After deploy"), which cookbook and
cahokia have.

## Human checks

Some settings are made by hand in a dashboard and live in no file an eval
can read: Claude connectors and scheduled tasks, repo secrets, Auth0
applications, Cloudflare token scopes, free-plan billing. They break
silently (an expired connector sign-in, a token missing a scope, a dropped
callback URL), so Jim checks each one on a schedule. The design is in the
plan's [Human checks](../../evals/docs/plans/2026-11-eval-engine.md#human-checks-settings-made-by-hand)
section.

### The manifest

`standards/settings.toml` lists every hand-made setting once:

```toml
[[setting]]
id = "cloudflare-api-token-scopes"
vendor = "Cloudflare"
where = "dash.cloudflare.com > My Profile > API Tokens"
expect = "The token in CLOUDFLARE_API_TOKEN has Cloudflare Pages: Edit."
why = "A token missing a scope fails every deploy."
every = "90d"
```

| Field | Value |
| --- | --- |
| `id` | Unique, kebab-case, stable: answers are keyed by it. |
| `vendor` | Who hosts it: `GitHub`, `Claude`, `Cloudflare`, ... |
| `where` | The dashboard page, as a click path or a link. |
| `expect` | What it must be, in words Jim can check in under a minute. |
| `why` | What breaks without it. |
| `every` | How often to check it, in whole days: `30d`, `90d`. |

It never holds a secret's value, only that the secret exists and what it
is for; `evals check` rejects any other field. A human task
(`issues/human/`) that creates a setting adds its entry here in the same PR.

### Answers

Jim's answers are his own judgment, so like pane ratings they live on
`main`: one JSON line per answer in `standards/settings-checks.jsonl`,
appended by `evals human-checks answer` and never edited by hand.

```json
{"setting":"claude-connectors","status":"pass","note":"ok","at":"2026-12-07T15:02:00Z","by":"jim"}
```

### The loop

1. **Due.** `evals human-checks due` (in `evals/`:
   `cargo run -q -p evals_cli -- human-checks due`) lists each setting that
   was never checked, whose last answer is older than its `every`, or whose
   last answer was "not ok":

   ```text
   Check claude-connectors: GitHub and Cloudflare are connected ... (Claude: claude.ai > Settings > Connectors). Reply ok or what is wrong. (Periodic, every 30d. Last checked 2026-11-02.)
   ```

2. **Asked.** Pane's Human issues page lists every setting that is due, with
   what it must be and where to look, and Today says how many there are.
   Pane works out the due day when it is deployed and compares it with
   today. `--write` still makes a human task,
   `issues/human/settings-check-<id>.md`, for up to five due checks
   (`--limit`); pane then shows that task instead.
3. **Answered.** When Jim replies "ok", or says what is wrong, the agent
   that reads it runs `evals human-checks answer <id> --ok` or
   `evals human-checks answer <id> --not-ok "<his words>"`, which appends
   the answer and deletes its task file, if there is one, and opens one PR. A "not ok" also
   files a `kind: fix` issue in the owning project's `issues/`, or a new
   human task when only Jim can fix it, and the check comes up again until
   a newer "ok".

### Linking a requirement

An eval of kind `human-check` ties a requirement to a setting, so the
requirement's verdict can use the answer:

```toml
[[eval]]
id = "auth0-callbacks"
requirement = "CAHO-004"
stages = ["human"]
kind = "human-check"
setting = "auth0-cahokia-app"
```

A `human-check` eval runs in stage `human` only, and only it may list that
stage. A `setting` that isn't in the manifest is EVL-001. A setting no eval
names is fine: most are repo-wide and have no requirement yet.

The verdicts read the answers from `main`, not from the results:

- Jim's latest answer for the setting is "not ok": the requirement is
  **not met** (amber for a `should` or `could`, like any failure), until a
  newer "ok".
- The setting was never checked, or its latest "ok" is at least twice its
  `every` old: the requirement is **at risk**, never met, even before it
  has any production results.

## Results and verdicts

Results are files, never a database: JSONL in the job summary artifact and
on the long-lived `evals-results` branch, which shares no history with
`main`:

```text
results/<project>/<yyyy-mm>.jsonl       one line per result, appended
results/<project>/archive/<yyyy>.jsonl.gz  months older than 12
verdicts.json                           every active requirement's verdict
badge.svg                               the repo's eval coverage badge
badges/<project>.svg                    each project's eval coverage badge
```

`standards/scripts/evals.sh store <results.jsonl...>` (the
`evals-store.yml` job) checks the branch out in a worktree, appends the results
(`evals store`), moves months older than 12 into their year's archive,
rewrites `verdicts.json` and the eval coverage badges from the
requirements, evals and human-check answers on `main`, and pushes one commit, `evals: <stage> <projects> run
<id>`, retrying up to five times when another run pushed first. Its first
run creates the branch.

Each requirement gets one verdict (met, at risk, not met, unknown) computed
by the `evals/model` crate, with thresholds in `evals/verdicts.toml`. The
rules are in the plan's
[Results](../../evals/docs/plans/2026-11-eval-engine.md#results) and
[Verdicts](../../evals/docs/plans/2026-11-eval-engine.md#verdicts) sections, plus the
human-check rules above. `verdicts.json` lists each project's requirements
with their verdict and reasons, how many active `must` requirements it
has, how many have an eval planned for a production stage, and how many
production checked lately: a stored pass or fail no older than `stale_days`
(an eval planned for `cd` that has never run doesn't count), and its [eval
coverage](#eval-coverage); the file's top-level `coverage` is the repo's.

To see the current verdicts, run
`bash standards/scripts/evals.sh verdicts` from the repo (it fetches the
branch), with `--project <p>` for one project or `--json` for the same
shape as `verdicts.json`:

```text
cookbook: 4 met, 1 at risk, 0 not met, 4 unknown (2 of 3 musts evaluated in production, 3 planned; eval coverage 44%, musts 100%)
  COOK-001 met      There is a recipe for every day of the year (must)
  COOK-004 at-risk  The cookbook is easy to use on a phone (should): mobile-layout is failing in ci
homer: no requirements yet (eval coverage 0%, warning)
eval coverage: 22%, musts 100% over 2 projects (1 with requirements); 50% of musts met per project on average, warning below 80% (warning)
```

### The two piles

Pane shows evals as two lights
([evals decision 0002](../../evals/docs/decisions/0002-two-piles-of-evals.md)):

| Light | Counts | Green | Yellow | Red |
| --- | --- | --- | --- | --- |
| **Automated evals** | Every eval with the `ci` stage: what a machine runs before a release | Every one that has run passes | Never | One fails or errors, or a project's files can't be read |
| **Human evals** | Every `human-check` eval: production checks only a person can do | None waits | One was never answered, or is due again | The last answer was "not ok" |

Green doesn't mean everything promised is checked, so the first light's words
also say how many musts have no passing eval, how many evals have no result
yet, and how many musts are proven in production. Both read `piles` in the
results the job runner makes (`evals/model/src/piles.rs`). The daily checks of
live sites are in neither pile: **Live checks** is their light.

### Eval coverage

Eval coverage says how much of what a project promises is green on
production evidence (Jim, 2026-11-27: "Maybe we introduce an eval coverage
metric / badge"). It is the measure the [continuous
improvement](#continuous-improvement) loop grows, the way code coverage is
for tests.

- **A project's coverage** is the share of its active requirements whose
  verdict is met, with its `must` requirements shown separately: `44%,
  musts 100%`. A met verdict already needs a fresh production-stage
  result, so a requirement checked only in `ci`, or with no eval, doesn't
  count ([what production is without a
  deploy](#projects-with-no-deploy)). Every top-level project (a folder
  with a `mise.toml`) is listed, and one with no requirements
  shows `0%, no requirements`.
- **A project is red until at least one of its requirements is met**, of
  any priority (Jim, 2026-12-26: "every project should stay red until at
  least one requirement is shipped. The bare minimum for any project is
  one requirement"). Shipped means met on production evidence, so having
  requirements written down isn't enough. Its badge and its light in pane
  both follow this. After the first one, the warning level below decides.
- **The repo's coverage** is the mean of the projects' coverage, so a
  project with no requirements pulls it down instead of being left out,
  with the musts met over all musts beside it. On-hold projects and
  tooling count too (Jim, 2026-12-26: "All projects, and write
  requirements").
- **A project whose files can't be read** (EVL-009) counts at 0% and red,
  with every requirement unknown and the reason beside it in
  `verdicts.json` (`unreadable`). It is never left out, so a broken file
  can't make the figure look better. Triage files nothing for it, since the
  audit already refuses the file.
- **The warning** goes by the musts: a project with under `coverage_warn`
  percent (80, in `evals/verdicts.toml`) of its musts met, or of every
  requirement when it has no musts, is a warning, and so is the repo when
  the mean of those figures over every project is under it. It is a
  warning, never a failure (unlike code coverage under 85%, COV-001,
  which fails the nightly run).
- **Badges.** `evals store` writes `badge.svg` (the repo) and
  `badges/<project>.svg` on the `evals-results` branch on every store run
  (each push to `main` and nightly). They are green from `coverage_warn`,
  yellow from three quarters of it and red below. The repo badge is in the
  "Repo health" table of the root README
  ([repo-health.md](./repo-health.md)), and each project's README has its
  own under its title:

  ```markdown
  [![Eval coverage](https://raw.githubusercontent.com/jimhillr/monorepo/evals-results/badges/<project>.svg)](https://github.com/jimhillr/monorepo/blob/evals-results/verdicts.json)
  ```

  A new project adds that line to its README when it is created.
- **A gap is an issue.** A project under the warning level gets `TODO`
  issues to write requirements or add production evals, and a requirement
  that isn't met gets a `FIX`, as in [continuous
  improvement](#continuous-improvement).

The `evals-results` branch is never merged into `main` and must never be
deleted, by `all-delete-branches.yml` or by hand.

## Triage

Green is the normal state, so a requirement that isn't green becomes an
issue file, and the normal agent loop works it. A free GitHub workflow
files them, not a Claude session, so a quiet day costs nothing (Jim,
2026-11-27, decision 1 of the
[executive review](../../docs/reviews/2026-11-27-evals/review.md)).

`evals-triage.yml` runs daily at 4:43 AM Pacific, after Nightly CI and
Weekly CD have stored their results, and runs
`bash standards/scripts/evals.sh triage`. That computes every verdict
again from the `evals-results` branch and `main` (`evals triage`) and, in a
worktree of `main`, writes one issue file in `<project>/issues/` for each
requirement that needs work and that no open issue file names (any
`issues/` folder in the project, by its ID):

| Verdict | Issue | File |
| --- | --- | --- |
| Not met, or at risk because it failed in a production stage (or Jim said so) | `fix`, priority | `eval-<id>-failing.md`: the failing evals, their evidence links and the last commit they passed at, for a rollback |
| At risk for any other reason: an eval errors, is flaky, fails in `ci`, or has gone stale | `todo` (priority for a `must`, else backlog) | `eval-<id>-eval-at-risk.md`: fix the eval, not the product |
| Unknown, for a `must` (no production evidence) | `todo`, priority | `eval-<id>-unproven.md`: add or run a production-stage eval |

A `should` or `could` that is only unknown gets nothing, and neither does a
requirement whose only problem is a human check Jim hasn't done: that is
his, on pane's Human issues page. It writes at most 10 files a run
(`--limit`); the next run files the rest.

When it wrote any, it commits them as `github-actions[bot]` and
force-pushes that one commit to the `evals-triage` branch (its only push,
SEC-007), and the next PR triage run opens a draft pull request from it, so
PR CI runs as usual and Jim reviews it like any agent PR. While that pull
request is open, triage files nothing new; once it merges, the issues are
open and the next run skips them. On a day with nothing to file it pushes
nothing, and deletes a leftover `evals-triage` branch. Run it by hand with
the workflow's **dry run** input, or locally with
`bash standards/scripts/evals.sh triage --dry-run`, to see what it would
file.

The `eval-triage` skill is for the judgment calls the
workflow can't make (a disputed eval, rollback advice); it is not a daily
task.

## Fire drill

The **evals fire drill** workflow (`evals-fire-drill.yml`, run by hand with a
project and an `http` eval, default cookbook `recipe-page-live`) proves the
loop still catches a failure. `evals drill --dir <evals-results checkout>`
points the eval at text the live page doesn't have, runs it against the
site, adds the failure (in memory only) to the stored results, and checks
the requirement turns red (amber for a `should`), that triage would file it
(a dry run of `evals triage`), and that after the real eval passes the
verdict is back where it started. It only reads: production gets the GET
requests a `cd` run makes, and nothing is written or pushed. Run it after
changing the verdict rules, `evals store` or triage. The first drill's retro
is [evals/docs/fire-drill-2026-11-27.md](../../evals/docs/fire-drill-2026-11-27.md).

## Project prefixes

Every project's requirement prefix is listed in
[naming.md](./naming.md#requirement-prefixes). Add a project's prefix there
in the same PR as its first requirement.
