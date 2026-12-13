---
kind: todo
priority: backlog
tags: [agent-generated]
epic: "Runway bar / Phase 5: degradation check"
order: 50
added: 2026-12-13
---

Define `<project>/docs/degradation.toml` (one `[[feature]]` each: `name`, `class` essential/standard/optional, `routes`, `conserve` and `shed` in plain words) and add a `chores degradation` check to the audit for every project that adopts the bar: DEG-102 (sign-in, account and data deletion, export, privacy, safety, money page and saving the person's own work are `essential`), DEG-103 (every route the Worker serves is classified) and DEG-106 (the bar's code makes no third-party request). Start with a baseline so adopting projects aren't failed on day one. [Decision 0004](../docs/decisions/0004-runway-bar-and-graceful-degradation.md) point 5, [plan](../docs/plans/2026-12-runway-bar-and-degradation.md), [rules](../docs/degradation.md).
