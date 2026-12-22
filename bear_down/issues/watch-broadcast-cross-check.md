---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Cheapest way to watch / Phase 4: Freshness"
order: 41
added: 2026-12-13
---

Find a source whose own terms allow an automated nightly check of each NFL game's network, and add a cd eval that fails when it disagrees with [data/broadcasts/<season>.toml](../data/broadcasts/2026.toml), so flexed games are caught without a person rechecking the file. The ESPN scoreboard cross-check Jim signed off on 2026-12-05 was dropped with ESPN on 2026-12-12 because Disney's terms forbid automated access, and NFL.com's terms allow only individual non-commercial use ([decision 0015](../docs/decisions/0015-live-data-apart-from-the-simulation.md#espn-dropped-2026-12-12)). Start by reading whether BALLDONTLIE's NFL games carry a broadcast field on the free plan (its terms already allow our use). Never pick a source that breaks its terms; a paid one is Jim's call, with its cost now, at 5x and at 100x. The freshness evals that did land are in [watch-freshness-json.md](../docs/watch-freshness-json.md) ([plan](../docs/plans/2026-12-cheapest-way-to-watch.md#keeping-it-right)).

Jim (2026-12-22): free sources only. Check free sources whose terms allow an automated nightly check (BALLDONTLIE first); if none carries each game's network, close this to-do and rely on the freshness evals. No paid source.
