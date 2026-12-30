---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Files that merge"
order: 50
added: 2026-12-30
---

`bear_down/web/src/main.rs` is 2,090 lines and changed 63 times between 2026-12-15 and 2026-12-30, more than any other file. Two of those landings collided with another open change, and 18 touched lines another had changed within 8 hours ([survey](../../forge/docs/research/2026-12-file-collisions.md)). Move each page and its state to its own module, leaving `main.rs` the router and the startup. Do it when no open change edits the file, in one mechanical change with no behavior change. Done when adding to one page doesn't touch `main.rs`, and the file is under 800 lines (QUAL-206).
