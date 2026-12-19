---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

The family tree can be used from the keyboard (arrow keys pan, + and - zoom, 0 fits, Tab and Enter pick a person, Escape clears; `ui/src/family_tree.rs`), and the user guide documents it, but CAHO-007's accept line mentions only panning, zooming and picking a person, and only Escape and `people_are_buttons_for_keyboard_users` are tested. Add keyboard use to CAHO-007's accept line (or a new should requirement, for Jim to approve), and a Playwright test that pans, zooms, fits and focuses with keys alone, linked from `evals.toml`. Found by the [requirements-reality audit](../docs/audits/2026-12-05-cahokia-requirements-reality.md#6-keyboard-use-is-shipped-and-documented-with-no-requirement).
