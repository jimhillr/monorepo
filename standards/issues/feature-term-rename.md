---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-11-28
---

Replace "mode" with "feature" wherever it means something an app manager turns on or off (Jim, 2026-11-28: "an app manager cares about what features are enabled. the flag is a technical detail on how that happens. So use features"; glossary entry **Feature**).

- Decision 0018: add a dated note that "mode" is now "feature" and "setting a mode" is "turning a feature on or off"; don't rewrite Jim's quotes.
- Any management app UI text, `flags` crate public names and D1 table names that say mode, when they are built (pane, Blue Eel's management app). "Flag" stays only for the mechanism.

Done when no user-facing or app-manager text says "mode" for a feature.
