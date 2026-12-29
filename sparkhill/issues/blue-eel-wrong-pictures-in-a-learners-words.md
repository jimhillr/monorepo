---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-28
---

Tell a learner who taps the wrong pictures what to do, in words meant for them. A class learner who picks a wrong set of three now reads "Blue Eel couldn't do that: those aren't that learner's three pictures; try again." Say "Not quite. Tap your three pictures again." instead. The refusal is `WRONG_PICTURES` in [schools/practice.rs](../blue_eel_manage_worker/src/schools/practice.rs), the prefix comes from [learner_session.rs](../blue_eel/src/learner_session.rs), and the screen is [class_pictures.rs](../blue_eel/src/components/class_pictures.rs). Recognize this refusal there and keep the prefix for real failures. Found by [the live UX audit](../docs/audits/2026-12-28-blueeel-live-ux.md).
