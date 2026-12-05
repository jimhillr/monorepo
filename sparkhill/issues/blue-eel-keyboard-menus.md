---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

The menu and settings panel don't work well from a keyboard or a switch device. The practice menu stays open on Escape and focus stays on the ☰ button; the settings panel lets Tab move focus out to the page behind it, after which Escape no longer closes it; neither returns focus to its button on close. Make both modal (focus moves in, Tab stays inside, Escape closes, focus returns to the opener); use a `div` with `role=dialog` and `aria-modal` rather than `aside` (axe `aria-allowed-role`). Add Playwright tests for each. Found by the blueeel live-ux audit: [report](../docs/audits/2026-11-29-blueeel-live-ux.md).
