---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-22
---

The wordless art in `psy_ents/v1/art/` was drawn on 2026-12-21 by Node scripts. All code here must be Rust ("Languages" in standards/docs/README.md), so they sit in `psy_ents/v1/tools/draw/` as an exception Jim allowed on 2026-12-22 until this port is done. Delete that folder when the port lands. Port the drawing tool to a Rust admin CLI for psy_ents (one binary, built once): a shared kit for the eleven ents, the people, the powers and the props, one module of scenes per book, and a command that writes each spread as SVG and lays the verse from `psy_ents/v1/manuscripts/` over it. It should also build the three PDF kinds described in [series-production.md](../docs/series-production.md): print, review spreads and fold-and-staple booklet. The version 2 and version 3 scripts, in `v2/tools/` and `v3/tools/`, are under the same exception and go the same way. Until then, changes to a picture are edits to its SVG file.
