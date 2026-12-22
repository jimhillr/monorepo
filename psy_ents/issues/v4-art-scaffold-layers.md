---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Version 4 art pipeline / Phase 1: build"
order: 20
added: 2026-12-22
---

`psy-ents art scaffold`: turn a book's `books.json` and the drawing kit's SVG into one layered SVG per spread (`scene`, one layer per character, `diagram`, `calm`, `eggs`, `powers`, `words`) with a mask per layer, rendered to PNG in Rust (resvg). Paint shape is 21:9 with the 2:1 spread in the middle and bleed ([decision 0002](../docs/decisions/0002-v4-ai-art-pipeline.md) point 4). The drawing kit itself is Node today (the marked exception from PR 1881); this step only reads its SVG.
