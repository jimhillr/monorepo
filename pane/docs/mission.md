# Pane: mission and vision

Pane is a technical platform project; its one user is Jim. The format
follows the product strategy plan (PR 922), so pane reads like the
products do. The roadmap is [roadmap.md](roadmap.md).

## Mission

Pane lets Jim steer all the work in the repo in a few minutes a day. It
shows what needs him and how healthy each part of the repo is, and lets him
act on it, from a laptop or a phone. It only reads the repo and proposes
changes as pull requests, so the repo stays the source of truth and pane
never disagrees with it, or with the README.

## What belongs in pane

Pane is mostly about the dev plane: its health, the health of the codebase
and the running of the platform we code on. What is specific to a product
belongs with that product: its checks, its alerts, its settings and its
admin pages. Pane has only a small link to a product's admin page, or one
light that opens it, where Jim needs that to see everything from one place
(Jim, 2026-12-24; [planes](../../standards/docs/planes.md), rule 5). So a
new page, table or rule about one product goes in the product.

## Vision

Everything in pane is read by project. One filter above every page chooses
planes and projects; with nothing chosen pane shows the whole repo, so the
first page is its total health
([decision 0007](decisions/0007-projects-first.md)).

Jim opens pane and, within a minute, sees two things on one screen: a
short list of every action waiting on him, and one scorecard per domain
(build and deploy, quality, threats, review, infrastructure, requirements,
money, work). On a good day the list is empty and every scorecard is green.
Any scorecard opens down to the projects that make it worse and then to the
evidence, so the detail pane already has (signals, verdicts, money,
reviews) is one click deeper instead of on the first page. Every number on
the dashboard comes from the same files as the README badges and the
audit, so nothing has to be checked twice.
