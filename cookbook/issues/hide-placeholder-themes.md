---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

Every plan page tells readers its theme is a placeholder: all 53 week files in `content/` say "theme to be curated (placeholder)", and `/plan/49` shows "Theme: Week 49 — theme to be curated (placeholder)" above the staples. COOK-008 ("each plan names its theme") is met in letter only. Until a curator sets a real theme (the [plan editor](manage-plan-editor.md)), leave the theme line off the public page, have COOK-008's eval treat a placeholder as not met so its verdict shows the gap, and say in the [roadmap](../docs/roadmap.md) that themes are waiting on the curators. Found by the cookbook actor's live-ux audit: [report](../docs/audits/2026-12-05-cookbook-live-ux.md).
