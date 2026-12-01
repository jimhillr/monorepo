---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Dev-plane data model / Phase 3: pane scorecards"
order: 30
added: 2026-11-29
---

Make pane's scorecards one per `Domain` where `has_scorecard()` is true, using `jimhillr_model` in `pane_model` and the snapshot, so the nine areas Jim accepted on 2026-11-29 show under their domain names (risk, cost). Check the crate still builds for wasm (it only needs serde and toml). Why: [decision 0001](../docs/decisions/0001-dev-plane-data-model.md) point 5.
