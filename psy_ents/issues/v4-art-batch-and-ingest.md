---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Version 4 art pipeline / Phase 1: build"
order: 30
added: 2026-12-22
---

`psy-ents art batch --flow cast|whole|scene|figures|diagram|clean` and `psy-ents art ingest <folder>` ([decision 0002](../docs/decisions/0002-v4-ai-art-pipeline.md) point 1). Batch writes a numbered folder per item (picture to upload, reference pictures, prompt) and one page listing them in order, short enough that each upload is one copy and one paste in Flow. Ingest takes pictures with any names in any order and matches each to its item by comparing it with the item's scaffold, keeping tries side by side. Ingest also accepts the Gemini app's downloads (the SaaS B seat).
