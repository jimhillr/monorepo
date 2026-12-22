---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-22
---

The wordless art in `psy_ents/art/` was drawn on 2026-12-21 by a throwaway Node script that is not in the repo, because all code here is Rust (QUAL-408 and "No Python, everything in Rust" in the root AGENTS.md). So today the art can be kept but not redrawn from the repo. Port the drawing tool to a Rust admin CLI for psy_ents (one binary, built once): a shared kit for the eleven ents, the people, the powers and the props, one module of scenes per book, and a command that writes each spread as SVG and lays the verse from `psy_ents/manuscripts/` over it. It should also build the three PDF kinds described in [series-production.md](../docs/series-production.md): print, review spreads and fold-and-staple booklet. Until then, changes to a picture are edits to its SVG file.
