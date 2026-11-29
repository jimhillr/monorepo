---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-11-29
---

SPRK-010 accepts "Escape or a tap outside closes either" the menu or the settings panel, and its verdict is `met`, but the practice menu has no Escape handler (`webapp/src/main.rs` has only the backdrop; only `components/settings_panel.rs` handles `Key::Escape`), which the Blue Eel live-ux audit saw on the live build too. No eval checks the menu's Escape or a tap outside either panel: `settings.spec.ts` presses Escape only in the settings panel. Add an `@smoke @req:SPRK-010` test that opens each, closes it with Escape and again with a tap on the backdrop, and checks focus goes back to its button; then make the menu close on Escape (the live-ux audit's `blue-eel-keyboard-menus` issue covers the rest of the keyboard work). Found by the requirements actor ([report](../docs/audits/2026-11-29-requirements-requirements-reality.md)).
