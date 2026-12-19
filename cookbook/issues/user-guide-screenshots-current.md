---
kind: todo
priority: backlog
tags: [agent-generated]
added: 2026-12-05
---

The reader guide's screenshots no longer match the site: [desktop-home.png](../docs/user/desktop-home.png) shows a **Login** button, while the guide's text (and the site since #1047) says **Sign in with jimhillr**. Retake `desktop-home.png`, `phone-recipe.png` and `phone-shopping-list.png` from the current build once [account-button-fits-phone-header](account-button-fits-phone-header.md) lands (so the phone header is right), and keep their alt text true. A Playwright script that writes them, run when the header or plan page changes, would stop them going stale again. See the [audit report](../docs/audits/2026-12-05-cookbook-user-docs.md).
