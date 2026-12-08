---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-08
---

jimhillr/www (src/catalog.rs) and me (src/apps.rs) each define the same Phase enum and its badge mapping (on hold shows Paused, promoted shows Live, retired is hidden). Move it into one small shared-plane library both read, so the badge words can't drift ([decision 0039](../../standards/docs/decisions/0039-sdlc-phases.md)).
