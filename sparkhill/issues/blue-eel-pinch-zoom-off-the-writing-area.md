---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-24
---

Let people zoom Blue Eel's pages everywhere except the writing area. The viewport tag in [index.html](../blue_eel/index.html) turns zoom off on every page, Help and Privacy included, so a grown-up with low vision can't enlarge the words; axe reports it (`meta-viewport`, WCAG 1.4.4, AA) on all 19 pages tried, and [the axe test](../blue_eel/e2e/axe.spec.ts) turns that rule off. It is on purpose: [SPRK-007](../docs/requirements.md) says the page can't be pinch-zoomed so a finger draws, and the user guide tells people so. But the writing area has `touch-action: none` of its own, which should be enough to keep a finger drawing there. Drop `user-scalable=no` and the `maximum-scale` from the tag, reword SPRK-007 to "a finger on the writing area draws and never zooms", and change what checks the tag: `sparkhill/evals.toml`, `e2e/install.spec.ts` and the axe test. **Before it ships,** check on a real iPhone and a real Android phone that a stray second finger or a double tap while tracing doesn't zoom; the audit couldn't test a pinch in its browser. **Jim hasn't confirmed the SPRK-007 rewording:** the project's coordinator chose this on 2026-12-24 as easy to change later, so the PR says so under Attention for his review. Found by [the live UX audit](../docs/audits/2026-12-24-web-live-ux.md).
