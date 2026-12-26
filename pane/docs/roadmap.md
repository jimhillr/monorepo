# Pane roadmap

Where pane goes next, toward the vision in [mission.md](mission.md): one
simple dashboard of every action waiting on Jim and one scorecard per
domain, with drill-down into each project (Jim, 2026-11-28: "Now it has so
much information it is becoming hard to consume. We should add a product
roadmap in which the long term vision is to have a simple high level
dashboard of all relevant actions and domain scorecards with the ability to
drill down into projects."). The format follows the product strategy plan
(PR 922). Each line links the issue file that does the work; the review
dashboard plan, [plans/2026-11-review-dashboard.md](plans/2026-11-review-dashboard.md),
holds the architecture.

Pane's pages are each good at one thing. The roadmap doesn't add pages: it
puts a summary on top of them and makes the rest drill-downs. Since
2026-12-26 pane is read by project
([decision 0007](decisions/0007-projects-first.md)): one filter of planes
and projects above every page, nothing chosen being the roll-up of
everything, and the left bar grouped by domain.

## Product roadmap

### Now

- **Repo health summary.** Today opens with a traffic light for each check
  in the README's Repo health tables, grouped into domains, and the Health
  page drills into each check: why it has its light, the run behind it,
  what it runs, what red means and the pane page with the detail. The README
  tables and pane both read `standards/repo-health.toml`, so they can't
  disagree ([PANE-014](requirements.md),
  [decision 0003](decisions/0003-traffic-lights-and-read-only-api.md)).
- **Read-only API.** `GET /api/v1` for people and agents, starting with the
  lights at `/api/v1/checks`; agents reach it through secret management
  ([PANE-015](requirements.md)).
- **Projects first.** The filter bar, the left bar by domain and Today's
  row per project are in. Next, the lists that still show everything get
  narrowed: pull requests, human tasks, repo health checks, the System
  map and the Scale estimates ([PANE-021](requirements.md),
  [decision 0007](decisions/0007-projects-first.md), "What comes next").
- **One list of actions on Today.** Human issues, PRs to approve, merged
  PRs to acknowledge and decks to sign off in one list, oldest first, each
  with one action ([today-one-needs-you-list](../issues/today-one-needs-you-list.md)).

### Next

- **Domain scorecards.** One card per domain with a light, a headline
  number and the projects that make it worse, opening a domain page and
  then the Project page
  ([compute-domain-scorecards](../issues/compute-domain-scorecards.md),
  [show-domain-scorecards-today](../issues/show-domain-scorecards-today.md)).
- **Live pull requests.** PRs and their checks on Today and Project pages
  from GitHub, not only from the last snapshot
  ([show-live-data-app-prs-today](../issues/show-live-data-app-prs-today.md)).
- **System map.** Our system design as a map to explore, filter by concern
  and flag, today's and the target's ([PANE-018](requirements.md),
  [decision 0005](decisions/0005-system-map.md)).
- **A light on each domain in the left bar**, once the scorecards exist,
  and a column per domain in Today's roll-up
  ([decision 0007](decisions/0007-projects-first.md), "What comes next").

### Later

- **Traffic lights per project** on the Health page, behind each scorecard
  ([build-health-page-grid-projects-systems](../issues/build-health-page-grid-projects-systems.md)).
- **Two weeks of history** for each light, so a scorecard shows its trend
  ([keep-last-14-daily-health-results](../issues/keep-last-14-daily-health-results.md)).
- **Act without leaving pane**: add a TODO, close a human issue, rate a
  requirement ([build-page-human-issue-todo-fix](../issues/build-page-human-issue-todo-fix.md),
  [rate-met-not-met-not-sure](../issues/rate-met-not-met-not-sure.md)).

## Technical roadmap

### Now

- **One source per number.** A dashboard figure that also appears
  elsewhere (the README, the audit, the eval badge) is read from the same
  file, never recomputed differently. The repo health badges are first:
  `standards/repo-health.toml`, written into the README by `chores
  repo-health` and checked by the audit (HLT-001)
  ([PANE-014](requirements.md)).

### Next

- **Scorecards in `pane_model`.** Scorecard rules are pure functions over
  the snapshot with thresholds in `pane/health.toml`, like the existing
  signals, so they are tested without a browser
  ([compute-domain-scorecards](../issues/compute-domain-scorecards.md),
  [compute-system-signals-nightly-ci-cd](../issues/compute-system-signals-nightly-ci-cd.md)).
- **Sign-in and live GitHub data.** Cloudflare Access in front of pane,
  then cached `/api/github/*` routes for workflow runs and PRs, so badge
  colours can feed the scorecards instead of only being shown
  ([put-pane-behind-cloudflare-access-allowing](../issues/put-pane-behind-cloudflare-access-allowing.md),
  [api-github-routes-pane-worker-cached](../issues/api-github-routes-pane-worker-cached.md)).

### Later

- **History in Workers KV**, one write a day, for the trends
  ([keep-last-14-daily-health-results](../issues/keep-last-14-daily-health-results.md)).
- **Telemetry routes** for the observability scorecard
  ([api-telemetry-routes-query-analytics-engine](../issues/api-telemetry-routes-query-analytics-engine.md)).

## Cost at scale

Projects now: 27 (`ls */docs/cost.toml | wc -l`, 2026-11-28). Pane is one
site for the whole repo, so "implemented everywhere" means every project
shows up in its dashboard, not that each project runs its own pane.

| Scale | Projects | Money a month | Tightest free limit | Claude Code effort |
| --- | --- | --- | --- | --- |
| Now | 27 | $0 | Workers static asset size: `snapshot.json` is 2.2 MB of the 25 MiB per-file limit (9%) | 4 PRs once (the Simple dashboard issues), about $3 of the $25 budget, then $0 a month |
| 5x | 135 | $0 | Workers static asset size, about 11 MB of 25 MiB (45%) | Same 4 PRs once; scorecards cover new projects without new code |
| 100x | 2,700 | $0 | Workers static asset size, about 220 MB, past the 25 MiB limit | One more PR to split the snapshot into a file per project, then $0 a month |

Why the money stays $0: the badge images are GitHub's, served free, and
the badges are per check, not per project, so their number barely grows.
The snapshot is built in CI on a public repository (unlimited Actions
minutes) and served as static assets, which Workers serves free and
without counting requests. What gives first is the size of the one
snapshot file: before 25 MiB (around 250 projects) pane splits it into a
summary file and one file per project, loaded on drill-down, which also
keeps the top-level dashboard fast. Nothing here needs a paid plan.
