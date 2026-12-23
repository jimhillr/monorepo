---
kind: fix
priority: backlog
tags: [agent-generated]
epic: "Version 4 art pipeline / Phase 1: build"
order: 55
added: 2026-12-23
---

The run record keys items by id alone (`spread-02`), so the Pieces recipe mixes its flows in one item: a figures batch on the same book and date rewrites the scene item's `flow`, `prompt` and `inputs`, and its tries are numbered after the scene's (found while building `psy-ents art stitch`, where a figures try came back as try 2). That loses the trace [decision 0002](../docs/decisions/0002-v4-ai-art-pipeline.md) point 7 asks for. Key items by flow and id (`scene/spread-02`), keep each flow's prompt, inputs and tries apart, and read older records that have no flow in the key. Do it before `psy-ents art check` writes verdicts into the record.
