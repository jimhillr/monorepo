---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Cued MVP / Phase 2: Rules and catalog"
order: 10
added: 2026-12-31
---

Check that the two title sources of [decision 0001](../docs/decisions/0001-title-data-from-tvmaze-and-wikidata.md) hold what the [MVP plan](../docs/plans/2026-12-mvp.md) needs, before anything is built on them. Add `api.tvmaze.com`, `query.wikidata.org` and `www.wikidata.org` to [forge/ci/egress.toml](../../forge/ci/egress.toml) only if a CI job must reach them; a one-time read from a session is enough here. From TVmaze, read the five shows in [pirate-shows.toml](../watchlist/pirate-shows.toml): every season and episode with a release date. From Wikidata, read the film series of every film in [bond-movies.toml](../watchlist/bond-movies.toml) and of ten well-known trilogies: is each film in its series, in order, with a release date? Read each source's current terms and limits from its own pages, and Wikidata's rules for clients of its query service. Commit the answers as test files under `cued/catalog/tests/data/` with the date read, and write what was found, gaps included, into decision 0001. If a film series is missing or wrong for more than one in ten, stop and ask Jim before building the catalog.
