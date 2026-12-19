---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

Blue Eel keeps one **Technique** per device (`blueeel.technique` in `localStorage`, `webapp/src/technique.rs`), and **Go** overwrites it as a level moves from Tracing to Pattern to Freeform and back (`begin(Some(next))` and `on_go` in `components/practice.rs`). The [user guide](../docs/user/blue-eel.md#who-its-for) says several learners can share one tablet with their progress kept apart, but on a shared tablet learner B gets whatever round learner A reached (Freeform, with no demonstration, on B's first letter), and a teacher who chose Pattern in Settings finds it silently changed after the next Go. Keep the round each learner is on with that learner's progress for the level, and treat the Settings technique as the starting choice only. Add a unit test for two learners on one device. Found by the blueeel actor's user-docs audit: [report](../docs/audits/2026-12-05-blueeel-user-docs.md).
