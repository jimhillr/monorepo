---
kind: todo
priority: priority
tags: [agent-generated]
epic: "Cued MVP / Phase 2: Rules and catalog"
order: 30
blocked_by: [cued/issues/mvp-check-title-sources.md]
added: 2026-12-31
---

Build `cued/catalog`: one port (search by words, a show's seasons and episodes, a film's series) with a TVmaze adapter for shows and a Wikidata adapter for films, as [decision 0001](../docs/decisions/0001-title-data-from-tvmaze-and-wikidata.md) says. Tests run against the files the title source check committed, never the live services. Each answer carries its source and the source's ID for the credit line. Send a named client header, keep inside each source's limits, and on any limit answer stop for as long as it asks.
