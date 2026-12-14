# Bear Down roadmap

What Bear Down is heading toward and what must be true first. Work items
are issue files in [../issues/](../issues/); this page only orders them.

## Now

- The prediction model ([plan](plans/2026-12-prediction-model.md)), the
  cheapest way to watch ([plan](plans/2026-12-cheapest-way-to-watch.md)), and
  sponsorship through the footer's support note (revenue phase 2,
  [decision 0012](../../standards/docs/decisions/0012-revenue-and-http-402.md)).

## Now: real time

Jim, 2026-12-06: "make our app more realtime as things change to make it
more engaging with a goal of a fan needing no other site than ours to be
a fan." Live scores, estimates and the full simulation each get their
own path and speed
([decision 0015](decisions/0015-live-data-apart-from-the-simulation.md),
[plan](plans/2026-12-real-time.md)): hourly game-day rebuilds now, then
live scores on the page, a guide that includes a final within minutes,
live odds and the playoff picture in the browser, push and game detail,
and last whatever else still sends a fan elsewhere. Issues: the "Real
time" epic in [../issues/](../issues/README.md).

## Done: streaming deals in the cheapest way to watch

Jim, 2026-12-06: "Let's backlog in our product roadmap to try and see if
streaming services have promotional deals that would reduce the cost and
highlight that somehow." The totals still leave out trials, promotions and
bundles. Dated, sourced deals from `data/watch/deals.toml` are shown on the
full schedule beside the plan that buys their services, without affiliate
links or tracking, and the watch freshness evals flag a deal that is old or
over ([plan](plans/2026-12-cheapest-way-to-watch.md#deals)).

## Later: a paid, live predictions API

Jim, 2026-12-05: "Lets add to our technical roadmap to move all the
prediction and reason data into an API so that we can monetize it. No
reason to do it now, but once we get 402 monetization sorted then we can
move it to a backend and have it update live as game scores show up. This
would be a refactor to enable live updates rather than daily but we need
it to be monetized or we can afford it."

- **What:** the rooting guide's numbers and reasons (today static JSON
  rebuilt every night, [decision 0001](decisions/0001-static-site-rebuilt-weekly.md))
  served by a backend that re-simulates as scores come in, behind
  HTTP 402 for paying callers.
- **Gates, all of them:** x402 works end to end (revenue phases 4 and 5 in
  the [revenue plan](../../cost/docs/plans/2026-11-revenue-402.md)),
  the API's revenue covers its running cost, and the nflverse and score
  sources allow serving their data this way.
- **Not before the gates:** the paid API. Live scores and faster guide
  updates on the free site no longer wait for it: they fit the free
  plans at today's size
  ([decision 0015](decisions/0015-live-data-apart-from-the-simulation.md)).
  The paid API never resells a score from an unlicensed source.
- Issue: [paid-live-predictions-api](../issues/paid-live-predictions-api.md).
