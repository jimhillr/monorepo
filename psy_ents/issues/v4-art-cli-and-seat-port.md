---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Version 4 art pipeline / Phase 1: build"
order: 10
added: 2026-12-22
---

Start `psy_ents/cli` (binary `psy-ents`, the project's admin CLI) with the `ImageSeat` trait from [decision 0002](../docs/decisions/0002-v4-ai-art-pipeline.md) point 5 (an item out, a picture back), a fake seat that tints its input so tests and CI never need a person or a model, and the run record writer (`psy_ents/v4/runs/<date>-<book>/run.toml`, point 7). Check new crates against `standards/licenses.toml`.
