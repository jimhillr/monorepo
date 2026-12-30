# 0003. Traffic lights instead of badges, and a read-only API for agents

- Status: Accepted (landed in PR 1946); point 4 amended 2026-12-23 (needs Jim's approval on its PR)
- Decided by: Jim (asked for both, 2026-12-22; this record needs his approval)
- Date: 2026-12-22
- Asked by: Jim
- Builds on: [pane 0001](0001-internal-sign-in.md) (Access in front of
  pane), [pane 0002](0002-scorecards.md) (scorecards, which become the
  lights' second source),
  [forge 0019](../../../forge/docs/decisions/0019-github-inside-its-documented-limits.md)
  (stop at the first rate-limit answer)
- Requirements: [PANE-014](../requirements.md#pane-014-panes-repo-health-shows-a-traffic-light-for-every-readme-check),
  [PANE-015](../requirements.md#pane-015-agents-read-pane-through-a-read-only-api)

## Context

Jim, 2026-12-22, looking at pane's Repo health section (a wall of GitHub
badge images, one per workflow):

> These badges should also exist in the monorepo readme. If not, we
> should ensure they are. Also, we don't really need to use badges, we
> just want a nice dashboard with "traffic-lights" saying if our stuff is
> healthy. I suppose we could also build a read-only API for your to
> interact with for pane. So stuff you need, we build an api for pane.

The README already lists every check: its Repo health tables are written
from `standards/repo-health.toml` by `chores repo-health --write`, and
pane reads the same file, so the two can't drift (HLT-001 fails the audit
when the tables and the file differ). What differs is the look: GitHub's
badge images are small, say "passing" for a run weeks old, show
"no status" for a check that never ran, and are drawn by GitHub, not by
us. Agents can't read pane at all: they read GitHub instead, which is the
dependence AGENTS.md says to shrink ("GitHub is only a forge").

## Decision

1. **Pane shows a traffic light per check, not a badge.** Today's Repo
   health card and the Health page list the same checks, in the same
   domains, as the README. Each check has a dot and a word, so colour is
   never the only cue:

   | Light | Word | When |
   | --- | --- | --- |
   | Green | Healthy | The latest finished run on `main` passed, and recently enough for its schedule |
   | Amber | Look soon | Its latest run ended cancelled or skipped |
   | Red | Failing | The latest finished run failed or timed out |
   | Red | No report | Amended 2026-12-23: its report is late for its schedule (daily: 2 days, weekly: 8, monthly: 32, quarterly: 93; game-day hourly: 8), none has arrived yet, or nothing reports it (a stored result such as eval coverage, until its scorecard lands). The API says `missing_data: true` |
   | Grey | Unknown | Pane couldn't read its own reports, or the page couldn't load the lights |

   A check with several workflows takes its worst light; a domain shows
   its worst check; the top line counts each colour. The Health page adds
   one line on why ("failed 3 hours ago") and a link to the run. Event
   checks (push to `main`) never go amber for being quiet. The rules are
   `pane_model::lights`, unit tested.
2. **The README keeps its tables** of GitHub badges for now, written from
   the same file, so Jim's "they should exist in the README" holds today.
   Pane decision 0002 replaces them with a generated snapshot as each
   check moves to a scorecard; the lights then read the scorecard instead
   of the forge run, with no change to the page.
3. **Pane gets a read-only API at `/api/v1`.** It is for people and agents
   alike: `GET /api/v1` lists the routes, `GET /api/v1/checks` returns
   every light (the same JSON the web app renders), and
   `GET /api/v1/checks/<id>` one. Every `/api/v1` route:
   - answers `GET` and `HEAD` only, and changes nothing;
   - sits behind Cloudflare Access, fail closed, like every pane route
     (pane 0001); nothing is public;
   - is versioned in the path, so a breaking change is `/api/v2`, and an
     agent can rely on a field once it ships.
   Anything else an agent needs from pane later is added here as another
   read-only route, never a write.
4. **Jobs push their results to pane; pane never reads the forge
   (amended 2026-12-23, see [Amendment](#amendment-2026-12-23-jobs-push-their-results)).**
   When a health workflow finishes on `main`, `pane-report.yml` posts
   the run's result to `POST /api/reports` with the job's GitHub Actions
   OIDC token, and pane keeps it in its own D1 database. The lights read
   the latest report per workflow. A report late for its schedule turns
   the light red with `missing_data: true` and the word "No report".

   *Superseded text, kept for the record:* **The Worker reads the forge
   for the lights, read-only and rarely.**
   It mints an installation token of pane's own read-only GitHub App per
   build, scoped to one repository with Actions and metadata read only
   (never stored), asks each workflow for its latest finished run on
   `main` (22 workflows today), and stops at the first 403 or 429
   (forge 0019). A built report is reused for five minutes: first in the
   isolate's memory, then in the Cache API. The Cache API does nothing on
   `*.workers.dev`, so the shared cache only starts working when pane
   moves to `pane.jimhillr.com` (pane issue `workers-dev-off-pane-host`);
   until then a cold isolate rebuilds. If the App or its Actions permission
   is missing, every light is grey and says why; nothing else breaks.
5. **Agents reach the API through secret management, like the runs route
   (PR 1940).** Pane is behind Access with GitHub sign-in for Jim, which a
   cloud session can't pass, and a session must hold no standing
   credential. So secret management gets a relay route,
   `GET /pane/v1/<path>`, authenticated with the session's agent key like
   `GET /runs`. It forwards only `GET` to pane's `/api/v1/<path>` with an
   Access service token that only secret management holds, minted by IaC.
   That Access policy and token are a credential change, so Jim approves
   them (iam 0001, decision 0010). `chores creds pane checks [--red]`
   wraps it for threads and skills. Until that lands, agents read the same
   facts from `chores creds runs` (PR 1940).

## Amendment 2026-12-23: jobs push their results

Every light on the first deploy said Unknown: pane's Worker read GitHub
with `GITHUB_APP_ID` / `GITHUB_APP_KEY`, which were never set, and the
only pane App (`jimhillr-pane-app`) has no Actions permission. Jim asked
(2026-12-23): "Does it make sense to have actions report back to pane
rather than pane pull from actions?", then: "pane should know how often a
report should come and no data is just as bad as bad data. Maybe when
it's red and in the API note that it's red due to missing data as to not
throw a red herring into debugging", and "Let's just use D1, because I
think pane is going to likely need a lot of D1 stuff anyway".

So point 4 changes:

1. **`pane-report.yml` reports each run.** It runs on `workflow_run`
   when any health workflow finishes on `main` (never a pull request's
   run) and posts `{workflow, conclusion, finished_at, run_url}` to
   `POST /api/reports`. After each Infra Apply, each run that deployed
   pane (added 2026-12-24, since pane refuses a light its last deploy
   didn't know), and on a manual run, it also sends the latest finished run of every workflow (a backfill), so
   the lights fill as soon as the route opens and a dropped event is
   repaired. A backfill resends real runs with their real times, so a
   late check stays late. Two checks no workflow of ours runs are worked
   out by the same job (added 2026-12-24) and sent with a `detail`, the
   light's reason in words: Threats: Dependabot is red when the last try at
   any manifest in 8 days failed, since Dependabot's latest run is about one
   manifest of dozens, and Eval coverage has its badge's figure and colours.
   Later on 2026-12-29 the Eval coverage light was replaced by Automated evals
   and Human evals, read from the job runner's results
   ([evals decision 0002](../../../evals/docs/decisions/0002-two-piles-of-evals.md)),
   so this job no longer reports it.
   GitLab CI or our own job engine can post the same body later.
2. **The job proves who it is with its OIDC token, not a secret.** Pane
   checks the token's RS256 signature against GitHub's published keys
   and its claims: issuer GitHub Actions, audience `jimhillr-pane`,
   repository `jimhillr/monorepo`, ref `main`, and `job_workflow_ref`
   `pane-report.yml` on `main`. A branch, a fork or another workflow
   can't report. The body must name a workflow the lights read, a real
   conclusion, a past time and one of our run URLs.
3. **`/api/reports` is the one route outside Access**, with its own
   Access bypass in `infra` (beside `/version.json`), because a CI job
   can't sign in to Access. It is `POST` only and not under `/api/v1`,
   which stays read-only (point 3).
4. **Pane keeps reports in its own D1 database** (`jhr-db-p1-1c5nk0j4`,
   through `product_db`, so its writes stay inside the daily budget):
   `pane_check_reports`, one row per run kept 100 days for history, and
   `pane_check_latest`, the newest report per workflow, which the lights
   read. An older report arriving late never replaces a newer one.
5. **No data is red.** Each check's schedule words set when its next
   report is due (the old amber limits). A report past that, a workflow
   that has never reported, and a check nothing reports are red, with
   `missing_data: true`, a reason such as "no report for 3 days, longer
   than its schedule allows (over 2 days)", and the word "No report"
   instead of "Failing". Event checks (a push to `main`) have no
   deadline, so they go red only before their first report. A failed
   run outranks a missing report within one check, so the more useful
   reason shows.
6. **A check no workflow runs is asked, not reported.** Added with
   [auth_sdk 0008](../../../auth_sdk/docs/decisions/0008-delete-my-account.md)'s
   Account deletions light: its row in `standards/repo-health.toml` has a
   `service` instead of badges, and pane's Worker asks that service over a
   private service binding each time it works out the lights. The account
   service can't push, because a shared service never calls the dev plane
   ([planes](../../../standards/docs/planes.md)). No answer is red, with
   `missing_data: true`. The light's `source` is `service`.
7. **A check done by hand goes yellow, then red, with age.** Jim,
   2026-12-24: "We should add a dashboard light for the Google search
   audit. Goes red if it hasn't been checked in 90 days. Yellow in 60".
   Its row has a `review`: the day it was last done and the two ages. The
   date is a line in the repo, so the PR that records the check's findings
   moves it, and no database or job is needed. Red is `missing_data: true`,
   since overdue isn't a fault found, and the `source` is `review`.
8. **A check one of our own jobs runs is read from the job's report.** Added
   2026-12-24 for Threats: advisories, red as "No report" since its audit
   moved to the job engine, and for Threats: workflows. Its row has a `job`,
   and pane's Worker reads `reports/<job>.json` from operate's private bucket
   over the read-only binding the Money page already uses, so the job tells
   nobody and needs no credential. The report goes late like a workflow's.
   Red means the check didn't happen or didn't finish. Something found is
   yellow while SEC-003 to SEC-005 are warnings. The `source` is `job`.

Options for storage: a SQLite-backed Durable Object inside pane's
Worker (no resource to create) or D1 (Jim chose D1: pane will keep more
data there). Options for the push's proof: an Access service token in a
GitHub secret (a standing credential, Jim-only to mint) or the OIDC token
(chosen: nothing stored). Pulling with a new App permission was the
first fix considered; it kept pane dependent on GitHub's API, against
AGENTS.md's "GitHub is only a forge".

## Options

| Option | Money now | Why not |
| --- | --- | --- |
| **A. Our own lights from forge runs now, scorecards later, read-only `/api/v1` behind Access, agents via secret management (chosen)** | $0 | Reads GitHub's API until each check moves to the job engine |
| B. Keep the badge images, restyled | $0 | Still GitHub's pictures and verdicts, still "passing" for stale runs, nothing for agents |
| C. Lights computed at pane's build into the snapshot | $0, plus a pane deploy per run | Only as fresh as the last deploy, and a forge run per refresh |
| D. A status-page SaaS | $0 to $29 a month | A new vendor, public by default, and Jim said nothing public (pane 0002) |
| E. Public `/api/v1` through an Access bypass | $0 | Ruled out: "Nothing should be public" (Jim, 2026-12-14) |
| F. Agents get their own Access service token in the session | $0 | A standing credential in a session, against the broker's rule; the relay keeps it in one place |

## Cost at scale

Pane is on Workers Paid (10 million requests a month included). Since the
amendment, pane makes no forge calls; reports cost a Worker request and a
few D1 rows each.

| Scale | Money a month | Tightest limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (22 workflows, about 110 reports a day) | $0 | D1: about 550 of 100,000 rows written a day (10,000 is pane's product_db budget), about 10,000 of 5,000,000 read; one of 10 free databases; GitHub: one OIDC token and, per backfill, 22 reads of 1,000 an hour on the job's own token | This PR |
| 5x (about 110 workflows) | $0 | D1: about 1,500 rows written a day | None |
| 100x (about 2,200 workflows) | $0 | D1: about 30,000 rows written a day, past pane's 10,000 budget: keep history for fewer days or only changes of conclusion; the workflow_run list (one file) gets long, so jobs post from a shared step instead | One PR |

## Downsides

- A report depends on GitHub's `workflow_run` event. If GitHub drops
  one, that check can go red as No report until the next run or the next
  Infra Apply's backfill; the reason says it is missing data, not a
  failure.
- `/api/reports` is reachable without Access. It refuses anything
  without a valid GitHub OIDC token from `pane-report.yml` on `main`, and
  can only record a result for a known workflow.
- Two lists in `pane-report.yml` must follow `repo-health.toml`; a pane
  test fails when they don't.
- The due times come from the schedule words in `repo-health.toml`
  ("Daily", "Weekly"); a row with an unusual schedule has no deadline
  until a scorecard gives it a real one.
- Agents can't read the API until the secret management relay and its
  Access service token land, which needs Jim's approval.

## To-dos

- [`api-v1-agent-relay`](../../issues/api-v1-agent-relay.md): secret
  management relay route and `chores creds pane checks` (point 5).
- Existing: [`workers-dev-off-pane-host`](../../issues/workers-dev-off-pane-host.md)
  (makes the shared cache work) and
  [`scorecards-replace-repo-health`](../../issues/scorecards-replace-repo-health.md)
  (stored results get real lights).

## Revisit

- When a check moves to the job engine, the engine posts its report the
  same way (or its light reads the scorecard, `source = "scorecard"`).
- If an agent needs to change something through pane, that is a new
  decision: `/api/v1` stays read-only.
