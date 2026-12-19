---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-19
---

The closed sidebar (ui/src/sidebar.rs, ui/assets/styling/sidebar.css) is only moved off-screen with right: -300px, so keyboard users tab through five invisible controls (three appearance selects, Family Tree, Close) after Sign in, with focus off-screen. The ☰ toggle in web/src/main.rs has no aria-label, aria-expanded or aria-controls, so a screen reader announces a symbol and can't tell if the panel is open, and Escape doesn't close it. Make the closed panel inert (or hidden/visibility:hidden after the transition), label the toggle ("Menu"), set aria-expanded and aria-controls, move focus into the panel on open and back to the toggle on close, and close on Escape. Add Playwright checks for the tab order. Found by the [live UX audit](../../docs/audits/2026-12-19-cahokia-live-ux.md).
