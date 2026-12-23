# 0003. Traffic lights instead of badges, and a read-only API for agents

- Status: Proposed (needs Jim's approval on the PR)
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
   | Amber | Look soon | It passed but longer ago than its schedule allows (daily: 2 days, weekly: 8, monthly: 32, quarterly: 93; game-day hourly: 8), or it ended cancelled or skipped |
   | Red | Failing | The latest finished run failed or timed out |
   | Grey | Unknown | No run yet, the forge couldn't be read, or a stored result (coverage, eval coverage) whose scorecard hasn't landed |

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
4. **The Worker reads the forge for the lights, read-only and rarely.**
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

Pane is on Workers Paid (10 million requests a month included). The forge
reads use the App's own GitHub limit (5,000 an hour).

| Scale | Money a month | Tightest limit | Claude Code effort |
| --- | --- | --- | --- |
| Now (22 workflows, Jim plus a few agent reads an hour) | $0 | GitHub: at most 24 calls per build, 12 builds an hour per warm isolate, about 290 calls an hour at worst against 5,000; Workers subrequests: 24 of 1,000 a request | This PR, then about 2 PRs (relay route, App permission) |
| 5x (about 110 workflows) | $0 | GitHub: about 1,350 calls an hour at worst on workers.dev; fine once the shared cache works on `pane.jimhillr.com` | None beyond the move |
| 100x (about 2,200 workflows) | $0 | Per-workflow reads pass the 1,000-subrequest and 5,000-an-hour limits | One PR: read `GET /actions/runs?branch=main&status=completed` in pages of 100 instead (pane issue `lights-one-forge-read`), or by then most checks read scorecards, which cost no forge calls |

## Downsides

- The lights still read GitHub until each check is a scorecard, so a
  GitHub outage greys them (they say so, they don't go red).
- On `*.workers.dev` the five-minute reuse is per isolate only, so a busy
  minute can cost a few more forge reads.
- The stale limits come from the schedule words in `repo-health.toml`
  ("Daily", "Weekly"); a row with an unusual schedule falls back to
  "never stale" until a scorecard gives it a real `stale_after`.
- Agents can't read the API until the secret management relay and its
  Access service token land, which needs Jim's approval.

## To-dos

- [`api-v1-agent-relay`](../../issues/api-v1-agent-relay.md): secret
  management relay route and `chores creds pane checks` (point 5).
- [`lights-github-app-actions-read`](../../issues/lights-github-app-actions-read.md):
  make sure pane's read-only GitHub App has Actions: read and pane has
  its secrets, so the lights aren't grey.
- [`lights-one-forge-read`](../../issues/lights-one-forge-read.md): one
  paged runs read instead of one per workflow (the 100x row).
- Existing: [`workers-dev-off-pane-host`](../../issues/workers-dev-off-pane-host.md)
  (makes the shared cache work) and
  [`scorecards-replace-repo-health`](../../issues/scorecards-replace-repo-health.md)
  (stored results get real lights).

## Revisit

- When a check moves to the job engine, its light reads the scorecard
  (`source = "scorecard"`), and its forge read goes away.
- If an agent needs to change something through pane, that is a new
  decision: `/api/v1` stays read-only.
