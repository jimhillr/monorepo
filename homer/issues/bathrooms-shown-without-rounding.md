---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

`format_property` and the miss lines in `evaluate_property` print bathrooms with `{:.1}`, which rounds a three-quarter bath: 1.75 shows as `1.8` and 2.75 as `2.8` (checked with rustc). HOME-001 says a value is never shown "wrong or truncated", and a 1.75-bath house against `--min-bathrooms 1.8` prints `Bathrooms: 1.8 (need at least 1.8)`, which reads as a contradiction. Print the shortest exact form (`1.75`, `2.5`, `2`), keep JSON as it is, and add a unit test and a transcript case for 1.75. Found by the homer actor: [report](../docs/audits/2026-11-29-homer-requirements-reality.md).
