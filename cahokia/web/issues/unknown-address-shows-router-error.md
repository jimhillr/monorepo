---
kind: fix
priority: priority
tags: [agent-generated]
added: 2026-12-19
---

An address the app doesn't know, such as /no-such-page or a mistyped link, shows the Dioxus router's raw error in red monospace ("Failed to parse route Route did not match: Attempted Matches: 1) Route 'Home' ...") with no header, no way back, and HTTP 200. Pages has no 404.html, so every unknown path falls back to index.html. Add a catch-all route that renders a friendly "page not found" page inside the normal layout with a link home and to the Family Tree, and ship a 404.html (or a _redirects rule) so the status is 404 (WEB-106 in [web.md](../../../standards/docs/web.md)). Add a Playwright test for both. Found by the [live UX audit](../../docs/audits/2026-12-19-cahokia-live-ux.md).
