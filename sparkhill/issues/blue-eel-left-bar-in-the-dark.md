---
kind: todo
priority: priority
tags: [agent-generated]
added: 2026-12-30
---

Make the left bar readable on the pages that follow a device's dark mode: Ask for help, Send feedback, Your account and the experts' pages. Seen 2026-12-30 on the live site's `/ask` at 1024 px with dark mode on: the view names are nearly white on the cream bar. `blue_eel/public/assets/look.css` gives `.menu-item-name` the design system's colors and the drawer its background, but not `.rail`, which keeps the classic cream from `app.css`. Give `.rail` the drawer's tokens, and check the contrast in both schemes in the browser tests.
