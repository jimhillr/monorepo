# jimhillr user guide

jimhillr has two kinds of users: people visiting the public site that lists
every app we make, and contributors whose changes the repo tooling checks.

## Who it's for

- **Visitors** to the jimhillr site, <https://www.jimhillr.com>: anyone who wants to know what apps we
  make, which ones they can use today, what's coming next, and how to
  sponsor one.
- **Contributors** to this repository, whose pull requests run the
  workflow tests in [workflow_tests](../workflow_tests/README.md) and
  whose plans use the shared vocabulary in [model](../model/README.md).

## Getting started

- **Visitors:** open <https://www.jimhillr.com>. Every app has a
  card with its icon, its stage (Live, Preview, Building, Planned or
  Paused), one line on what it does and one on what's next. **Open**
  takes you to the app.
- **Contributors:** run `mise run ci` in `jimhillr/` for the workflow
  tests and model, in `jimhillr/www/` for the site, or in
  `jimhillr/www_worker/` for the edge Worker that serves it.

## How to ...

- **Sponsor an app:** not open yet, so the site shows no sponsor buttons
  for now. When it opens, each app's **Sponsor** button will take you to
  its page on the sponsor portal and Stripe's checkout. A sponsorship
  supports the whole suite of apps; the app you pick tells us what brought
  you, and the money isn't set aside for it. The site itself takes no
  payment and keeps nothing about you.
- **Tell what a stage means:** **Live**, people use it today; **Preview**,
  usable with rough edges; **Building**, not ready to use yet;
  **Planned**, designed but not started; **Paused**, on hold for now.
  Each badge comes from the project's phase, and a project moves to a
  new phase only by passing that phase's gates
  ([phases](../../standards/docs/product-lifecycle.md#phases)).
- **Preview an unreleased part of the site** (Jim): sign in at
  <https://www.jimhillr.com/preview> with Cloudflare Access. The site
  then shows you every part whose edge flag is in preview, such as the
  sponsor buttons; nobody else sees them
  ([www_worker](../www_worker/README.md)).
- **Change how a product appears on the site** (contributors): edit that
  product's `docs/public.toml`; the format is in
  [www/README.md](../www/README.md). The site rebuilds when the change
  lands and again every night.
- **Add a product to the site** (contributors): add `showcase = true` to a
  product-plane project's `docs/project.toml` with its `phase`, and give it a
  `docs/public.toml` with a `[[listing]]`, or the site's build fails. Only
  apps in Jim's free app suite are showcased.
- **Read a workflow test failure** (contributors): the failing test names
  the workflow file and the rule it broke; see
  [workflow_tests](../workflow_tests/README.md).

## Getting help

- **An app's link is broken or its card is wrong:** the card's words come
  from that product's `docs/public.toml`; fix it there, or say so to the
  app's maker through the app's own help page.
- **The site looks stale:** `/version.json` on the site names the commit
  and the time it was deployed.
- **Something else:** contributors write an issue file in
  [jimhillr/issues/](../issues/) with the `write-issue` skill.
