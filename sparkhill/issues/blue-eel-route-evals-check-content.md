---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

Four cd `http` evals (`app-loads-live` on `/letter`, `tracing-page-live` on `/letter?practice=b`, `capital-level-live` on `/capital`, `home-page-live-for-progress` on `/`) only check `<div id="main">`. Pages serves the same `index.html` shell for every path, so they are one check counted four times and pass for any address, a missing bundle included ("Checking a live page" in `standards/docs/evals.md`). Replace them with `asset_contains` evals on text compiled into the wasm that each requirement depends on: the bundled patterns for SPRK-002 (a key from `tracing/src/patterns.json`), `Try again!` for SPRK-003, `You have graduated!` for SPRK-004 and the `blueeel.progress.` key prefix for SPRK-005, and drop the duplicates. Found by the requirements actor ([report](../docs/audits/2026-11-29-requirements-requirements-reality.md)).
