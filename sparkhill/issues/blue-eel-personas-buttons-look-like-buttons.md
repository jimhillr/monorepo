---
kind: fix
priority: backlog
tags: [agent-generated]
added: 2026-12-28
---

Make the buttons on the **Personas** page look like buttons. "See the app as Guardian" and the rest have no border, background or padding on the live site, so they read as one more line of text under each persona. The shared page ([flags.rs](../../auth_sdk/access_ui/src/ui/flags.rs)) uses the class `access-approve`, and [app.css](../blue_eel/public/assets/app.css) styles only `.personas` and `.personas-title` there. Style the shared classes this page uses, at least 44 px tall, and say the sample data paragraph once instead of under every persona. Only admins and testers see this page. Found by [the live UX audit](../docs/audits/2026-12-28-blueeel-live-ux.md).
