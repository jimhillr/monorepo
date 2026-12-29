---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-28
---

Say so when a typed practice sequence has entries Blue Eel can't use. On **Start a session**, typing "3, é" starts the whole course at b with no word about it, and "b, 3, é, Hello" drops entries silently, so a parent who asked for something else finds out from the learner's screen. `sequence_for_level` in [settings.rs](../blue_eel/src/settings.rs) filters them out and answers nothing at all when none is left. Before the session starts, name what was left out under the field in [start_session.rs](../blue_eel/src/pages/start_session.rs), and don't start when nothing typed can be used. Also cover letters that don't match the chosen level. Practice settings uses the same function ([practice.rs](../blue_eel/src/components/practice.rs)), so give its field in [settings_form.rs](../blue_eel/src/components/settings_form.rs) the same words; it wasn't tried on the live site. Found by [the live UX audit](../docs/audits/2026-12-28-blueeel-live-ux.md).
