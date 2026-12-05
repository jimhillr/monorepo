# Bear Down roadmap

What Bear Down is heading toward and what must be true first. Work items
are issue files in [../issues/](../issues/); this page only orders them.

## Now

- The prediction model ([plan](plans/2026-12-prediction-model.md)), the
  cheapest way to watch ([plan](plans/2026-12-cheapest-way-to-watch.md)), and
  sponsorship through the footer's support note (revenue phase 2,
  [decision 0012](../../standards/docs/decisions/0012-revenue-and-http-402.md)).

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
  the [revenue plan](../../standards/docs/plans/2026-11-revenue-402.md)),
  the API's revenue covers its running cost, and the nflverse and score
  sources allow serving their data this way.
- **Not before the gates:** the daily static build stays, since live
  updates cost money and nothing pays for them yet.
- Issue: [paid-live-predictions-api](../issues/paid-live-predictions-api.md).
