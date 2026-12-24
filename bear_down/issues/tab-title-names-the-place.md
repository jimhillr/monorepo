---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-23
---

Once the app runs, every place has the rooting guide's tab title: `/schedule`, `/watch` and `/how-it-works` all read "Bear Down: which NFL games to root for this week", so tabs, history and bookmarks can't be told apart, and a screen reader hears nothing change after a menu tap ([audit 2026-12-23](../docs/audits/2026-12-23-bear_down-live-ux.md), finding 3; WEB-101). `App` in `web/src/main.rs` calls `set_title(&cries::title(&team()))` and ignores `prefs.view`. Build the title from the place and the team ("Schedule: Bear Down", or the team's cry in place of Bear Down) in `bear_down_core` and use it in both the app and `cli/src/places/mod.rs`. Do it after or with [place-pages-head-is-in-a-comment.md](place-pages-head-is-in-a-comment.md).
