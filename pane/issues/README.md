# Notes on pane's issues

## Projects first

Pane is read by project: one filter of planes and projects above every
page, nothing chosen being the roll-up of everything, and the left bar by
domain (Jim, 2026-12-26,
[decision 0007](../docs/decisions/0007-projects-first.md)). Phase 1, the
filter, the left bar and Today's roll-up, is done. Phase 2 narrows the
lists that still show everything, each with a note saying so; work it by
`order`.

## Simple dashboard

Pane becomes one simple dashboard: a list of every action waiting on Jim
and one scorecard per domain, with drill-down into projects (Jim,
2026-11-28). The why and the order are in
[docs/roadmap.md](../docs/roadmap.md). Phase 1, the Repo health summary
read from `standards/repo-health.toml`, is done. Work the phases in order;
it reuses the Review dashboard epic's signals rather than adding pages.

## Scorecards

Every standard we monitor becomes a scorecard file (name, rule, metric)
whose value a job engine run reports, and pane shows it behind Access;
the README carries a generated snapshot without risk scores instead of
GitHub workflow badges (Jim, 2026-12-14,
[decision 0002](../docs/decisions/0002-scorecards.md)). Phase 2 needs the
job engine Worker (operate 0003 phase 2) first; phase 3 moves one row per
PR as each job moves onto the engine. The domain scorecards in Simple
dashboard phase 3 roll up from these.

## Traffic lights and read-only API

Pane's Repo health shows a traffic light per check instead of GitHub's
badge images, from pane's read-only API `GET /api/v1/checks`, which agents
read too (Jim, 2026-12-22,
[decision 0003](../docs/decisions/0003-traffic-lights-and-read-only-api.md)).
Phase 1 confirms the lights read live; phase 2 lets agents reach the API
through secret management; phase 3 is only needed at about 1,000 workflows.

## Review dashboard epic

Pane becomes one place for Jim to review the monorepo: deliverables and
downloads, executive reviews, human issues, a traffic-light health dashboard
with drill-down, and adding TODOs. The plan, with the architecture, health
rules and costs, is
[docs/plans/2026-11-review-dashboard.md](../docs/plans/2026-11-review-dashboard.md).
Work the phases in order; within a phase, by `order`.

### Phase 2: executive reviews

PR #585 (docs/reviews and `review-decks.sh`) is merged, so this phase can start.

### Phase 6: observability

Needs the `telemetry` Worker and Web Analytics from the "Feedback on every
change" issues in [`deploy/issues/`](../../deploy/issues/).

### Eval engine: requirements and feedback

Needs Phases 3 to 5 above and the eval engine's `evals-results` files
([`evals/issues/`](../../evals/issues/)). The plan is
[evals/docs/plans/2026-11-eval-engine.md](../../evals/docs/plans/2026-11-eval-engine.md).

### Phase 7: revenue and cost

Needs Phase 1 for the pages, Phase 3 for free-tier usage and Phase 5 for the
forms. See "Revenue and cost" in the plan.

## Deck sign-off

Reviewers sign off on review decks in pane, and each feedback item becomes
an issue file. The plan is
[docs/plans/2026-11-deck-sign-off.md](../docs/plans/2026-11-deck-sign-off.md).
Phase 1 (the format and display) is built. Phase 2 is the review dashboard
epic's Cloudflare Access issue (order 110). Phase 4 needs the pane Worker and
the `/api/edits` write path from that epic.

## Review feedback

Issue files a reviewer filed by signing off on a review deck
(`review-<deck folder>-<reviewer>-<n>.md`). Each links its deck and the
sign-off. Work them like any other issue; deleting the file marks the item
done on the deck's Review page.


## Resources inventory

Jim, 2026-12-07: "we likely need a live resources inventory as a part of
pane so we can track what exists". Phase 1 is the Resources page: the
snapshot lists what the repo declares (`wrangler.toml`, the `infra`
stacks, `standards/resources.toml`) and merges the weekly resource sweep's
`report.json` when the build has it, flagging drift. Phase 2 puts the
sweep's report into every build; phase 3 has the sweep list every kind the
page shows; phase 4 adds scheduled processes and the shared store's
per-project tables. The rules for claims, keeps and retirements stay in
[standards/docs/resources.md](../../standards/docs/resources.md).

## Generated changes

Jim, 2026-12-07: "try very hard not to have a database for any features",
and pane needs "a way to make commits that are guaranteed to be safely
auto-approved". [forge decision 0010](../../forge/docs/decisions/0010-generated-changes.md)
lets the reviewer approve a pane write when its diff is only data files
under paths declared in `standards/reviewers.toml`. Phase 1 gives pane its
own App and a schema test in CI; phase 2 has pane open batched generated
PRs and declares its generator. Short-lived claims stay on their data
branch instead.

## Deterministic reviews

Project reviews become a deterministic weekly facts report per project,
run by the job engine, with an AI check only when Jim asks, from a
copyable prompt in pane (Jim, 2026-12-15,
[standards decision 0045](../../standards/docs/decisions/0045-deterministic-project-reviews.md)).
Phase 1 is the `chores review-facts` command; phase 2 waits for the
job engine Worker; phase 3 needs phase 1.

## Scale page

One page shows each product's users, its cost this month and its
estimated cost at more users (Jim, 2026-12-23,
[decision 0004](../docs/decisions/0004-scale-page.md)). Phase 1, the page
and cost decision 0004's estimate, is done; phase 2 measures users and
traffic so the page stops guessing; phase 3 serves it to agents. The
profiles themselves are cost's per-user estimates phase 3.

## System map

An interactive map of our system design at `/system`, to explore, filter
and flag (Jim, 2026-12-23,
[decision 0005](../docs/decisions/0005-system-map.md)). Phase 1 is the
file format, the check and the page; phase 2 writes the dev plane's and
Bear Down's files; phase 3 adds the target switch and flags; phase 4 adds
the filters in Jim's order; phase 5 covers every other project. Phase 2's
two to-dos can run side by side, and so can phase 3's.
