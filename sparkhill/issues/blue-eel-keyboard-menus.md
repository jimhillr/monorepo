---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-11-29
---

The menu and settings panel don't fully work from a keyboard or a switch device. Escape closes each and focus moves into it and back to its button on close (tested in `e2e/settings.spec.ts`), but Tab still moves focus out of either to the page behind it, after which Escape no longer closes it. Make both modal (Tab stays inside); use a `div` with `role=dialog` and `aria-modal` rather than `aside` (axe `aria-allowed-role`), and give the menu the same. Add Playwright tests for each. Found by the blueeel live-ux audit: [report](../docs/audits/2026-11-29-blueeel-live-ux.md).
