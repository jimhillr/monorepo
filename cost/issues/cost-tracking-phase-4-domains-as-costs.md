---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Cost tracking / Phase 4: Squarespace domains"
order: 40
added: 2026-11-27
---

Jim answered the Squarespace domain list on 2026-12-08 ([infra/docs/domains/](../../infra/docs/domains/README.md)): only `passionfruit.dev` (renews December 2027) is this project's; `sparkhill.xyz` is unrelated and is never recorded. He gave no prices, so take `passionfruit.dev`'s renewal price from the next `squarespace-billing` settings check (or ask Jim for it), then record it (and any other paid Squarespace item for this project) as a `[[cost]]` with `vendor = "Squarespace"`, `every = "year"`, its price in cents, `since` and `renews` (the next charge), in the `docs/cost.toml` of the project it serves, or in `standards/docs/cost.toml` when it serves none. Write one decision record in `standards/docs/decisions/` covering them all (what each costs a month and a year, why it's kept, how to cancel), set Squarespace's `budget` in `standards/radar/radar.json` to the number Jim gave, and add the first projects as Squarespace exemplars. Label the PR `needs-human`: COST-004 and COST-006 pass only once Jim accepts the record.
