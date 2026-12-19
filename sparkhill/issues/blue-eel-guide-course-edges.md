---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

Say in [Using Blue Eel](../docs/user/blue-eel.md) what the app does at the edges a teacher will hit, each checked against `webapp/src/components/practice.rs`, `settings.rs` and `state.rs`: a **Sequence** only covers the levels it has entries for, so `d, f, fun` practises d and f, then fun, then the whole capital course; choosing Pattern or Freeform in Settings shortens the round (after Freeform, **Go** opens the next level at once); a `?practice=` link's session moves on, after its Freeform round, to the whole next level, and that level's progress *is* saved; practising a single letter says "Let's try another one." after three misses and shows the same letter again; and the menu's version line sits beside "© 2020". Do this after [blue-eel-begin-opens-current-level](blue-eel-begin-opens-current-level.md) and [blue-eel-technique-per-learner](blue-eel-technique-per-learner.md), which change two of the answers, and fix or say each one. Found by the blueeel actor's user-docs audit: [report](../docs/audits/2026-12-05-blueeel-user-docs.md).
