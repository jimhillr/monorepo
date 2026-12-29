---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-24
---

Move focus to the new page when a link opens one. **Try a letter** on the home page, a link in the menu and **Save** in Practice settings all change the page inside the app, but focus falls to the top of the document and nothing is spoken: a screen reader user can't tell that anything happened. After a route change, focus `main#content` (`refocus` in [main.rs](../blue_eel/src/main.rs) already does this for Skip to content) or the page's `h1`, but not on the first load. Test it by keyboard for the three above. Found by [the live UX audit](../docs/audits/2026-12-24-web-live-ux.md).
