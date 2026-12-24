---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-23
---

Correct [the user guide](../docs/user/README.md) where it no longer matches what ships, found by the [user-docs audit](../docs/audits/2026-12-23-cahokia-user-docs.md): (1) it says the desktop and phone apps "show the same pages", but they have only Home and Family Tree, linked in their top bar, with no ☰ sidebar and no About, History or Explore pages (desktop/src/main.rs, mobile/src/main.rs); say how to reach the tree there. (2) Drop the old `jimhillr-cahokia.pages.dev` address from Getting started: users only need cahokia.jimhillr.com, and naming a host that will be retired invites bookmarks of it. (3) It says Home, About, History and Explore tell you about the ancient city; Home only says "Discover your ancestors!". (4) Add a short "What Cahokia keeps" line: your Appearance choice on this device, your sign-in while the tab is open, and Cloudflare Web Analytics' page counts, linking the privacy page once design_system/issues/privacy-link-every-app.md gives Cahokia one. Done when every sentence in the guide matches the web, desktop and phone apps on main.
