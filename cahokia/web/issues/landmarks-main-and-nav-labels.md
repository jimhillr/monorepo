---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-19
---

No page has a <main> landmark, and the header's links and the sidebar are two unlabeled <nav>s, so axe reports landmark-one-main, landmark-unique and region on every page, and screen-reader users can't jump to the content. Wrap the Outlet in <main>, use <header> for the bar, and label the two navs ("Site" and "Menu") (WEB-204 in [web.md](../../../standards/docs/web.md)). Add axe's landmark rules to the existing design-system spec. Found by the [live UX audit](../../docs/audits/2026-12-19-cahokia-live-ux.md).
