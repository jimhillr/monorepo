---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-24
---

Take the visitor from **Try a letter** straight to the letter. [Decision 0008](../docs/decisions/0008-journeys-by-actor.md) item 1 promises one tap to the first letter, but the button opens a "Welcome! Click start when you are ready to begin." card over an empty page, and the letter starts only after Start. When the learner came from Try a letter or Carry on, start the demonstration at once; keep Start for a page opened from a link. Where it stays, say "Press Start", since most learners tap ([practice.rs](../blue_eel/src/components/practice.rs)). Check first that nothing in the demonstration needs a tap to begin. Found by the [2026-12-24 visit as a newcomer](../docs/audits/2026-12-24-anonymous_visitor-anonymous-visit.md).
